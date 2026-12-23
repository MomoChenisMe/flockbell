//! The line to herdr-core: its own socket, JSON lines both ways (`hc schema`).
//!
//! The socket and not the `hc` command: every hc command starts a stopped core, and a core the user stopped must stay
//! stopped. No socket that answers means nothing runs, and the island waits.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{json, Value};

/// The protocol generation this speaks.
const GENERATION: u32 = 1;

/// Where the core listens, as hc finds it: HC_SOCKET, or the session's folder.
pub fn socket() -> PathBuf {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    if let Some(path) = var("HC_SOCKET") {
        return path.into();
    }
    let state = var("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(var("HOME").unwrap_or_default()).join(".local/state"));
    let session = var("HC_SESSION").unwrap_or_else(|| "default".into());
    state.join("herdr-core").join(&session).join(format!("{session}.sock"))
}

pub struct Line {
    write: UnixStream,
    read: BufReader<UnixStream>,
    id: u64,
    pub version: String,
}

impl Line {
    pub fn open() -> Result<Line, String> {
        let write = UnixStream::connect(socket()).map_err(|e| e.to_string())?;
        write.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
        let read = BufReader::new(write.try_clone().map_err(|e| e.to_string())?);
        let mut line = Line { write, read, id: 0, version: String::new() };
        let hello = line.call("hello", json!({"generation": GENERATION}))?;
        line.version = hello["version"].as_str().unwrap_or("").into();
        Ok(line)
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.id += 1;
        let id = self.id;
        writeln!(self.write, "{}", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})).map_err(|e| e.to_string())?;
        loop {
            let mut answer = self.next()?;
            if answer["id"].as_u64() == Some(id) {
                return match answer["error"]["message"].as_str() {
                    Some(message) => Err(message.into()),
                    None => Ok(answer["result"].take()),
                };
            }
        }
    }

    pub fn next(&mut self) -> Result<Value, String> {
        let mut text = String::new();
        match self.read.read_line(&mut text) {
            Ok(0) => Err("herdr-core closed the line".into()),
            Ok(_) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Everything that happens from now on. The line carries nothing else after this; the core sends a heartbeat every
    /// 15 s, so a silence of 40 is a dead line.
    pub fn subscribe(mut self) -> Result<(Value, Line), String> {
        let found = self.call("events.subscribe", json!({}))?;
        self.write.set_read_timeout(Some(Duration::from_secs(40))).map_err(|e| e.to_string())?;
        Ok((found, self))
    }
}

/// One request on a line of its own.
pub fn ask(method: &str, params: Value) -> Result<Value, String> {
    Line::open()?.call(method, params)
}

/// Types into an agent and presses enter. hc waits for the user's own draft first, up to a minute, so not on a thread
/// that anything waits for. An agent that asks for a permission is refused by hc.
pub fn send(terminal: &str, text: &str) -> Result<(), String> {
    let mut line = Line::open()?;
    line.write.set_read_timeout(Some(Duration::from_secs(90))).map_err(|e| e.to_string())?;
    line.call("terminal.send", json!({"terminal": terminal, "text": text})).map(|_| ())
}
