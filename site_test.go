package main

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func newServer(t *testing.T) (*httptest.Server, string) {
	t.Helper()
	site, err := NewSite(files)
	if err != nil {
		t.Fatal(err)
	}
	inbox := filepath.Join(t.TempDir(), "in", "messages.jsonl")
	h, err := site.Handler(NewInbox(inbox, false), http.NotFoundHandler())
	if err != nil {
		t.Fatal(err)
	}
	srv := httptest.NewServer(h)
	t.Cleanup(srv.Close)
	return srv, inbox
}

func get(t *testing.T, u string) (*http.Response, string) {
	t.Helper()
	res, err := http.Get(u)
	if err != nil {
		t.Fatal(err)
	}
	defer res.Body.Close()
	body, _ := io.ReadAll(res.Body)
	return res, string(body)
}

func TestPageHasEverySectionAndItsFiles(t *testing.T) {
	srv, _ := newServer(t)
	res, body := get(t, srv.URL)
	if res.StatusCode != 200 {
		t.Fatal(res.Status)
	}
	for _, id := range strings.Fields("hero about skills projects research achievements experience education contact") {
		if !strings.Contains(body, `<section class="sec" id="`+id+`"`) && !strings.Contains(body, `id="`+id+`"`) {
			t.Errorf("section %s is missing", id)
		}
	}
	if strings.Contains(body, "ZgotmplZ") {
		t.Error("a value was blocked by the template escaper")
	}
	for _, part := range strings.Split(body, `"`) {
		if !strings.HasPrefix(part, "static/") {
			continue
		}
		for _, one := range strings.Split(part, ", ") { // a srcset names several files
			file, _, _ := strings.Cut(one, " ")
			if res, _ := get(t, srv.URL+"/"+file); res.StatusCode != 200 {
				t.Errorf("%s: %s", file, res.Status)
			}
		}
	}
	if res, _ := get(t, srv.URL+"/nope"); res.StatusCode != 404 {
		t.Errorf("unknown page: %s", res.Status)
	}
}

func TestMessageIsSaved(t *testing.T) {
	srv, inbox := newServer(t)
	res, err := http.Post(srv.URL+"/api/contact", "application/json",
		strings.NewReader(`{"name":"রিয়া","email":"riya@example.com","message":"একটা প্রজেক্ট নিয়ে কথা বলতে চাই"}`))
	if err != nil || res.StatusCode != 200 {
		t.Fatal(res, err)
	}
	raw, _ := os.ReadFile(inbox)
	var m Message
	if err := json.Unmarshal(raw, &m); err != nil || m.Name != "রিয়া" || m.At.IsZero() {
		t.Fatalf("saved %q, err %v", raw, err)
	}
}

func TestPlainFormWorksWithoutScripts(t *testing.T) {
	srv, _ := newServer(t)
	c := http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	res, err := c.PostForm(srv.URL+"/api/contact", url.Values{
		"name": {"Riya"}, "email": {"riya@example.com"}, "message": {"Hello, are you free in January?"},
	})
	if err != nil || res.StatusCode != 303 || res.Header.Get("Location") != "/?sent=1#contact" {
		t.Fatal(res, err)
	}
	if _, body := get(t, srv.URL+"/?sent=1"); !strings.Contains(body, "Message sent. Thank you!") {
		t.Error("no thank you after sending")
	}
}

func TestBadMessagesAreRefused(t *testing.T) {
	srv, inbox := newServer(t)
	for name, body := range map[string]string{
		"empty":    `{}`,
		"bad mail": `{"name":"Riya","email":"nope","message":"long enough message"}`,
		"broken":   `{"name":`,
		"huge":     `{"message":"` + strings.Repeat("a", maxBody) + `"}`,
	} {
		res, err := http.Post(srv.URL+"/api/contact", "application/json", strings.NewReader(body))
		if err != nil || res.StatusCode < 400 || res.StatusCode > 499 {
			t.Errorf("%s: %v %v", name, res, err)
		}
	}
	// A bot that fills in the hidden field is told all is well, and nothing is kept.
	res, _ := http.Post(srv.URL+"/api/contact", "application/json",
		strings.NewReader(`{"name":"Bot","email":"b@b.co","message":"buy my things","website":"x"}`))
	if res.StatusCode != 200 {
		t.Error(res.Status)
	}
	if _, err := os.Stat(inbox); !os.IsNotExist(err) {
		t.Error("something was saved")
	}
}

func TestVisitorsAreSlowedDownThenForgotten(t *testing.T) {
	now := time.Now()
	in := NewInbox("", false)
	in.now = func() time.Time { return now }
	for i := range perVisitor {
		if !in.allow("a") {
			t.Fatalf("message %d refused", i+1)
		}
	}
	if in.allow("a") || !in.allow("b") {
		t.Error("limit should hold for a and not touch b")
	}
	now = now.Add(window + time.Second)
	if !in.allow("a") || len(in.seen) != 1 {
		t.Errorf("old visits should be forgotten, have %v", in.seen)
	}
}

func TestStudyProgress(t *testing.T) {
	s := School{Start: "2025-01-01", End: "2028-12-31"}
	at := func(d string) Study { n, _ := time.Parse(time.DateOnly, d); return *progress(s, n) }
	if got := at("2026-12-24"); got.Percent != 49 || got.Label != "Year 2 of 4 · in progress" {
		t.Error(got)
	}
	if at("2024-01-01").Percent != 0 || at("2030-01-01").Label != "Graduated" {
		t.Error("before and after are wrong")
	}
	if progress(School{}, time.Now()) != nil {
		t.Error("no dates should mean no bar")
	}
}

func TestTextIsEscaped(t *testing.T) {
	if got := rich("**<b>** & x"); got != "<strong>&lt;b&gt;</strong> &amp; x" {
		t.Error(got)
	}
	if color("red;background:url(x)") != "var(--a2)" || color("#fff") != "#fff" {
		t.Error("color check is wrong")
	}
}

func TestExport(t *testing.T) {
	site, err := NewSite(files)
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	if err := site.Export(dir); err != nil {
		t.Fatal(err)
	}
	page, _ := os.ReadFile(filepath.Join(dir, "index.html"))
	if !strings.Contains(string(page), "data-static") {
		t.Error("the exported form should know it has no server")
	}
	if _, err := os.Stat(filepath.Join(dir, "static", "client_bg.wasm")); err != nil {
		t.Error(err)
	}
}

func TestSampleTextStaysHidden(t *testing.T) {
	srv, _ := newServer(t)
	_, body := get(t, srv.URL)
	for _, not := range []string{"Sample preview", "Project Two", "Tag one", "example.com"} {
		if strings.Contains(body, not) {
			t.Errorf("the page shows %q", not)
		}
	}
	if !strings.Contains(body, `"@type":"Person"`) {
		t.Error("the description for search engines is missing")
	}
}
