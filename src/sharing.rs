#![cfg(feature = "share_clipboard")]
use arboard::Clipboard;
use std::error::Error;

pub fn read_share() -> Result<String, Box<dyn Error>> {
    let mut ctx = Clipboard::new()?;
    Ok(ctx.get_text()?)
}

pub fn write_share(url: String) -> Result<(), Box<dyn Error>> {
    let mut ctx = Clipboard::new()?;
    Ok(ctx.set_text(url)?)
}
