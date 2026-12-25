package main

import (
	"encoding/json"
	"errors"
	"log/slog"
	"net"
	"net/http"
	"net/mail"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"portfolio/assistant"
)

const (
	maxBody    = 32 << 10
	perVisitor = 5
	window     = 10 * time.Minute
	maxInbox   = 50 << 20 // bytes; a flood of messages must not fill the disk
)

// Message is one note from the contact form.
type Message struct {
	At    time.Time `json:"at"`
	Name  string    `json:"name"`
	Email string    `json:"email"`
	Text  string    `json:"message"`
}

// Problems maps a field name to what is wrong with it.
type Problems map[string]string

func (m *Message) Check() Problems {
	m.Name, m.Email, m.Text = strings.TrimSpace(m.Name), strings.TrimSpace(m.Email), strings.TrimSpace(m.Text)
	p := Problems{}
	if n := utf8.RuneCountInString(m.Name); n < 2 || n > 120 {
		p["name"] = "Add your name so I know who is writing."
	}
	if !validEmail(m.Email) {
		p["email"] = "Enter an email address like name@company.com."
	}
	if n := utf8.RuneCountInString(m.Text); n < 10 {
		p["message"] = "Add a sentence or two about what you need."
	} else if n > 2000 {
		p["message"] = "Keep it under 2,000 characters."
	}
	return p
}

func validEmail(s string) bool {
	a, err := mail.ParseAddress(s)
	if err != nil || a.Address != s || len(s) > 254 {
		return false
	}
	_, host, _ := strings.Cut(s, "@")
	return strings.Contains(host, ".") && !strings.HasSuffix(host, ".")
}

// Inbox saves messages as one JSON object per line.
type Inbox struct {
	path       string
	trustProxy bool
	now        func() time.Time

	mu   sync.Mutex
	seen map[string][]time.Time
}

func NewInbox(path string, trustProxy bool) *Inbox {
	return &Inbox{path: path, trustProxy: trustProxy, now: time.Now, seen: map[string][]time.Time{}}
}

// Receive takes the form both ways: as JSON from the Rust client, or as a plain
// form post when WebAssembly is off.
func (in *Inbox) Receive(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, maxBody)
	asJSON := strings.HasPrefix(r.Header.Get("Content-Type"), "application/json")

	var m Message
	var trap string
	if asJSON {
		var body struct {
			Message
			Website string `json:"website"`
		}
		if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
			reply(w, http.StatusBadRequest, "The message could not be read.", nil)
			return
		}
		m, trap = body.Message, body.Website
	} else {
		if err := r.ParseForm(); err != nil {
			http.Error(w, "The message could not be read.", http.StatusBadRequest)
			return
		}
		m = Message{Name: r.PostFormValue("name"), Email: r.PostFormValue("email"), Text: r.PostFormValue("message")}
		trap = r.PostFormValue("website")
	}

	fail := func(code int, text string, p Problems) {
		if asJSON {
			reply(w, code, text, p)
			return
		}
		for _, v := range p {
			text += "\n" + v
		}
		http.Error(w, text, code)
	}

	if trap == "" { // people never see this field, only bots fill it in
		if p := m.Check(); len(p) > 0 {
			fail(http.StatusUnprocessableEntity, "Please check the form.", p)
			return
		}
		if !in.allow(in.visitor(r)) {
			fail(http.StatusTooManyRequests, "That's a lot of messages. Please try again in a few minutes.", nil)
			return
		}
		m.At = in.now().UTC()
		if err := in.save(m); err != nil {
			slog.Error("save message", "err", err)
			fail(http.StatusInternalServerError, "The message could not be saved. Please email instead.", nil)
			return
		}
	}
	if asJSON {
		reply(w, http.StatusOK, "Message sent. Thank you!", nil)
		return
	}
	http.Redirect(w, r, "/?sent=1#contact", http.StatusSeeOther)
}

func (in *Inbox) save(m Message) error {
	line, err := json.Marshal(m)
	if err != nil {
		return err
	}
	in.mu.Lock()
	defer in.mu.Unlock()
	if err := os.MkdirAll(filepath.Dir(in.path), 0o700); err != nil {
		return err
	}
	f, err := os.OpenFile(in.path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
	if err != nil {
		return err
	}
	if info, err := f.Stat(); err == nil && info.Size() > maxInbox {
		return errors.Join(errors.New("the inbox is full"), f.Close())
	}
	_, err = f.Write(append(line, '\n'))
	return errors.Join(err, f.Close())
}

// allow lets each visitor send a few messages per window, and forgets old ones.
func (in *Inbox) allow(who string) bool {
	in.mu.Lock()
	defer in.mu.Unlock()
	cutoff := in.now().Add(-window)
	for k, times := range in.seen {
		if times[len(times)-1].Before(cutoff) {
			delete(in.seen, k)
		}
	}
	recent := in.seen[who][:0]
	for _, t := range in.seen[who] {
		if t.After(cutoff) {
			recent = append(recent, t)
		}
	}
	if len(recent) >= perVisitor {
		in.seen[who] = recent
		return false
	}
	in.seen[who] = append(recent, in.now())
	return true
}

// visitor names the sender for the limits.
func (in *Inbox) visitor(r *http.Request) string { return assistant.Visitor(in.address(r)) }

func (in *Inbox) address(r *http.Request) string {
	if in.trustProxy {
		// The last address is the one our own proxy added; earlier ones can be made up.
		hops := strings.Split(r.Header.Get("X-Forwarded-For"), ",")
		if last := strings.TrimSpace(hops[len(hops)-1]); last != "" {
			return last
		}
	}
	host, _, err := net.SplitHostPort(r.RemoteAddr)
	if err != nil {
		return r.RemoteAddr
	}
	return host
}

func reply(w http.ResponseWriter, code int, text string, p Problems) {
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(code)
	_ = json.NewEncoder(w).Encode(struct {
		OK     bool     `json:"ok"`
		Text   string   `json:"text"`
		Fields Problems `json:"fields,omitempty"`
	}{code == http.StatusOK, text, p})
}
