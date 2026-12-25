package assistant

import (
	"sync"
	"time"
)

const (
	perVisitor = 20
	window     = 10 * time.Minute
	perDay     = 1500 // for everyone together, so nobody can run up the bill
)

// limiter counts questions in memory. On a serverless host every instance counts for itself.
type limiter struct {
	mu    sync.Mutex
	seen  map[string][]time.Time
	day   string
	today int
}

func newLimiter() *limiter { return &limiter{seen: map[string][]time.Time{}} }

func (l *limiter) allow(who string, now time.Time) bool {
	l.mu.Lock()
	defer l.mu.Unlock()
	if day := now.UTC().Format(time.DateOnly); day != l.day {
		l.day, l.today = day, 0
	}
	cutoff := now.Add(-window)
	for k, times := range l.seen {
		for len(times) > 0 && times[0].Before(cutoff) {
			times = times[1:]
		}
		if l.seen[k] = times; len(times) == 0 {
			delete(l.seen, k)
		}
	}
	if len(l.seen[who]) >= perVisitor || l.today >= perDay {
		return false
	}
	l.seen[who] = append(l.seen[who], now)
	l.today++
	return true
}
