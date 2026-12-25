//! Safu's voice. The server turns an answer into sound, and it plays while it is still arriving.
//! When the server has no voice to give, the browser reads the answer instead. The greeting is a
//! recording in static/voice/. Sound starts only after a click or a key, as browsers demand.

use crate::{
    dom::*,
    markup::{blocks, split_marker, Bit, Block},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AnalyserNode, AudioBuffer, AudioContext, AudioContextOptions, HtmlElement, ReadableStreamDefaultReader,
    RequestInit, Response, SpeechSynthesisUtterance, SpeechSynthesisVoice,
};

const CHOICE: &str = "safu-voice"; // "off" when the visitor wants silence
const RATE: f32 = 24_000.0; // samples a second, as the server sends them
const HEAD_START: f64 = 0.15; // seconds kept in hand against a slow network
const LONGEST: usize = 900; // letters read in one go

pub struct Voice {
    panel: HtmlElement,
    button: HtmlElement,
    server: String,
    on: Cell<bool>,
    greeted: Cell<bool>,
    sound: RefCell<Option<(AudioContext, AnalyserNode)>>,
    until: Cell<f64>,    // when the sound that is lined up ends
    turn: Cell<u32>,     // goes up whenever the voice has to stop
    loading: Cell<bool>, // more sound is on its way
}

impl Voice {
    pub fn new(panel: HtmlElement, button: HtmlElement, server: String) -> Rc<Self> {
        let saved = win().local_storage().ok().flatten().and_then(|store| store.get_item(CHOICE).ok()?);
        let voice = Rc::new(Voice {
            panel,
            button,
            server,
            on: Cell::new(saved.as_deref() != Some("off")),
            greeted: Cell::default(),
            sound: RefCell::default(),
            until: Cell::default(),
            turn: Cell::default(),
            loading: Cell::default(),
        });
        voice.show();
        voice
    }

    fn show(&self) {
        attr(&self.button, "aria-pressed", if self.on.get() { "true" } else { "false" });
    }

    /// Turns the voice on or off, and returns the new state.
    pub fn switch(&self) -> bool {
        let on = !self.on.get();
        self.on.set(on);
        self.show();
        if let Ok(Some(store)) = win().local_storage() {
            let _ = store.set_item(CHOICE, if on { "on" } else { "off" });
        }
        if on {
            self.wake();
        } else {
            self.hush();
        }
        on
    }

    /// Gets the sound ready. Has to run inside a click or a key press.
    pub fn wake(&self) {
        if !self.on.get() {
            return;
        }
        let mut sound = self.sound.borrow_mut();
        if sound.is_none() {
            let options = AudioContextOptions::new();
            options.set_sample_rate(RATE);
            *sound = AudioContext::new_with_context_options(&options).ok().and_then(|ctx| {
                let meter = ctx.create_analyser().ok()?;
                meter.set_fft_size(512);
                Some((ctx, meter))
            });
        }
        if let Some((ctx, _)) = &*sound {
            let _ = ctx.resume();
        }
    }

    /// Stops talking at once.
    pub fn hush(&self) {
        self.turn.set(self.turn.get() + 1);
        self.until.set(0.0);
        self.loading.set(false);
        let mut sound = self.sound.borrow_mut();
        if let Some((ctx, meter)) = sound.take() {
            // Everything lined up hangs on the old meter, so a new one is silent.
            let _ = meter.disconnect();
            *sound = ctx.create_analyser().ok().map(|meter| {
                meter.set_fft_size(512);
                (ctx, meter)
            });
        }
        if let Ok(synth) = win().speech_synthesis() {
            synth.cancel();
        }
    }

    /// Says hello by itself, but only the first time the chat opens.
    pub fn greet(self: &Rc<Self>) {
        if self.on.get() && !self.greeted.replace(true) {
            self.hello();
        }
    }

    pub fn hello(self: &Rc<Self>) {
        let Some(url) = self.button.get_attribute("data-hello") else { return };
        self.begin(move |me, turn| async move {
            let _ = me.recording(&url, turn).await;
        });
    }

    /// Reads an answer aloud, or plays the recording of it.
    pub fn say(self: &Rc<Self>, answer: &str, recording: Option<String>) {
        let parts = pieces(&spoken(answer), LONGEST);
        if !self.on.get() || parts.is_empty() {
            return;
        }
        self.begin(move |me, turn| async move {
            if let Some(url) = recording {
                if me.recording(&url, turn).await.is_ok() {
                    return;
                }
            }
            for part in parts {
                let heard = me.stream(&part, turn).await.unwrap_or(false);
                if me.turn.get() != turn {
                    return;
                }
                if !heard {
                    browser(&part);
                }
            }
        });
    }

    fn begin<F: std::future::Future<Output = ()> + 'static>(
        self: &Rc<Self>,
        work: impl FnOnce(Rc<Self>, u32) -> F + 'static,
    ) {
        self.hush();
        self.loading.set(true);
        let (me, turn) = (self.clone(), self.turn.get());
        me.clone().mouth(turn);
        spawn_local(async move {
            work(me.clone(), turn).await;
            if me.turn.get() == turn {
                me.loading.set(false);
            }
        });
    }

    /// Plays a sound file.
    async fn recording(&self, url: &str, turn: u32) -> Result<(), JsValue> {
        let response: Response = JsFuture::from(win().fetch_with_str(url)).await?.dyn_into()?;
        if !response.ok() {
            return Err(JsValue::NULL);
        }
        let file = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
        let ctx = self.sound.borrow().as_ref().map(|(ctx, _)| ctx.clone()).ok_or(JsValue::NULL)?;
        let sound: AudioBuffer = JsFuture::from(ctx.decode_audio_data(&file)?).await?.dyn_into()?;
        if self.turn.get() == turn {
            self.line_up(&sound)?;
        }
        Ok(())
    }

    /// Plays what the server sends, while it is sending. Returns whether there was anything to hear.
    async fn stream(&self, text: &str, turn: u32) -> Result<bool, JsValue> {
        let ctx = self.sound.borrow().as_ref().map(|(ctx, _)| ctx.clone()).ok_or(JsValue::NULL)?;
        let options = RequestInit::new();
        options.set_method("POST");
        options.set_body(&serde_json::json!({ "say": text }).to_string().into());
        let response: Response =
            JsFuture::from(win().fetch_with_str_and_init(&self.server, &options)).await?.dyn_into()?;
        let Some(body) = response.body().filter(|_| response.ok()) else { return Ok(false) };
        let reader: ReadableStreamDefaultReader = body.get_reader().dyn_into()?;
        let (mut rest, mut heard) = (vec![], false);
        // A line that breaks half way ends the sentence early. Starting over would be worse.
        while let Ok(chunk) = JsFuture::from(reader.read()).await {
            if self.turn.get() != turn {
                let _ = reader.cancel();
                return Ok(true);
            }
            if js_sys::Reflect::get(&chunk, &"done".into())?.is_truthy() {
                break;
            }
            rest.extend(js_sys::Reflect::get(&chunk, &"value".into())?.dyn_into::<js_sys::Uint8Array>()?.to_vec());
            let samples = samples(&mut rest);
            if !samples.is_empty() {
                let sound = ctx.create_buffer(1, samples.len() as u32, RATE)?;
                sound.copy_to_channel(&samples, 0)?;
                self.line_up(&sound)?;
                heard = true;
            }
        }
        Ok(heard)
    }

    /// Puts a sound right behind the one before it.
    fn line_up(&self, sound: &AudioBuffer) -> Result<(), JsValue> {
        let hold = self.sound.borrow();
        let (ctx, meter) = hold.as_ref().ok_or(JsValue::NULL)?;
        let source = ctx.create_buffer_source()?;
        source.set_buffer(Some(sound));
        source.connect_with_audio_node(meter)?;
        meter.connect_with_audio_node(&ctx.destination())?;
        let now = ctx.current_time();
        let at = if self.until.get() > now { self.until.get() } else { now + HEAD_START };
        source.start_with_when(at)?;
        self.until.set(at + sound.duration());
        Ok(())
    }

    /// Opens the mouth as far as the sound is loud, for as long as there is any.
    fn mouth(self: Rc<Self>, turn: u32) {
        let mut wave = [0f32; 512];
        let talks = win().speech_synthesis().is_ok_and(|s| s.speaking() || s.pending());
        let (mut playing, mut open) = (talks, 0.0);
        if talks {
            open = (js_sys::Date::now() / 75.0).sin().abs(); // the browser does not tell how loud it is
        } else if let Some((ctx, meter)) = &*self.sound.borrow() {
            playing = ctx.current_time() < self.until.get();
            meter.get_float_time_domain_data(&mut wave);
            open = loudness(&wave);
        }
        let same = self.turn.get() == turn;
        let goes_on = same && (playing || self.loading.get());
        // A newer turn has a mouth loop of its own, and the class belongs to that one.
        if same || !self.loading.get() {
            class(&self.panel, "is-speaking", same && playing);
            var(&self.panel, "--say", &format!("{open:.2}"));
        }
        if goes_on {
            next_frame(move || self.mouth(turn));
        }
    }
}

/// How wide the mouth is for a stretch of sound, from 0 to 1.
fn loudness(wave: &[f32]) -> f64 {
    let power = wave.iter().map(|v| f64::from(v * v)).sum::<f64>() / wave.len().max(1) as f64;
    (power.sqrt() * 4.5).min(1.0)
}

/// Takes the complete samples out of `bytes`, and leaves half a sample for the next time.
fn samples(bytes: &mut Vec<u8>) -> Vec<f32> {
    let whole = bytes.len() / 2 * 2;
    let taken: Vec<u8> = bytes.drain(..whole).collect();
    taken.chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect()
}

/// The words of an answer, without signs that are only for the eye.
fn spoken(answer: &str) -> String {
    let mut lines = vec![];
    for block in blocks(split_marker(answer).0) {
        let (Block::Line(bits) | Block::Item(bits)) = block;
        let mut line = String::new();
        for bit in bits {
            let (Bit::Text(text) | Bit::Bold(text) | Bit::Link(text, _)) = bit;
            line += &text;
        }
        let mut line = line.trim().to_string();
        if line.ends_with(char::is_alphanumeric) {
            line.push(if bangla(&line) { '।' } else { '.' });
        }
        lines.push(line);
    }
    lines.join(" ")
}

/// Cuts a long text after a sentence, or else after a word, so no piece has more than `most` letters.
fn pieces(text: &str, most: usize) -> Vec<String> {
    let (mut out, mut rest) = (vec![], text.trim());
    while let Some((limit, _)) = rest.char_indices().nth(most) {
        let part = &rest[..limit];
        let sentence =
            part.rmatch_indices(' ').map(|(at, _)| at).find(|at| part[..*at].ends_with(['.', '!', '?', '।']));
        let at = sentence.or_else(|| part.rfind(' ')).filter(|at| *at > 0).unwrap_or(limit);
        out.push(rest[..at].trim().to_string());
        rest = rest[at..].trim_start();
    }
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out
}

fn bangla(text: &str) -> bool {
    text.chars().any(|c| ('\u{980}'..='\u{9ff}').contains(&c))
}

/// Lets the browser read, with the sweetest voice it has. It stays quiet without a voice for Bangla.
fn browser(text: &str) -> Option<()> {
    let synth = win().speech_synthesis().ok()?;
    let words = SpeechSynthesisUtterance::new_with_text(text).ok()?;
    let lang = if bangla(text) { "bn" } else { "en" };
    let voices: Vec<SpeechSynthesisVoice> =
        synth.get_voices().iter().filter_map(|v| v.dyn_into().ok()).collect::<Vec<_>>();
    let mut fitting = voices.iter().filter(|v| v.lang().to_lowercase().starts_with(lang)).collect::<Vec<_>>();
    let sweet = ["Samantha", "Aria", "Jenny", "Nabanita", "Tanishaa", "Google", "Zira", "Karen", "Female"];
    fitting.sort_by_key(|v| sweet.iter().position(|name| v.name().contains(name)).unwrap_or(sweet.len()));
    match fitting.first() {
        Some(voice) => words.set_voice(Some(voice)),
        None if lang == "bn" => return None,
        None => {}
    }
    words.set_lang(if lang == "bn" { "bn-BD" } else { "en-US" });
    words.set_pitch(1.65);
    words.set_rate(1.0);
    synth.speak(&words);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_only_the_words() {
        assert_eq!(
            spoken("**Lamia** built [it](https://a.co)\n\n- ShasthoGrid\n- স্কিল\nReady?\n[[go:skills]]"),
            "Lamia built it. ShasthoGrid. স্কিল। Ready?"
        );
        assert_eq!(spoken("[[go:skills]]"), "");
    }

    #[test]
    fn cuts_long_answers_between_sentences() {
        assert_eq!(pieces("One. Two three. Four", 16), ["One. Two three.", "Four"]);
        assert_eq!(pieces("আমি সাফু। হাই", 10), ["আমি সাফু।", "হাই"]);
        assert_eq!(pieces("abcdefgh", 3), ["abc", "def", "gh"]);
        assert_eq!(pieces("a b", 9), ["a b"]);
        assert!(pieces(" ", 9).is_empty());
    }

    #[test]
    fn keeps_half_a_sample_for_later() {
        let mut bytes = vec![0, 0x40, 0, 0xC0, 7];
        assert_eq!(samples(&mut bytes), [0.5, -0.5]);
        assert_eq!(bytes, [7]);
        assert_eq!(loudness(&[0.0; 8]), 0.0);
        assert_eq!(loudness(&[0.9; 8]), 1.0);
    }
}
