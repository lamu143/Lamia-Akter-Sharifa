package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"html/template"
	"io/fs"
	"time"
)

// Site holds everything needed to draw the page: content, templates and files.
type Site struct {
	files   fs.FS
	content *Content
	langs   []LangBar
	tmpl    *template.Template
	version string
	zone    *time.Location
	clock   func() time.Time
}

func NewSite(files fs.FS) (*Site, error) {
	c, err := LoadContent(files)
	if err != nil {
		return nil, err
	}
	langs, err := loadLangs(files)
	if err != nil {
		return nil, err
	}
	zone, err := time.LoadLocation(c.Person.Timezone)
	if err != nil {
		return nil, err
	}
	s := &Site{files: files, content: c, langs: langs, zone: zone, clock: time.Now}
	s.tmpl, err = template.New("").Funcs(s.funcs()).ParseFS(files,
		"templates/*.html", "templates/art/*.html", "templates/thumbs/*.html")
	if err != nil {
		return nil, err
	}
	s.version, err = fingerprint(files)
	return s, err
}

func (s *Site) now() time.Time { return s.clock().In(s.zone) }

// Render draws the whole page in memory, so an error never leaves half a page behind.
func (s *Site) Render(static, sent bool) ([]byte, error) {
	var b bytes.Buffer
	err := s.tmpl.ExecuteTemplate(&b, "page", Page{
		Content: s.content, Now: s.now(), Langs: s.langs, Static: static, Sent: sent, Version: s.version,
	})
	return b.Bytes(), err
}

// fingerprint changes whenever a static file does, so browsers can cache them for a year.
func fingerprint(files fs.FS) (string, error) {
	h := sha256.New()
	err := fs.WalkDir(files, "static", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		body, err := fs.ReadFile(files, path)
		h.Write([]byte(path))
		h.Write(body)
		return err
	})
	return hex.EncodeToString(h.Sum(nil))[:10], err
}
