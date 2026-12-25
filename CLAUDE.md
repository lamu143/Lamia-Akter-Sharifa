# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

@AGENTS.md

AGENTS.md (imported above) covers the file map, commands, CLI flags and basic conventions. This file adds only what it leaves out. `README.md` is the public page of the repository: English first, then the owner's guide in Bengali. Its pictures are in `docs/`.

## More commands

```sh
go test -run TestExport ./...                      # one Go test
cargo test -p kit keeps_used_and_drops_unused      # one Rust test
go run . -export dist                              # refresh dist/ (needs only Go)
```

`rustfmt.toml` sets the Rust style (`max_width = 120`). No linter is configured.

## How the parts fit together

- **Build order matters.** `build.sh` runs client WASM → ripple WASM → `tsc` → `kit` → `go build` → export. `kit` writes into `static/`, Go embeds `static/`, and `dist/` is exported from the Go binary.
- **Everything is embedded at compile time.** After editing `content.json`, `templates/` or `static/`, restart `go run .`. There is no hot reload.
- **`content.json` has two readers**: the Go `Content` struct (`content.go`) and a smaller serde struct in `kit/src/main.rs` (`person.initial`, `photo`, `skills[].logos`). `photo` is read only by `kit`.
- **The page is complete HTML without scripts.** Each client module only enhances existing markup and returns early if its element is missing. Renaming an id or class in `templates/` can therefore silently disable a feature, so search `client/src`, `web/` and `static/ach-modal.js` first.
- **Caching:** the `static/` fingerprint is passed as `?v={{.Version}}`, and `web/boot.ts` forwards the query to the WASM files. Give new asset URLs in templates the same suffix.

## Gotchas

- **Do not run `kit` or `./build.sh` over this tree without a backup.** `static/site.css`, `static/img/portrait*.jpg` and `static/img/favicon.svg` were edited by hand and differ from what `kit` writes, so it would overwrite them. For styles, edit `source/extra.css` and the matching tail of `static/site.css`.
- **`static/boot.js` was synced by hand** with `web/boot.ts`. It imports `client.js` with the `?v=` version; without that a cached `client.js` fails against a new `client_bg.wasm`.
- **Skill flower:** petals are radio inputs, so picking works in plain CSS. `client/src/bloom.rs` pins the flower (`.bloom-track.is-pinned`) and maps page scroll to petals, but only if flower and text fit the screen and motion is allowed.
- **Safu, the chat flower:** `client/src/safu.rs` turns the face toward the pointer (`--gx`, `--gy`), `guide.rs` sets the moods on the panel (`has-chat`, `is-thinking`, `is-talking`, `is-happy`), and `source/extra.css` draws them. The four `assistant.questions` form one flower, so keep four; each `icon` is a symbol in `templates/icons.html`.
- **Safu's voice:** `client/src/voice.rs` posts `{"say": …}` to `/api/chat`, and `assistant/voice.go` streams raw 24 kHz samples back. The free Gemini tier allows 3 recordings a minute and 10 a day per model, so one answer is one request, and the browser's own voice takes over when the server refuses. Each language has its own voice, designed for Safu and stored in the project of the API key; `Zephyr` stands in for keys from other projects. The greeting is a recording, `static/voice/hello.mp3`: record it again after changing the voices. A question in `assistant.questions` can carry its own `answer` and a recording of it (`voice`), and then nothing is sent to the model.
- **Sample text stays hidden:** `LoadContent` drops projects whose `chip` is "Sample preview", and `Person.HasEmail` hides an `@example.com` address. With one project left, the `feature` template replaces the carousel.
- **Vercel:** the function reads `assistant/site.json`, a copy of `content.json` that `-export` writes. A test fails when it is old.
- **Photos:** the originals of the `.webp` files in `static/img` are in `source/photos` and `static/img/portrait.jpg`.
- **Colours:** the live palette is in `source/extra.css` ("Colour: melted chocolate with flower petals in it"), and overrides the one in `source/style.css`. Each section mixes in its own `--ta`, `--tb` (text) and `--wa`, `--wb` (bright washes). The water has its own colours in `web/boot.ts`.
- **Hero:** the petals around the portrait are the `wreath` template in `templates/parts.html`, coloured by the `wr…` gradients in `templates/icons.html`. The three highlights are `hero.facts` in `content.json`.
- **Letter pointer:** `client/src/cursor.rs` hides the normal pointer through `html.has-cursor`. Fields and open dialogs must keep the normal one.
- **Chatbot:** the Gemini key lives only in `.env` or the host's settings. Never put it in `content.json`, `templates/` or `static/`, which are public. `assistant/brief.go` lists the `content.json` keys the model does not see and drops entries whose `chip` is "Sample preview". Answers may end in `[[go:section]]`, which `client/src/markup.rs` turns into a button. Without a server the client uses the `guide` entries.
- `.backup/` holds earlier designs. It is not part of the build.
- **`static/ach-modal.js` is handwritten**, although it sits among generated files. It runs the achievements photo dialog and has no source elsewhere, so edit it directly.
- **CSS pruning:** `kit` keeps a rule from `source/style.css` only if all its class and id names appear as words in `templates/`, `client/src` or `web/`. It does not scan `static/ach-modal.js` or `content.json`, so put styles for classes used only there in `source/extra.css`, which is appended unpruned.
- **CSS without Rust:** `static/site.css` ends with an exact copy of `source/extra.css`. If `cargo` is unavailable, make the same edit in both files, then re-export `dist/`.
- **New project thumbnails** need both a `{{define "thumb-<name>"}}` template in `templates/thumbs/` and a `<name>` entry in the `drawings` map in `content.go`.
- **Text and colours from content:** the `rich` template helper escapes text and turns `**word**` into bold. `color` accepts only hex values or `var(--token)`, and falls back to `var(--a2)` for anything else.
- `-export` overwrites files but does not delete old ones. `build.sh` removes `dist/` first.
