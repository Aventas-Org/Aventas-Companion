//! Writes the sample player's rounds, fights and teammates for the website's
//! tracker, so the app and the website show the same made-up player.
//!
//! cargo run -p aventas-core --example sample_for_website -- ../Aventas-website/public/sample

use std::fs;

use aventas_core::api::{Api, Transport};
use aventas_core::demo::Demo;
use serde_json::Value;

/// Positions are centimetres; half a metre of a decimal helps nobody.
fn trim(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.retain(|_, field| !field.is_null());
            for (key, field) in fields {
                match field.as_f64() {
                    Some(number) if key == "x" || key == "y" => *field = Value::from(number.round() as i64),
                    Some(number) if field.is_f64() => *field = Value::from((number * 100.0).round() / 100.0),
                    _ => trim(field),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(trim),
        _ => {}
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).ok_or("Name the folder to write to.")?;
    fs::create_dir_all(&folder)?;
    let demo = Demo::default();
    let save = |name: &str, path: &str, part: Option<&str>| -> Result<(), Box<dyn std::error::Error>> {
        let mut body: Value = serde_json::from_str(&demo.send(&format!("/api/companion/{path}"), None)?.body)?;
        if let Some(part) = part {
            body = body[part].take();
        }
        trim(&mut body);
        fs::write(format!("{folder}/{name}.json"), serde_json::to_string(&body)?)?;
        Ok(())
    };
    save("combat", "combat?period=all", None)?;
    save("teammates", "teammates", None)?;
    for game in Api::new(Demo::default()).matches(0, 200)?.matches {
        save(&game.id, &format!("matches/{}", game.id), Some("lobby"))?;
    }
    Ok(())
}
