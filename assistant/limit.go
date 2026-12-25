package assistant

import (
	"net/netip"
	"sync"
	"time"
)

const (
	perVisitor = 20
	window     = 10 * time.Minute
	perDay     = 1500 // for everyone together, so nobody can run up the bill
)

// limiter counts requests in memory. On a serverless host every instance counts for itself,
// so the quota of the Gemini key is the real ceiling there.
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

// Visitor turns an address into a name for the limits. An IPv6 home owns a whole /64 of
// addresses, so all of them count as one visitor.
func Visitor(address string) string {
	ip, err := netip.ParseAddr(address)
	if err != nil {
		return address
	}
	if ip = ip.Unmap().WithZone(""); ip.Is6() {
		return netip.PrefixFrom(ip, 64).Masked().String()
	}
	return ip.String()
}
