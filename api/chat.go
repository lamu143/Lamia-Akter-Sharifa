// Package handler runs the assistant as a Vercel function, next to the static copy of the site
// in dist/. The Go server does not use it. Set GEMINI_API_KEY in the Vercel project settings.
package handler

import (
	"log/slog"
	"net/http"
	"os"
	"sync"

	"portfolio/assistant"
)

var bot = sync.OnceValues(func() (*assistant.Bot, error) {
	content, err := os.ReadFile("content.json") // shipped along by "includeFiles" in vercel.json
	if err != nil {
		return nil, err
	}
	// Vercel sets this header itself, so visitors cannot make it up.
	visitor := func(r *http.Request) string { return assistant.Visitor(r.Header.Get("X-Real-Ip")) }
	return assistant.New(content, os.Getenv("GEMINI_API_KEY"), visitor)
})

func Handler(w http.ResponseWriter, r *http.Request) {
	b, err := bot()
	if err != nil {
		slog.Error("assistant", "err", err)
		http.Error(w, "The assistant could not start.", http.StatusInternalServerError)
		return
	}
	b.ServeHTTP(w, r)
}
