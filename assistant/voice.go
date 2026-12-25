package assistant

import (
	"context"
	"net/http"
	"strings"
	"unicode/utf8"
)

// Safu's voice. The free tier of the Gemini API makes only a few recordings a minute for each
// model, so a second model stands by, and the page falls back to the voice of the browser.
const (
	voiceName  = "Zephyr"
	voiceStyle = "sweet, bubbly and playful, with a bright high smile"
	maxSay     = 1000 // letters, about a minute of speech
)

// VoiceModels are tried in this order.
var VoiceModels = []string{"gemini-3.8-flash-lite-tts", "gemini-3.8-flash-tts"}

// note tells the voice how to speak.
type note struct {
	Type  string `json:"type"`
	Style string `json:"style"`
}

// speak streams the text as sound: 16-bit little-endian samples, one channel, 24,000 a second.
func (b *Bot) speak(w http.ResponseWriter, r *http.Request, text string) {
	text = strings.TrimSpace(text)
	if n := utf8.RuneCountInString(text); n == 0 || n > maxSay {
		refuse(w, http.StatusUnprocessableEntity, "That is too long to read aloud.")
		return
	}
	if !b.voice.allow(b.visitor(r), b.now()) {
		refuse(w, http.StatusTooManyRequests, "My voice needs a little rest.")
		return
	}
	b.relay(w, r, "application/octet-stream", VoiceModels, func(ctx context.Context, model string, say func([]byte) error) error {
		return b.stream(ctx, map[string]any{
			"model": model, "stream": true, "store": false,
			"input": []step{{"user_input", []part{{
				Type: "text", Text: text, Notes: []note{{"speech_metadata", voiceStyle}},
			}}}},
			"response_format":   map[string]any{"type": "audio", "mime_type": "audio/l16", "sample_rate": 24000},
			"generation_config": map[string]any{"speech_config": []map[string]string{{"voice": voiceName}}},
		}, func(p part) []byte { return p.Data }, say)
	})
}
