//! Everything interactive on the page. The page itself works without this:
//! each module only adds to HTML that is already complete.

mod bloom;
mod carousel;
mod clock;
mod cursor;
mod dom;
mod form;
mod gallery;
mod guide;
mod markup;
mod matching;
mod nav;
mod pointer;
mod reveal;
mod safu;
mod scroll;
mod theme;
mod ticker;
mod toggle;
mod typing;
mod voice;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    // One missing element should cost one feature, so modules bow out with `None`.
    let _ = theme::start();
    let _ = nav::start();
    toggle::start();
    typing::start();
    ticker::start();
    let _ = carousel::start();
    let _ = bloom::start();
    let _ = scroll::start();
    pointer::start();
    let _ = cursor::start();
    let _ = gallery::start();
    let _ = form::start();
    let _ = guide::start();
    let _ = safu::start();
    let _ = clock::start();
    reveal::start();
    dom::run_scroll();
}
