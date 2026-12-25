//! Counts lines of program code per language, for the chart in the About section.
//! Markup and styles are design files, not programs, so they are not counted.

use crate::Result;
use serde::Serialize;
use std::{fs, path::Path};

const LANGUAGES: [(&str, &str); 4] = [("Rust", "rs"), ("Go", "go"), ("TS", "ts"), ("Zig", "zig")];
const FOLDERS: [&str; 5] = [".", "client/src", "kit/src", "ripple", "web"];

#[derive(Serialize)]
struct Count {
    name: &'static str,
    lines: usize,
}

pub fn build() -> Result<()> {
    let mut counts = vec![];
    for (name, ext) in LANGUAGES {
        let mut lines = 0;
        for folder in FOLDERS {
            for entry in fs::read_dir(Path::new(folder))? {
                let path = entry?.path();
                if path.extension().is_some_and(|e| e == ext) {
                    lines += count(&fs::read_to_string(path)?);
                }
            }
        }
        println!("{name}: {lines} lines");
        counts.push(Count { name, lines });
    }
    counts.sort_by_key(|c| std::cmp::Reverse(c.lines));
    Ok(fs::write("static/langs.json", serde_json::to_string(&counts)?)?)
}

fn count(text: &str) -> usize {
    text.lines().filter(|l| !l.trim().is_empty()).count()
}

#[cfg(test)]
mod tests {
    #[test]
    fn blank_lines_do_not_count() {
        assert_eq!(super::count("a\n\n  \nb\n"), 2);
    }
}
