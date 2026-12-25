<div align="center">

# Lamia Akter Sharifa

**A portfolio in chocolate and petal pink, with a small talking flower called Safu.**

[**Visit the live site**](https://lamia-akter-sharifa.vercel.app) · [What is inside](#what-is-inside) · [Run it](#run-it) · [বাংলা গাইড](#বাংলা-গাইড)

<a href="https://lamia-akter-sharifa.vercel.app"><img src="docs/home.webp" alt="The home page in the dark theme: Lamia's portrait inside a flower of soft petals" width="100%"></a>

![Go](https://img.shields.io/badge/Go-1.24-7E3A50?logo=go&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-WebAssembly-7E3A50?logo=rust&logoColor=white)
![Zig](https://img.shields.io/badge/Zig-WebAssembly-7E3A50?logo=zig&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-7E3A50?logo=typescript&logoColor=white)
![Vercel](https://img.shields.io/badge/Live_on-Vercel-C4688A?logo=vercel&logoColor=white)

</div>

Lamia studies CSE at Daffodil International University, works in its AR/VR & Game Development Lab, and builds AI tools for real needs, like [ShasthoGrid](https://lamia-akter-sharifa.vercel.app/#projects). This repository is the whole website: one page, no framework, and no JavaScript library.

## What is inside

| Light theme | Skills, as a flower that turns while you scroll |
|:---:|:---:|
| <img src="docs/light.webp" alt="The home page in the light theme"> | <img src="docs/skills.webp" alt="Six petals, one for each skill area, with Frontend chosen"> |

- **Safu, the chat flower.** Answers questions about Lamia in English and Bangla, and says the answers aloud in a voice made for Safu. The mouth moves with the sound.
- **Works on every screen,** from a 320 px phone to a 2560 px monitor, also with a phone on its side.
- **Works without scripts.** The page is complete HTML. WebAssembly only adds the movement.
- **Light and dark themes,** keyboard control, and less movement for people who ask their device for it.
- **One file for all the words.** Everything on the page, and everything Safu knows, comes from [`content.json`](content.json).

<div align="center">
<img src="docs/phone.webp" alt="The home page on a phone" width="24%">
<img src="docs/phone-light.webp" alt="The light theme on a phone" width="24%">
<img src="docs/safu.webp" alt="Safu says hello" width="24%">
<img src="docs/chat.webp" alt="Safu reads an answer aloud" width="24%">
</div>

## Run it

The built files are in the repository, so [Go](https://go.dev/dl/) 1.24 or newer is all you need:

```sh
git clone https://github.com/lamu143/Lamia-Akter-Sharifa.git
cd Lamia-Akter-Sharifa
go run .
```

Open <http://localhost:8080>.

To let Safu answer free questions, put a [Gemini API key](https://aistudio.google.com/apikey) in a file named `.env`. Git ignores this file, so the key stays on your computer.

```sh
GEMINI_API_KEY=your-key
```

Without a key, Safu still says hello and answers the four suggested questions with recordings.

## How it is built

| Part | Language | What it does |
|---|---|---|
| `*.go`, `assistant/`, `api/` | Go | Makes the page, serves it, receives messages, and talks to Gemini for Safu |
| `client/` | Rust → WebAssembly | Menu, themes, the skill flower, the gallery, the form, and Safu's face and voice |
| `ripple/` | Zig → WebAssembly | The water in the lily pond |
| `web/` | TypeScript | Starts the WebAssembly and remembers the theme |
| `kit/` | Rust | Prepares pictures, icons and CSS before a build |
| `templates/`, `source/` | HTML, CSS | The page and its styles |

**Tests:** `go test ./...` and `cargo test`

**Going live:** Vercel serves the `dist/` folder and runs `api/chat.go` for Safu. After a change, run `go run . -export dist` and push to `main`. For a host with Docker, the `Dockerfile` is ready.

---

## বাংলা গাইড

সাইটের মালিকের জন্য: নিজের তথ্য কীভাবে বদলাবেন।

### নিজের তথ্য বসানো

1. **লেখা:** `content.json` খুলে নাম, কাজ, প্রজেক্ট, লিংক বদলান। ভুল কিছু থাকলে চালানোর সময় কোথায় ভুল, সেটা বলে দেবে। ছবির পাশের তিনটা অর্জন আছে `hero.facts`-এ।
2. **প্রজেক্টের ছবি:** ছবিটা `static/img/`-এ রাখুন, আর প্রজেক্টে লিখুন `"image": "static/img/my-project.webp"`। `"live"` আর `"code"` দিলে বোতাম আসবে।
3. **Achievement-এর ছবি:** `"photos": [{ "src": "static/img/prize.webp", "alt": "…", "cap": "…" }]`
4. **পড়াশোনার progress bar:** `education`-এ `start` আর `end` দিন, যেমন `"2025-01-31"`।
5. **যা এখনো লুকানো:** যে প্রজেক্টের `chip` "Sample preview", সেটা সাইটে দেখায় না। আসল তথ্য বসিয়ে `chip` বদলালে দেখাবে। Email-ও আসলটা বসালে তবেই দেখাবে।

বদলানোর পর:

```sh
go run . -export dist
go test ./...
git add -A && git commit -m "Update content" && git push
```

Push করলে Vercel নিজেই নতুন version live করে।

### Safu

- Safu `content.json` পড়ে উত্তর দেয়। তাই লেখা বদলালে Safu-ও নতুন তথ্য জানে।
- **Live সাইটে Safu-কে চালু করতে** Vercel → Project Settings → Environment Variables-এ `GEMINI_API_KEY` বসিয়ে Redeploy দিন। Docker-এ দিলে `-e GEMINI_API_KEY=...` দিন।
- এই key কাউকে দেবেন না, GitHub-এও দেবেন না।
- Free key-তে গলা বানানোর limit কম: প্রতি model-এ মিনিটে ৩ বার, দিনে ১০ বার। Limit শেষ হলে browser-এর নিজের গলা পড়ে।
- নাম, শুরুর কথা আর চারটা প্রশ্ন আছে `content.json`-এর `assistant` অংশে। প্রশ্ন চারটাই রাখুন, চারটা মিলে একটা ফুল হয়। কোনো প্রশ্নের `answer` বদলালে তার `voice`-ও নতুন করে record করুন, অথবা `voice` মুছে দিন।

### কোড বদলালে

⚠️ `./build.sh` আর `kit` চালানোর আগে backup রাখুন। এগুলো `static/site.css`, `static/img/portrait*.jpg` আর `favicon.svg` নতুন করে লেখে, অথচ এগুলো হাতে ঠিক করা।

লাগবে: Go, Rust (`wasm32-unknown-unknown` target সহ), Zig, TypeScript, আর `cargo install wasm-bindgen-cli --version 0.2.130`। Zig যদি pip দিয়ে বসানো হয়: `ZIG="python3 -m ziglang" ./build.sh`

### Contact form

- **Vercel-এ** Go সার্ভার চলে না, তাই form মেসেজটা সাজিয়ে দেয়, আর visitor সেটা নিজে পাঠায়।
- **Docker-এ** মেসেজ জমা হয় `/data/messages.jsonl` ফাইলে। `/data`-তে একটা স্থায়ী disk লাগান, নইলে নতুন deploy-তে মেসেজ মুছে যাবে। Host-এর proxy থাকলে `TRUST_PROXY=1` দিন।

## Credits

Fonts: DM Serif Display, Instrument Serif, JetBrains Mono, Schibsted Grotesk and Hind Siliguri, all under the SIL Open Font License. The first layout followed [razib-miah.vercel.app](https://razib-miah.vercel.app).
