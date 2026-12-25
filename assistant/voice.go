package assistant

import (
	"context"
	"net/http"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Safu's voice. The free tier of the Gemini API makes only a few recordings a minute for each
// model, so a second model stands by, and the page falls back to the voice of the browser.
const (
	voiceStyle = "high pitch, giggly and sweet, with a bright smile"
	maxSay     = 1000 // letters, about a minute of speech
)

// The voices, as "model voice", in the order they are tried. The first of each was
// designed for Safu: a little plush toy that came to life, and a fairy from Dhaka. Designed voices
// belong to the project of the API key. With a key from another project they are not found, and
// Zephyr, which every key has, speaks both languages.
var (
	inEnglish = cast("voice_cxfxx24gu5z5")
	inBangla  = cast("voice_lgazhevyodsy")
)

func cast(voice string) (choices []string) {
	for _, v := range []string{voice, "Zephyr"} {
		choices = append(choices, "gemini-3.8-flash-lite-tts "+v, "gemini-3.8-flash-tts "+v)
	}
	return choices
}

func voices(text string) []string {
	if strings.ContainsFunc(text, func(r rune) bool { return unicode.Is(unicode.Bengali, r) }) {
		return inBangla
	}
	return inEnglish
}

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
	b.relay(w, r, "application/octet-stream", voices(text), func(ctx context.Context, choice string, say func([]byte) error) error {
		model, voice, _ := strings.Cut(choice, " ")
		return b.stream(ctx, map[string]any{
			"model": model, "stream": true, "store": false,
			"input": []step{{"user_input", []part{{
				Type: "text", Text: text, Notes: []note{{"speech_metadata", voiceStyle}},
			}}}},
			"response_format":   map[string]any{"type": "audio", "mime_type": "audio/l16", "sample_rate": 24000},
			"generation_config": map[string]any{"speech_config": []map[string]string{{"voice": voice}}},
		}, func(p part) []byte { return p.Data }, say)
	})
}
