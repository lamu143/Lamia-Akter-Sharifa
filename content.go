package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"net/url"
	"slices"
	"strings"
	"time"
)

// Content mirrors content.json. Every word on the page comes from here.
type Content struct {
	Person  Person   `json:"person"`
	Socials []Social `json:"socials"`
	Hero    struct {
		Roles []Label  `json:"roles"`
		Typed []string `json:"typed"`
		Copy  string   `json:"copy"`
		Facts []Fact   `json:"facts"`
	} `json:"hero"`
	About struct {
		Lead     string   `json:"lead"`
		Chips    []Label  `json:"chips"`
		Stats    []Stat   `json:"stats"`
		More     string   `json:"more"`
		Info     []Pair   `json:"info"`
		Builds   []string `json:"code_builds"`
		Learning []string `json:"code_learning"`
		OpenTo   []string `json:"code_open_to"`
	} `json:"about"`
	TickerOne         []Tech        `json:"ticker_one"`
	TickerTwo         []Tech        `json:"ticker_two"`
	Skills            []Skill       `json:"skills"`
	ProjectsIntro     string        `json:"projects_intro"`
	Projects          []Project     `json:"projects"`
	MoreProjects      []Project     `json:"more_projects"`
	ResearchIntro     string        `json:"research_intro"`
	Research          []Topic       `json:"research"`
	AchievementsIntro string        `json:"achievements_intro"`
	Achievements      []Achievement `json:"achievements"`
	ExperienceIntro   string        `json:"experience_intro"`
	Experience        []Job         `json:"experience"`
	Education         []School      `json:"education"`
	BeyondTitle       string        `json:"beyond_title"`
	BeyondIntro       string        `json:"beyond_intro"`
	Loves             []Love        `json:"loves"`
	Contact           struct {
		Sub   string `json:"sub"`
		Intro string `json:"intro"`
	} `json:"contact"`
	Assistant Assistant    `json:"assistant"`
	Guide     []GuideEntry `json:"guide"`
}

type Person struct {
	First       string `json:"first"`
	Last        string `json:"last"`
	Initial     string `json:"initial"`
	Title       string `json:"title"`
	Email       string `json:"email"`
	City        string `json:"city"`
	Timezone    string `json:"timezone"`
	UTC         string `json:"utc"`
	Status      string `json:"status"`
	SiteURL     string `json:"site_url"`
	Description string `json:"description"`
	CVURL       string `json:"cv_url"`
}

// HasEmail is false while the address is still the sample one, so nobody writes to it.
func (p Person) HasEmail() bool { return !strings.HasSuffix(p.Email, "@example.com") }

func (p Person) Name() string { return strings.TrimSpace(p.First + " " + p.Last) }

// ClassName turns the first name into something that reads as code.
func (p Person) ClassName() string {
	var b strings.Builder
	for _, r := range p.First {
		if r != ' ' && r != '.' && r != '-' {
			b.WriteRune(r)
		}
	}
	return b.String()
}

// CityName is the part of the city before the first comma.
func (p Person) CityName() string {
	name, _, _ := strings.Cut(p.City, ",")
	return name
}

type Social struct {
	Name string `json:"name"`
	Icon string `json:"icon"`
	URL  string `json:"url"`
	Note string `json:"note"`
}

type Label struct {
	Label string `json:"label"`
	Icon  string `json:"icon"`
}

type Stat struct {
	Value string `json:"value"`
	Label string `json:"label"`
}

type Pair struct {
	K string `json:"k"`
	V string `json:"v"`
}

type Tech struct {
	Name string `json:"name"`
	Icon string `json:"icon"`
}

type Skill struct {
	Name   string   `json:"name"`
	Short  string   `json:"short"`
	Color  string   `json:"color"`
	Logos  []string `json:"logos"`
	Points []string `json:"points"`
	Tools  []string `json:"tools"`
}

type Project struct {
	Name  string   `json:"name"`
	Meta  string   `json:"meta"`
	Desc  string   `json:"desc"`
	Tags  []string `json:"tags"`
	Chip  string   `json:"chip"`
	Thumb string   `json:"thumb"` // a built-in drawing, used when Image is empty
	Image string   `json:"image"`
	Alt   string   `json:"alt"`
	Tint  string   `json:"tint"`
	Code  string   `json:"code"`
	Live  string   `json:"live"`

	Points []string `json:"points"` // what it does, shown when it is the only project
}

// real leaves out the projects that are still sample text. They show up once their chip is changed.
func real(all []Project) []Project {
	return slices.DeleteFunc(all, func(p Project) bool { return p.Chip == "Sample preview" })
}

type Topic struct {
	Icon string   `json:"icon"`
	Date string   `json:"date"`
	Name string   `json:"name"`
	Desc string   `json:"desc"`
	Tags []string `json:"tags"`
	Tint string   `json:"tint"`
	Link string   `json:"link"`
	Text string   `json:"link_text"`
}

type Photo struct {
	Src string `json:"src"`
	Alt string `json:"alt"`
	Cap string `json:"cap"`
}

type Achievement struct {
	Big    string  `json:"big"`
	Cap    string  `json:"cap"`
	Level  string  `json:"level"`
	Date   string  `json:"date"`
	Badge  string  `json:"badge"`
	Name   string  `json:"name"`
	Desc   string  `json:"desc"`
	Team   string  `json:"team"`
	Photos []Photo `json:"photos"`
}

type Job struct {
	Icon   string   `json:"icon"`
	Tint   string   `json:"tint"`
	Year   string   `json:"year"`
	Cat    string   `json:"cat"`
	Date   string   `json:"date"`
	Name   string   `json:"name"`
	Org    string   `json:"org"`
	Points []string `json:"points"`
	Tags   []string `json:"tags"`
}

type School struct {
	Cat    string `json:"cat"`
	Name   string `json:"name"`
	Abbr   string `json:"abbr"`
	Degree string `json:"degree"`
	Place  string `json:"place"`
	Start  string `json:"start"` // YYYY-MM-DD, empty hides the progress bar
	End    string `json:"end"`
	Logo   string `json:"logo"`
}

// Years reads "Jan 2025 – Dec 2028" once both dates are filled in.
func (s School) Years() string {
	start, err1 := time.Parse(time.DateOnly, s.Start)
	end, err2 := time.Parse(time.DateOnly, s.End)
	if err1 != nil || err2 != nil {
		return ""
	}
	return start.Format("Jan 2006") + " – " + end.Format("Jan 2006")
}

type Love struct {
	Name  string `json:"name"`
	Desc  string `json:"desc"`
	Color string `json:"color"`
	Icon  string `json:"icon"`
	URL   string `json:"url"`
}

// Fact is a highlight beside the portrait that leads to its section.
type Fact struct {
	Icon  string `json:"icon"`
	Title string `json:"title"`
	Text  string `json:"text"`
	Link  string `json:"link"`
}

// Assistant is how the chat introduces itself. What it knows comes from the rest of the file.
type Assistant struct {
	Name      string     `json:"name"`
	Tagline   string     `json:"tagline"`
	Greeting  string     `json:"greeting"`
	Questions []Question `json:"questions"`
}

// Question is a suggestion in the chat. Four of them make a flower. Icon names a symbol in templates/icons.html.
// With an Answer it is not sent to the model, and Voice is the recording of that answer.
type Question struct {
	Ask    string `json:"ask"`
	Icon   string `json:"icon"`
	Answer string `json:"answer"`
	Voice  string `json:"voice"`
}

// GuideEntry is a built-in answer, for when the assistant cannot be reached.
type GuideEntry struct {
	Ask    string   `json:"ask"`
	Keys   []string `json:"keys"`
	Answer string   `json:"answer"`
	Go     string   `json:"go"`
}

// LoadContent reads and checks content.json, naming every problem at once.
func LoadContent(files fs.FS) (*Content, error) {
	raw, err := fs.ReadFile(files, "content.json")
	if err != nil {
		return nil, err
	}
	var c Content
	if err := json.Unmarshal(raw, &c); err != nil {
		var syntax *json.SyntaxError
		if errors.As(err, &syntax) {
			line := 1 + strings.Count(string(raw[:syntax.Offset]), "\n")
			return nil, fmt.Errorf("content.json line %d: %w", line, err)
		}
		return nil, fmt.Errorf("content.json: %w", err)
	}
	err = c.check(files)
	c.Projects, c.MoreProjects = real(c.Projects), real(c.MoreProjects)
	return &c, err
}

func (c *Content) check(files fs.FS) error {
	var errs []error
	bad := func(format string, args ...any) { errs = append(errs, fmt.Errorf("content.json: "+format, args...)) }

	if c.Person.Name() == "" {
		bad("person needs a name")
	}
	if !validEmail(c.Person.Email) {
		bad("person.email %q is not an email address", c.Person.Email)
	}
	if _, err := time.LoadLocation(c.Person.Timezone); err != nil {
		bad("person.timezone: %v", err)
	}
	if c.Assistant.Name == "" {
		bad("assistant needs a name")
	}
	if len(c.Skills) != 6 {
		bad("skills needs exactly 6 stages, found %d", len(c.Skills))
	}
	if len(c.Hero.Typed) == 0 {
		bad("hero.typed needs at least one line")
	}
	file := func(where, path string) {
		if path == "" {
			return
		}
		if _, err := fs.Stat(files, path); err != nil {
			bad("%s: file %q not found", where, path)
		}
	}
	link := func(where, raw string) {
		if raw == "" || strings.HasPrefix(raw, "#") {
			return
		}
		u, err := url.Parse(raw)
		if err != nil || (u.Scheme != "https" && u.Scheme != "http" && u.Scheme != "") {
			bad("%s: %q is not a web link", where, raw)
		}
	}
	for _, s := range c.Socials {
		link("socials "+s.Name, s.URL)
	}
	for _, t := range append(append([]Tech{}, c.TickerOne...), c.TickerTwo...) {
		file("ticker "+t.Name, iconPath(t.Icon))
	}
	for _, q := range c.Assistant.Questions {
		file("assistant "+q.Ask, q.Voice)
	}
	for _, s := range c.Skills {
		for _, l := range s.Logos {
			file("skills "+s.Name, iconPath(l))
		}
	}
	for _, p := range append(append([]Project{}, c.Projects...), c.MoreProjects...) {
		file("projects "+p.Name, p.Image)
		link("projects "+p.Name, p.Code)
		link("projects "+p.Name, p.Live)
		if p.Image == "" && !drawings[p.Thumb] {
			bad("projects %s: needs an image, or a thumb from the built-in list", p.Name)
		}
	}
	for _, a := range c.Achievements {
		for _, p := range a.Photos {
			file("achievements "+a.Name, p.Src)
		}
	}
	for _, s := range c.Education {
		file("education "+s.Name, s.Logo)
		for _, d := range []string{s.Start, s.End} {
			if _, err := time.Parse(time.DateOnly, d); d != "" && err != nil {
				bad("education %s: date %q should look like 2025-01-31", s.Name, d)
			}
		}
	}
	return errors.Join(errs...)
}

var drawings = map[string]bool{
	"ledger": true, "trace": true, "route": true, "letters": true, "uptime": true, "code": true, "chart": true,
}

func iconPath(name string) string {
	if name == "" {
		return ""
	}
	return "static/tech/" + name + ".svg"
}
