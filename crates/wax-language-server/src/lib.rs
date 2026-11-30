//! Wax's language server (D7, D189 to D201, D206 to D208): a library a host's own editor builds in and hands its
//! doors (D199), and the program other editors, VS Code among them, run, which speaks LSP (the Language Server
//! Protocol) over its standard input and output and reads `.d.wax` files for a game's doors.
//!
//! Everything it says about a script comes from Wax's own library, checking the script as a run does, so the editor
//! and a run never disagree about one (D196).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

pub mod analysis;
pub mod colour;
pub mod complete;
pub mod json;
pub mod server;
pub mod text;

pub use analysis::{Analysis, Doorset};
pub use json::Json;
pub use server::Server;

use std::io::{BufRead, Write};

/// Reads one message from a stream framed as LSP and DAP frame them: `Content-Length` headers, a blank line, then
/// the JSON. `None` at the end of the stream.
///
/// # Errors
///
/// When the stream can't be read, or a message isn't JSON.
pub fn read_message(input: &mut impl BufRead) -> std::io::Result<Option<Json>> {
    let mut length = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header)? == 0 {
            return Ok(None);
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("Content-Length:") {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let Some(length) = length else {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "a message without a Content-Length"));
    };
    // A message of more than 64 MB isn't one an editor sends.
    if length > 64 * 1024 * 1024 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "a message too long to be one"));
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    let text = String::from_utf8(body)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "a message that isn't UTF-8"))?;
    Json::read(&text).map(Some).map_err(|why| std::io::Error::new(std::io::ErrorKind::InvalidData, why))
}

/// Writes one message, framed as [`read_message`] reads it.
///
/// # Errors
///
/// When the stream can't be written.
pub fn write_message(output: &mut impl Write, message: &Json) -> std::io::Result<()> {
    let text = message.write();
    write!(output, "Content-Length: {}\r\n\r\n{text}", text.len())?;
    output.flush()
}
