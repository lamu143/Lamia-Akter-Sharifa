// Command portfolio serves a one-page portfolio, or exports it as plain files.
package main

import (
	"context"
	"embed"
	"errors"
	"flag"
	"fmt"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"
	_ "time/tzdata" // so time zones work in an empty container

	"portfolio/assistant"
)

//go:embed content.json templates static
var files embed.FS

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run() error {
	loadEnv(".env")
	port := os.Getenv("PORT")
	if port == "" {
		port = "8080"
	}
	addr := flag.String("addr", ":"+port, "address to listen on")
	export := flag.String("export", "", "write a static copy to this folder and stop")
	inboxPath := flag.String("inbox", "data/messages.jsonl", "file that contact messages are saved in")
	proxy := flag.Bool("trust-proxy", os.Getenv("TRUST_PROXY") == "1", "read visitor addresses from X-Forwarded-For")
	flag.Parse()

	site, err := NewSite(files)
	if err != nil {
		return err
	}
	content, err := files.ReadFile("content.json")
	if err != nil {
		return err
	}
	if *export != "" {
		if err := site.Export(*export); err != nil {
			return err
		}
		if _, err := os.Stat("assistant/site.json"); err != nil {
			return nil // not in the source tree
		}
		return os.WriteFile("assistant/site.json", content, 0o644) // for the Vercel function
	}
	inbox := NewInbox(*inboxPath, *proxy)
	key := os.Getenv("GEMINI_API_KEY")
	if key == "" {
		slog.Warn("GEMINI_API_KEY is not set, so the assistant only gives its built-in answers")
	}
	bot, err := assistant.New(content, key, inbox.visitor)
	if err != nil {
		return err
	}
	handler, err := site.Handler(inbox, bot)
	if err != nil {
		return err
	}
	srv := &http.Server{
		Addr: *addr, Handler: handler,
		ReadHeaderTimeout: 5 * time.Second, ReadTimeout: 15 * time.Second,
		WriteTimeout: 30 * time.Second, IdleTimeout: 2 * time.Minute,
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	go func() {
		<-ctx.Done()
		quiet, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		_ = srv.Shutdown(quiet)
	}()
	slog.Info("portfolio is up", "addr", *addr)
	if err := srv.ListenAndServe(); !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return nil
}

// loadEnv reads NAME=value lines from a private file, if there is one. Real settings win.
func loadEnv(path string) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return
	}
	for _, line := range strings.Split(string(raw), "\n") {
		name, value, ok := strings.Cut(strings.TrimSpace(line), "=")
		if _, set := os.LookupEnv(name); ok && !set && !strings.HasPrefix(name, "#") {
			_ = os.Setenv(strings.TrimSpace(name), strings.Trim(strings.TrimSpace(value), `"'`))
		}
	}
}
