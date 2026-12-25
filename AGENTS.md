# AGENTS.md

Guidance for coding agents working in this repository.

## Project Overview

Single-page personal portfolio built as a polyglot stack: **Go** renders/serves the site (and exports a static bundle), **Rust** powers client-side interactivity (compiled to WebAssembly) and build-time asset preparation, **Zig** moves the water of the pond in the About section (WebAssembly), and **TypeScript** boots the WASM modules and persists theme state.

Prebuilt artifacts in `static/` and `dist/` are checked in, so running the site only requires Go 1.24+.

## Architecture & Key Paths

- **Go server & renderer** (`module portfolio`, Go 1.24):
  - `main.go` — CLI entrypoint; embeds `content.json`, `templates/`, and `static/` via `//go:embed`.
  - `site.go` — `Site` initialization, template parsing (`templates/*.html`, `templates/art/*.html`, `templates/thumbs/*.html`), SHA-256 static fingerprinting, and in-memory `Render(static, sent)`.
  - `content.go` — `Content` schema and validation (`LoadContent`); validates emails, timezones, exact 6 skill stages, hero typed lines, referenced files, links, and `YYYY-MM-DD` education dates.
  - `view.go` — template view structs and helpers.
  - `server.go` — HTTP routes (`GET /{$}`, `GET /static/`, `POST /api/contact`, `POST /api/chat`, `GET /healthz`), in-memory gzip precompression, CSP & security headers, and request logging.
  - `contact.go` — `Inbox` contact form handler supporting both JSON (from Rust WASM) and plain form POST fallback; includes honeypot (`website`), field validation, per-visitor rate limiting (5 messages / 10 min), and JSONL persistence.
  - `assistant/` — the "Safu" chatbot (`POST /api/chat`): turns `content.json` into a system prompt, streams plain text from the Gemini Interactions API, tries several models, reads answers aloud (`voice.go`), and rate-limits visitors.
  - `api/chat.go` — the same chatbot as a Vercel function, for the static copy in `dist/`.
  - `export.go` — writes static `index.html` and copies `static/` to a target directory.
  - `site_test.go` — Go tests.
- **Rust workspace** (`Cargo.toml`, edition 2021, resolver 2):
  - `client/` (`client` crate, `cdylib` + `rlib`) — `wasm-bindgen = "=0.2.130"` frontend modules (`nav`, `theme`, `clock`, `scroll`, `guide`, `toggle`, `dom`, `pointer`, `ticker`, `gallery`, `typing`, `bloom`, `cursor`, `markup`, `reveal`, `matching`, `safu`, `voice`, `carousel`, `form`).
  - `kit/` (`kit` crate) — build-time generator reading `content.json` and `source/` to produce cropped portrait images, favicon, skill logo pattern tiles, pruned `static/site.css`, and `static/langs.json`.
- **Zig WASM** (`ripple/ripple.zig`) — freestanding `wasm32` water simulation compiled to `static/ripple.wasm`. `web/boot.ts` floats the lilies of `.pond` on it.
- **TypeScript bootstrap** (`web/`) — `boot.ts`, `theme.ts`, `client.d.ts`, `tsconfig.json`.
- **Content & assets**:
  - `content.json` — single source of truth for all page copy, metadata, projects, skills, research, achievements, experience, education, and site guide entries.
  - `source/` — original `portrait.jpg`, `style.css`, and `extra.css`.
  - `templates/` — Go HTML templates, SVG artwork (`art/`), and built-in project thumbnail drawings (`thumbs/`).
  - `static/` — generated/committed runtime assets (CSS, JS, WASM, fonts, icons, images).
  - `dist/` — exported static site for hosts without a Go runtime (configured via `vercel.json`).

## Common Commands

- **Run local server** (Go 1.24+ only):
  ```sh
  go run .
  ```
  Serves on `http://localhost:8080`.
- **CLI flags & environment variables**:
  - `-addr` (default `:$PORT` or `:8080`)
  - `-export <dir>` — export static site and exit (e.g. `go run . -export dist`)
  - `-inbox <path>` (default `data/messages.jsonl`) — contact form JSONL output
  - `GEMINI_API_KEY` (from the environment or a private `.env` file) turns the chatbot on; `GEMINI_MODEL` puts another model first
  - `-trust-proxy` (or `TRUST_PROXY=1`) — read client IP from the last `X-Forwarded-For` hop
- **Run tests**:
  ```sh
  go test ./...
  cargo test
  ```
- **Regenerate assets only** (after changing `source/portrait.jpg`, `source/*.css`, `content.json` photo crop, or skill logos):
  ```sh
  cargo run --release -p kit
  ```
- **Full rebuild** (requires Go, Rust + `wasm32-unknown-unknown`, Zig, `tsc`, `wasm-bindgen-cli 0.2.130`; `wasm-opt` optional):
  ```sh
  ./build.sh
  ```
  If Zig is installed via Python: `ZIG="python3 -m ziglang" ./build.sh`

## Conventions & Gotchas

- **Keep `wasm-bindgen` pinned**: `client/Cargo.toml` pins `wasm-bindgen = "=0.2.130"`; the CLI version must match exactly.
- **Edit sources, not generated outputs**: Update `content.json`, `source/`, `templates/`, `client/`, `kit/`, `ripple/`, or `web/`, then rebuild (`./build.sh` or `cargo run --release -p kit`). Keep `static/` and `dist/` in sync when committing changes because Go embeds `static/` and `vercel.json` serves `dist/`.
- **Exact skill count**: `content.go` enforces `len(c.Skills) == 6`.
- **Static export mode**: When `Static` is true (exported to `dist/`), the contact form degrades gracefully because no Go `/api/contact` server is present.
- **CSP compliance**: `server.go` sets `script-src 'self' 'wasm-unsafe-eval'`; avoid adding external script origins or inline scripts.
- **Self-contained deployment**: `Dockerfile` builds a static `CGO_ENABLED=0` binary into a `FROM scratch` image with `VOLUME /data` and `-inbox /data/messages.jsonl`. Note `import _ "time/tzdata"` is required so timezones work in `scratch`.
