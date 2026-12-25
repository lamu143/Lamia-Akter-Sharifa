package main

import (
	"io/fs"
	"os"
	"path/filepath"
)

// Export writes the page and its files to a folder that any static host can serve.
func (s *Site) Export(dir string) error {
	page, err := s.Render(true, false)
	if err != nil {
		return err
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "index.html"), page, 0o644); err != nil {
		return err
	}
	return fs.WalkDir(s.files, "static", func(name string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		out := filepath.Join(dir, filepath.FromSlash(name))
		if d.IsDir() {
			return os.MkdirAll(out, 0o755)
		}
		body, err := fs.ReadFile(s.files, name)
		if err != nil {
			return err
		}
		return os.WriteFile(out, body, 0o644)
	})
}
