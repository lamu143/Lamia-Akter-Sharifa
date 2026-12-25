# পোর্টফোলিও (Go + Rust)

razib-miah.vercel.app-এর ডিজাইনে বানানো এক পেজের পোর্টফোলিও।

| অংশ | ভাষা | কাজ |
|---|---|---|
| `*.go` | Go | সার্ভার, পেজ তৈরি, contact form, static export |
| `client/` | Rust → WebAssembly | menu, theme, animation, carousel, card stack, form, site guide |
| `kit/` | Rust | ছবি কাটা, logo pattern, অব্যবহৃত CSS বাদ দেওয়া |
| `ripple/` | Zig → WebAssembly | About অংশের পদ্মপুকুরের ঢেউ |
| `web/` | TypeScript | WebAssembly চালু করা আর theme মনে রাখা |

## চালানো

সব build করা ফাইল সাথেই আছে, তাই শুধু Go (1.24+) থাকলেই চলবে:

```sh
go run .
```

তারপর http://localhost:8080 খুলুন।

## নিজের তথ্য বসানো

1. **লেখা:** `content.json` খুলে নাম, কাজ, প্রজেক্ট, লিংক বদলান। ভুল কিছু থাকলে চালানোর সময় কোথায় ভুল, সেটা বলে দেবে।
   ছবির পাশের তিনটা অর্জন বদলাতে `hero.facts` দেখুন।
2. **ছবি:** `source/portrait.jpg` বদলে দিন। `content.json`-এর `photo` অংশে কোন জায়গা থেকে কাটবে, সেটা দিন। তারপর `cargo run --release -p kit` চালান।
3. **প্রজেক্টের ছবি:** ছবিটা `static/img/`-এ রাখুন, আর প্রজেক্টে লিখুন `"image": "static/img/my-project.jpg"`। `"live"` আর `"code"` দিলে বোতাম আসবে।
4. **Achievement-এর ছবি:** `"photos": [{ "src": "static/img/prize.jpg", "alt": "…", "cap": "…" }]`
5. **পড়াশোনার progress bar:** `education`-এ `start` আর `end` দিন, যেমন `"2025-01-31"`।

## Safu (AI চ্যাটবট)

- Safu `content.json` পড়ে উত্তর দেয়। তাই লেখা বদলালে Safu-ও নতুন তথ্য জানে।
- Safu নিজের গলায় উত্তর পড়ে শোনায়, বাংলা আর English দুটোতেই। চ্যাটের উপরের স্পিকার বোতামে গলা চালু বা বন্ধ করা যায়।
- Free Gemini key-তে গলা বানানোর limit কম (প্রতি model-এ মিনিটে ৩ বার, দিনে ১০ বার)। Limit শেষ হলে browser-এর নিজের গলা পড়ে।
- Gemini API key থাকে `.env` ফাইলে: `GEMINI_API_KEY=...`। এই ফাইল কাউকে দেবেন না, GitHub-এও দেবেন না।
- নাম, শুরুর কথা আর সাজেস্ট করা প্রশ্ন বদলাতে `content.json`-এর `assistant` অংশ দেখুন। প্রশ্ন চারটাই রাখুন, চারটা মিলে একটা ফুল হয়। `icon`-এর নাম আসে `templates/icons.html` থেকে।
- Vercel-এ দিলে Project Settings → Environment Variables-এ `GEMINI_API_KEY` বসান। Docker-এ দিলে `-e GEMINI_API_KEY=...` দিন।

## কোড বদলালে

`./build.sh` চালান। লাগবে: Go, Rust (`wasm32-unknown-unknown` target সহ), Zig, TypeScript, আর `cargo install wasm-bindgen-cli --version 0.2.130`।
Zig যদি pip দিয়ে বসানো হয়: `ZIG="python3 -m ziglang" ./build.sh`

Test: `go test ./...` আর `cargo test`

## অনলাইনে দেওয়া

- **Vercel (static):** `go run . -export dist` চালিয়ে GitHub-এ push করুন, তারপর Vercel-এ import করুন। `vercel.json` তৈরি আছে। এখানে Go সার্ভার চলে না, তাই contact form মেসেজটা সাজিয়ে দেয়, আর visitor সেটা নিজের email থেকে পাঠায়।
- **Go সার্ভারসহ (Docker চলে এমন যেকোনো host):** `Dockerfile` তৈরি আছে। Contact form-এর মেসেজ জমা হয় `data/messages.jsonl` ফাইলে। তাই `/data`-তে একটা স্থায়ী disk লাগান, নইলে নতুন deploy-তে মেসেজ মুছে যাবে। Host-এর proxy থাকলে `TRUST_PROXY=1` দিন।

## লাইসেন্স

ফন্টগুলো (DM Serif Display, Instrument Serif, JetBrains Mono, Schibsted Grotesk, Hind Siliguri) SIL Open Font License-এর।
