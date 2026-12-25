// Package assistant answers visitors' questions about the site through the Gemini API.
// It knows what content.json says, and nothing is kept: each request brings its own history.
package assistant

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"os"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	endpoint = "https://generativelanguage.googleapis.com/v1beta/interactions"
	revision = "2026-05-20"

	maxBody     = 256 << 10
	maxQuestion = 1000  // letters
	maxTurn     = 4000  // letters kept of an older turn
	maxTurns    = 30    // turns the model gets to see
	maxHistory  = 40000 // letters in all of them together
	firstWord   = 12 * time.Second
	wholeReply  = 50 * time.Second
)

// Models are tried in this order, the quickest first, since any of them can be too busy.
var Models = []string{"gemini-3.5-flash-lite", "gemini-4-hydrogen", "gemini-3.1-flash-lite"}

// Turn is one message of the chat. Role is "me" for the visitor and "bot" for the assistant.
type Turn struct {
	Role string `json:"role"`
	Text string `json:"text"`
}

// Bot is an http.Handler that takes {"turns": [...]} and streams the answer as plain text.
// With {"say": "..."} it reads that text aloud instead; see voice.go.
type Bot struct {
	key     string
	url     string
	models  []string
	brief   string
	visitor func(*http.Request) string
	limit   *limiter // for questions
	voice   *limiter // for reading aloud
	now     func() time.Time
}

// New reads the facts from content.json. Without a key the bot politely refuses, and the page
// falls back to its built-in answers.
func New(content []byte, key string, visitor func(*http.Request) string) (*Bot, error) {
	brief, err := newBrief(content)
	if err != nil {
		return nil, fmt.Errorf("assistant: %w", err)
	}
	models := Models
	if m := os.Getenv("GEMINI_MODEL"); m != "" {
		models = append([]string{m}, Models...)
	}
	return &Bot{
		key: strings.TrimSpace(key), url: endpoint, models: models, brief: brief,
		visitor: visitor, limit: newLimiter(), voice: newLimiter(), now: time.Now,
	}, nil
}

func (b *Bot) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		w.Header().Set("Allow", http.MethodPost)
		refuse(w, http.StatusMethodNotAllowed, "Send questions with POST.")
		return
	}
	if b.key == "" {
		refuse(w, http.StatusServiceUnavailable, "The assistant is not set up.")
		return
	}
	var body struct {
		Turns []Turn `json:"turns"`
		Say   string `json:"say"`
	}
	if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, maxBody)).Decode(&body); err != nil {
		refuse(w, http.StatusBadRequest, "The question could not be read.")
		return
	}
	if body.Say != "" {
		b.speak(w, r, body.Say)
		return
	}
	turns, err := recent(body.Turns)
	if err != nil {
		refuse(w, http.StatusUnprocessableEntity, err.Error())
		return
	}
	if !b.limit.allow(b.visitor(r), b.now()) {
		refuse(w, http.StatusTooManyRequests, "That's a lot of questions! Give me a few minutes, then ask again.")
		return
	}

	b.relay(w, r, "text/plain; charset=utf-8", b.models, func(ctx context.Context, model string, say func([]byte) error) error {
		return b.ask(ctx, model, turns, say)
	})
}

// relay passes on what the first model that answers has to say, while it is saying it.
func (b *Bot) relay(w http.ResponseWriter, r *http.Request, kind string, models []string,
	ask func(ctx context.Context, model string, say func([]byte) error) error) {
	ctx, cancel := context.WithTimeout(r.Context(), wholeReply)
	defer cancel()
	out := http.NewResponseController(w)
	_ = out.SetWriteDeadline(b.now().Add(wholeReply + 5*time.Second)) // longer than for a page
	started := false
	say := func(data []byte) error {
		if !started {
			started = true
			w.Header().Set("Content-Type", kind)
			w.Header().Set("Cache-Control", "no-store")
			w.Header().Set("X-Accel-Buffering", "no")
		}
		if _, err := w.Write(data); err != nil {
			return err
		}
		_ = out.Flush()
		return nil
	}
	for _, model := range models {
		err := ask(ctx, model, say)
		if err == nil && started {
			return
		}
		slog.Warn("assistant", "model", model, "err", err)
		if started || ctx.Err() != nil || errors.Is(err, errRefused) {
			break
		}
	}
	if !started {
		refuse(w, http.StatusBadGateway, "I can't think straight right now. Please try again in a moment.")
	}
}

// recent checks the question and keeps as much of the chat before it as fits.
func recent(turns []Turn) ([]Turn, error) {
	if len(turns) == 0 || turns[len(turns)-1].Role != "me" || strings.TrimSpace(turns[len(turns)-1].Text) == "" {
		return nil, errors.New("Ask a question first.")
	}
	if utf8.RuneCountInString(turns[len(turns)-1].Text) > maxQuestion {
		return nil, fmt.Errorf("Keep the question under %d characters.", maxQuestion)
	}
	first, left := len(turns), maxHistory
	for i := len(turns) - 1; i >= 0 && len(turns)-i <= maxTurns; i-- {
		if r := []rune(turns[i].Text); len(r) > maxTurn {
			turns[i].Text = string(r[:maxTurn]) + "…"
		}
		if left -= utf8.RuneCountInString(turns[i].Text); left < 0 {
			break
		}
		first = i
	}
	return turns[first:], nil
}

type part struct {
	Type  string `json:"type"`
	Text  string `json:"text,omitempty"`
	Data  []byte `json:"data,omitempty"` // sound, as base64
	Notes []note `json:"annotations,omitempty"`
}

type step struct {
	Type    string `json:"type"`
	Content []part `json:"content"`
}

var errRefused = errors.New("request refused")

// ask streams one answer.
func (b *Bot) ask(ctx context.Context, model string, turns []Turn, say func([]byte) error) error {
	steps := make([]step, 0, len(turns))
	for _, t := range turns {
		kind := "user_input"
		if t.Role != "me" {
			kind = "model_output"
		}
		if strings.TrimSpace(t.Text) != "" {
			steps = append(steps, step{kind, []part{{Type: "text", Text: t.Text}}})
		}
	}
	return b.stream(ctx, map[string]any{
		"model": model, "stream": true, "store": false, "input": steps,
		"system_instruction": b.brief + "\n\nToday is " + b.now().UTC().Format("2 January 2006") + ".",
		"generation_config":  map[string]any{"thinking_level": "low", "max_output_tokens": 2500},
	}, func(p part) []byte { return []byte(p.Text) }, say)
}

// stream sends one request and hands over what `pick` finds in every piece of the reply.
// It gives up early on a model that does not start.
func (b *Bot) stream(ctx context.Context, request map[string]any, pick func(part) []byte, say func([]byte) error) error {
	body, err := json.Marshal(request)
	if err != nil {
		return err
	}
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	impatient := time.AfterFunc(firstWord, cancel)
	defer impatient.Stop()

	req, err := http.NewRequestWithContext(ctx, http.MethodPost, b.url, bytes.NewReader(body))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Api-Revision", revision)
	req.Header.Set("x-goog-api-key", b.key)
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		why, _ := io.ReadAll(io.LimitReader(res.Body, 500))
		err := fmt.Errorf("status %d: %s", res.StatusCode, why)
		if res.StatusCode == http.StatusUnauthorized || res.StatusCode == http.StatusForbidden {
			err = errors.Join(errRefused, err) // the key is wrong, so other models will not help
		}
		return err
	}

	lines := bufio.NewScanner(res.Body)
	lines.Buffer(nil, 4<<20) // thought signatures can be long
	for lines.Scan() {
		data, ok := strings.CutPrefix(lines.Text(), "data:")
		if !ok {
			continue
		}
		var event struct {
			Type  string `json:"event_type"`
			Delta part   `json:"delta"`
			Error *struct {
				Message string `json:"message"`
			} `json:"error"`
		}
		if json.Unmarshal([]byte(data), &event) != nil {
			continue // the closing [DONE]
		}
		if event.Error != nil {
			return errors.New(event.Error.Message)
		}
		if event.Type != "step.delta" {
			continue
		}
		if data := pick(event.Delta); len(data) > 0 {
			impatient.Stop()
			if err := say(data); err != nil {
				return err
			}
		}
	}
	return lines.Err()
}

func refuse(w http.ResponseWriter, code int, text string) {
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(code)
	_ = json.NewEncoder(w).Encode(map[string]any{"ok": false, "text": text})
}
