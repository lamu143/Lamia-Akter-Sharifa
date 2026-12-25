//! Prepares everything the Go server embeds: photo sizes, logo patterns, a
//! stylesheet with only the rules this page uses, and the language count.

mod css;
mod langs;
mod patterns;
mod photo;

use serde::Deserialize;
use std::{error::Error, fs, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The few parts of content.json that shape the built files.
#[derive(Deserialize)]
pub struct Content {
    person: Person,
    photo: photo::Crop,
    skills: Vec<Skill>,
}

#[derive(Deserialize)]
struct Person {
    initial: String,
}

#[derive(Deserialize)]
struct Skill {
    logos: Vec<String>,
}

fn main() -> Result<()> {
    let content: Content = serde_json::from_str(&fs::read_to_string("content.json")?)?;
    fs::create_dir_all("static/img")?;

    photo::build(Path::new("source/portrait.jpg"), &content.photo)?;
    patterns::favicon(&content.person.initial)?;
    let logos: Vec<_> = content.skills.iter().map(|s| s.logos.as_slice()).collect();
    patterns::tiles(&logos)?;
    css::build()?;
    langs::build()?;
    Ok(())
}
