package assistant

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"
	"time"
)

func newBot(t *testing.T, model http.HandlerFunc) *Bot {
	t.Helper()
	content, err := os.ReadFile("../content.json")
	if err != nil {
		t.Fatal(err)
	}
	b, err := New(content, "test-key", func(*http.Request) string { return "me" })
	if err != nil {
		t.Fatal(err)
	}
	srv := httptest.NewServer(model)
	t.Cleanup(srv.Close)
	b.url, b.models = srv.URL, []string{"busy", "ready"}
	return b
}

func chat(b *Bot, body string) (int, string) {
	w := httptest.NewRecorder()
	b.ServeHTTP(w, httptest.NewRequest(http.MethodPost, "/api/chat", strings.NewReader(body)))
	return w.Code, w.Body.String()
}

func TestBriefKnowsTheSiteButNotTheSamples(t *testing.T) {
	brief := newBot(t, nil).brief
	for _, want := range []string{"You are Safu", "Lamia Akter Sharifa", "ShasthoGrid", "HTV26-A-0003", "Daffodil", "github.com/lamu143"} {
		if !strings.Contains(brief, want) {
			t.Errorf("brief misses %q", want)
		}
	}
	for _, not := range []string{"Project Two", "Tag one", "example.com", "static/img", "#DB2777", "**Lamia", "%!"} {
		if strings.Contains(brief, not) {
			t.Errorf("brief should not have %q", not)
		}
	}
}

func TestCopyForVercelIsFresh(t *testing.T) {
	content, err := os.ReadFile("../content.json")
	if err != nil {
		t.Fatal(err)
	}
	if string(content) != string(Site) {
		t.Error("assistant/site.json is old: run go run . -export dist")
	}
}

func TestStreamsFromTheNextModelWhenOneIsBusy(t *testing.T) {
	var asked struct {
		Model string `json:"model"`
		Store bool   `json:"store"`
		Input []step `json:"input"`
	}
	b := newBot(t, func(w http.ResponseWriter, r *http.Request) {
		_ = json.NewDecoder(r.Body).Decode(&asked)
		if r.Header.Get("x-goog-api-key") != "test-key" || asked.Model == "busy" {
			w.WriteHeader(http.StatusServiceUnavailable)
			return
		}
		_, _ = io.WriteString(w, `event: step.delta
data: {"event_type":"step.delta","delta":{"type":"thought_signature","signature":"x"}}

data: {"event_type":"step.delta","delta":{"type":"text","text":"Hi "}}

data: {"event_type":"step.delta","delta":{"type":"text","text":"মিনা!"}}

data: [DONE]
`)
	})
	code, text := chat(b, `{"turns":[{"role":"me","text":"I am Mina"},{"role":"bot","text":"Hello"},{"role":"me","text":"Who am I?"}]}`)
	if code != http.StatusOK || text != "Hi মিনা!" {
		t.Fatalf("got %d %q", code, text)
	}
	if asked.Store || len(asked.Input) != 3 || asked.Input[1].Type != "model_output" {
		t.Errorf("history was not sent as expected: %+v", asked)
	}
}

func TestRefusals(t *testing.T) {
	b := newBot(t, func(w http.ResponseWriter, _ *http.Request) { w.WriteHeader(http.StatusInternalServerError) })
	long := strings.Repeat("ক", maxQuestion+1)
	for body, want := range map[string]int{
		`{`:                                      http.StatusBadRequest,
		`{"turns":[]}`:                           http.StatusUnprocessableEntity,
		`{"turns":[{"role":"bot","text":"hi"}]}`: http.StatusUnprocessableEntity,
		`{"turns":[{"role":"me","text":"` + long + `"}]}`: http.StatusUnprocessableEntity,
		`{"turns":[{"role":"me","text":"hi"}]}`:           http.StatusBadGateway,
	} {
		if code, text := chat(b, body); code != want || !strings.Contains(text, `"ok":false`) {
			t.Errorf("%.40s: got %d %s, want %d", body, code, text, want)
		}
	}
	b.key = ""
	if code, _ := chat(b, `{"turns":[{"role":"me","text":"hi"}]}`); code != http.StatusServiceUnavailable {
		t.Errorf("without a key: got %d", code)
	}
}

func TestLongChatsKeepTheNewestTurns(t *testing.T) {
	var turns []Turn
	for range 60 {
		turns = append(turns, Turn{"bot", strings.Repeat("a", maxTurn*2)}, Turn{"me", "next"})
	}
	kept, err := recent(turns)
	if err != nil || len(kept) > maxTurns || kept[len(kept)-1].Text != "next" {
		t.Fatalf("kept %d turns, %v", len(kept), err)
	}
	total := 0
	for _, turn := range kept {
		total += len([]rune(turn.Text))
	}
	if total > maxHistory+maxTurns {
		t.Errorf("kept %d letters", total)
	}
}

func TestLimits(t *testing.T) {
	l, now := newLimiter(), time.Date(2026, 1, 1, 9, 0, 0, 0, time.UTC)
	for i := range perVisitor {
		if !l.allow("a", now) {
			t.Fatalf("question %d was refused", i+1)
		}
	}
	if l.allow("a", now) || !l.allow("b", now) || !l.allow("a", now.Add(window+time.Second)) {
		t.Error("each visitor should have a limit of their own that wears off")
	}
}

func TestOneHomeIsOneVisitor(t *testing.T) {
	for address, want := range map[string]string{
		"2001:db8:1:2:aaaa::1": "2001:db8:1:2::/64", "2001:db8:1:2::9": "2001:db8:1:2::/64",
		"::ffff:10.0.0.7": "10.0.0.7", "10.0.0.7": "10.0.0.7", "odd": "odd",
	} {
		if got := Visitor(address); got != want {
			t.Errorf("%s became %s, want %s", address, got, want)
		}
	}
}

func TestReadsAloud(t *testing.T) {
	var asked struct {
		Input []step `json:"input"`
	}
	b := newBot(t, func(w http.ResponseWriter, r *http.Request) {
		_ = json.NewDecoder(r.Body).Decode(&asked)
		_, _ = io.WriteString(w, `data: {"event_type":"step.delta","delta":{"type":"audio","data":"AQID"}}

data: {"event_type":"step.delta","delta":{"type":"audio","data":"BA=="}}

data: [DONE]
`)
	})
	code, sound := chat(b, `{"say":" হাই! "}`)
	if code != http.StatusOK || sound != "\x01\x02\x03\x04" {
		t.Fatalf("got %d %q", code, sound)
	}
	if said := asked.Input[0].Content[0]; said.Text != "হাই!" || said.Notes[0].Style != voiceStyle {
		t.Errorf("asked for %+v", said)
	}
	if code, _ := chat(b, `{"say":"`+strings.Repeat("a", maxSay+1)+`"}`); code != http.StatusUnprocessableEntity {
		t.Errorf("a long text got %d", code)
	}
}
