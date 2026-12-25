package main

import (
	"bytes"
	"compress/gzip"
	"io/fs"
	"log/slog"
	"mime"
	"net/http"
	"path"
	"strings"
	"time"
)

func init() {
	// Not every system knows these, and browsers insist on them.
	_ = mime.AddExtensionType(".wasm", "application/wasm")
	_ = mime.AddExtensionType(".woff2", "font/woff2")
	_ = mime.AddExtensionType(".mp3", "audio/mpeg")
}

// Handler wires up the page, the static files, the contact form and the assistant.
func (s *Site) Handler(inbox *Inbox, bot http.Handler) (http.Handler, error) {
	assets, err := loadAssets(s.files)
	if err != nil {
		return nil, err
	}
	mux := http.NewServeMux()
	mux.HandleFunc("GET /{$}", s.home)
	mux.Handle("GET /static/", assets)
	mux.HandleFunc("POST /api/contact", inbox.Receive)
	mux.Handle("POST /api/chat", bot)
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write([]byte("ok\n")) })
	return logged(secured(mux)), nil
}

func (s *Site) home(w http.ResponseWriter, r *http.Request) {
	body, err := s.Render(false, r.URL.Query().Get("sent") == "1")
	if err != nil {
		slog.Error("render", "err", err)
		http.Error(w, "The page could not be drawn. Please try again.", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Cache-Control", "no-cache")
	send(w, r, body, nil)
}

type asset struct {
	kind         string
	plain, small []byte // small is gzip, nil when it would not help
}

// assetStore keeps every static file in memory, already compressed.
type assetStore map[string]asset

func loadAssets(files fs.FS) (assetStore, error) {
	store := assetStore{}
	err := fs.WalkDir(files, "static", func(name string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		body, err := fs.ReadFile(files, name)
		if err != nil {
			return err
		}
		a := asset{kind: mime.TypeByExtension(path.Ext(name)), plain: body}
		switch path.Ext(name) {
		case ".css", ".js", ".svg", ".wasm", ".json":
			a.small = squeeze(body)
		}
		store["/"+name] = a
		return nil
	})
	return store, err
}

func (store assetStore) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	a, ok := store[r.URL.Path]
	if !ok {
		http.NotFound(w, r)
		return
	}
	w.Header().Set("Content-Type", a.kind)
	if r.URL.Query().Has("v") {
		w.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
	} else {
		w.Header().Set("Cache-Control", "public, max-age=3600")
	}
	send(w, r, a.plain, a.small)
}

func squeeze(body []byte) []byte {
	var b bytes.Buffer
	z, _ := gzip.NewWriterLevel(&b, gzip.BestCompression)
	_, _ = z.Write(body)
	_ = z.Close()
	if b.Len() >= len(body) {
		return nil
	}
	return b.Bytes()
}

func send(w http.ResponseWriter, r *http.Request, plain, small []byte) {
	w.Header().Add("Vary", "Accept-Encoding")
	if small != nil && strings.Contains(r.Header.Get("Accept-Encoding"), "gzip") {
		w.Header().Set("Content-Encoding", "gzip")
		plain = small
	}
	_, _ = w.Write(plain)
}

func secured(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		h := w.Header()
		h.Set("Content-Security-Policy", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; "+
			"style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; form-action 'self'; "+
			"frame-ancestors 'none'; base-uri 'none'; object-src 'none'")
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("Referrer-Policy", "strict-origin-when-cross-origin")
		h.Set("Permissions-Policy", "camera=(), microphone=(), geolocation=()")
		next.ServeHTTP(w, r)
	})
}

type statusWriter struct {
	http.ResponseWriter
	status int
}

func (w *statusWriter) WriteHeader(code int) {
	w.status = code
	w.ResponseWriter.WriteHeader(code)
}

// Unwrap lets the assistant flush its answer word by word.
func (w *statusWriter) Unwrap() http.ResponseWriter { return w.ResponseWriter }

func logged(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		sw := &statusWriter{w, http.StatusOK}
		next.ServeHTTP(sw, r)
		slog.Info("request", "method", r.Method, "path", r.URL.Path, "status", sw.status, "took", time.Since(start).Round(time.Microsecond))
	})
}
