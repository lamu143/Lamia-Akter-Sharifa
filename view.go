package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"html/template"
	"io/fs"
	"math"
	"regexp"
	"strings"
	"time"
)

// Page is what the templates see.
type Page struct {
	*Content
	Now     time.Time
	Langs   []LangBar
	Static  bool // true when exported to plain files, with no server behind the form
	Sent    bool
	Version string
}

// LangBar is one lily in the pond that shows how this site is built. The kit counts the lines.
type LangBar struct {
	Name  string `json:"name"`
	Lines int    `json:"lines"`
	Size  string `json:"-"` // 1 for the language with the most code
	Share string `json:"-"`
}

// Study is how far through a degree today is.
type Study struct {
	Percent int
	Label   string
}

func loadLangs(files fs.FS) ([]LangBar, error) {
	raw, err := fs.ReadFile(files, "static/langs.json")
	if err != nil {
		return nil, fmt.Errorf("%w (run ./build.sh first)", err)
	}
	var bars []LangBar
	if err := json.Unmarshal(raw, &bars); err != nil {
		return nil, err
	}
	total, most := 0, 1
	for _, b := range bars {
		total += b.Lines
		most = max(most, b.Lines)
	}
	for i := range bars {
		// The area of a lily follows its lines, on top of a size that can still be seen.
		bars[i].Size = fmt.Sprintf("%.2f", 0.32+0.68*math.Sqrt(float64(bars[i].Lines)/float64(most)))
		bars[i].Share = fmt.Sprintf("%.0f%%", 100*float64(bars[i].Lines)/float64(max(total, 1)))
	}
	return bars, nil
}

func progress(s School, now time.Time) *Study {
	start, err1 := time.Parse(time.DateOnly, s.Start)
	end, err2 := time.Parse(time.DateOnly, s.End)
	if err1 != nil || err2 != nil || !end.After(start) {
		return nil
	}
	done := float64(now.Sub(start)) / float64(end.Sub(start))
	years := int(math.Round(end.Sub(start).Hours() / 24 / 365.25))
	switch {
	case done >= 1:
		return &Study{100, "Graduated"}
	case done < 0:
		return &Study{0, "Starting soon"}
	}
	year := min(max(years, 1), int(now.Sub(start).Hours()/24/365.25)+1)
	return &Study{int(math.Round(done * 100)), fmt.Sprintf("Year %d of %d · in progress", year, max(years, 1))}
}

// who describes the person for search engines, in the words of schema.org.
func who(c *Content) map[string]any {
	p := c.Person
	about := map[string]any{
		"@context": "https://schema.org", "@type": "Person", "name": p.Name(), "jobTitle": p.Title,
		"description": p.Description, "homeLocation": map[string]any{"@type": "Place", "name": p.City},
	}
	var links, skills []string
	for _, s := range c.Socials {
		links = append(links, s.URL)
	}
	for _, s := range c.Skills {
		skills = append(skills, s.Name)
	}
	about["sameAs"], about["knowsAbout"] = links, skills
	if len(c.Education) > 0 {
		about["affiliation"] = map[string]any{"@type": "CollegeOrUniversity", "name": c.Education[0].Name}
	}
	if p.SiteURL != "" {
		about["url"], about["image"] = p.SiteURL, p.SiteURL+"/static/img/portrait.jpg"
	}
	return about
}

var boldMark = regexp.MustCompile(`\*\*(.+?)\*\*`)

// rich escapes the text first, then turns **words** into bold.
func rich(s string) template.HTML {
	return template.HTML(boldMark.ReplaceAllString(template.HTMLEscapeString(s), "<strong>$1</strong>"))
}

var safeColor = regexp.MustCompile(`^(#[0-9A-Fa-f]{3,8}|var\(--[a-z0-9-]+\))$`)

// color lets a plain hex value or a design token through, and nothing else.
func color(s string) template.CSS {
	if !safeColor.MatchString(s) {
		return "var(--a2)"
	}
	return template.CSS(s)
}

func tint(s string) template.CSS { return color("var(--" + s + ")") }

func (s *Site) funcs() template.FuncMap {
	return template.FuncMap{
		"who":   who,
		"rich":  rich,
		"color": color,
		"tint":  tint,
		"ink":   func(t string) template.CSS { return color("var(--" + t + "-ink)") },
		"width": func(w string) template.CSS { return template.CSS(w) },
		"num":   func(i int) string { return fmt.Sprintf("%02d", i+1) },
		"side": func(i int) string {
			if i%2 == 0 {
				return "from-left"
			}
			return "from-right"
		},
		"delay": func(i, step int) template.CSS { return template.CSS(fmt.Sprintf("%dms", i*step)) },
		"add":   func(a, b int) int { return a + b },
		"mul":   func(a, b int) int { return a * b },
		"icon":  iconPath,
		"logo":  logoFor,
		"study": func(sc School) *Study { return progress(sc, s.now()) },
		"list":  quotedList,
		"dict":  dict,
		"labels": func(ls []Label) (out []string) {
			for _, l := range ls {
				out = append(out, l.Label)
			}
			return out
		},
		"external": func(u string) bool { return strings.HasPrefix(u, "http") },
		// draw renders a drawing whose name is only known at run time.
		"draw": func(name string, data any) (template.HTML, error) {
			var b bytes.Buffer
			err := s.tmpl.ExecuteTemplate(&b, name, data)
			return template.HTML(b.String()), err
		},
		"json": func(v any) (template.JS, error) {
			b, err := json.Marshal(v) // escapes <, > and & itself
			return template.JS(b), err
		},
	}
}

// logoFor finds the logo that belongs to a tool, so "Next.js" gets "nextjs".
func logoFor(tool string, logos []string) string {
	plain := strings.NewReplacer(" ", "", ".", "").Replace(strings.ToLower(tool))
	for _, l := range logos {
		if strings.ReplaceAll(l, "-", "") == plain {
			return l
		}
	}
	return ""
}

// quotedList writes ["a", "b"] as highlighted code.
func quotedList(items []string) template.HTML {
	out := make([]string, len(items))
	for i, it := range items {
		out[i] = `<span class="ts">"` + template.HTMLEscapeString(it) + `"</span>`
	}
	return template.HTML("[" + strings.Join(out, ", ") + "]")
}

func dict(pairs ...any) (map[string]any, error) {
	if len(pairs)%2 != 0 {
		return nil, fmt.Errorf("dict needs pairs")
	}
	m := make(map[string]any, len(pairs)/2)
	for i := 0; i < len(pairs); i += 2 {
		key, ok := pairs[i].(string)
		if !ok {
			return nil, fmt.Errorf("dict key %v is not text", pairs[i])
		}
		m[key] = pairs[i+1]
	}
	return m, nil
}
