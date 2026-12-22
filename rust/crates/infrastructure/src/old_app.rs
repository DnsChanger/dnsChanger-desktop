//! The one thing ever changed in the Electron app's data file: whether it updates itself.
//!
//! The installer turns it off while it works, because 2.3.x would otherwise quit and
//! run a failing installer again at every start.

use std::io;
use std::path::Path;

const KEY: &str = "\"autoUpdate\"";

/// Changes only the value, so putting it back restores the file exactly.
pub fn set_auto_update(file: &Path, enabled: bool) -> io::Result<()> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    match with_value(&text, enabled) {
        Some(changed) if changed != text => std::fs::write(file, changed),
        _ => Ok(()),
    }
}

fn with_value(text: &str, enabled: bool) -> Option<String> {
    let after_key = text.find(KEY)? + KEY.len();
    let value = text[after_key..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let old = ["true", "false"]
        .into_iter()
        .find(|old| value.starts_with(old))?;

    let start = text.len() - value.len();

    Some(format!(
        "{}{enabled}{}",
        &text[..start],
        &text[start + old.len()..]
    ))
}
