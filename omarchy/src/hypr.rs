//! Consulta ao Hyprland: há algo em tela cheia por cima da faixa?
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

pub struct Hypr {
    socket: PathBuf,
}

impl Hypr {
    pub fn find() -> Option<Self> {
        let sig = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
        let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
        let socket = PathBuf::from(dir)
            .join("hypr")
            .join(sig)
            .join(".socket.sock");
        socket.exists().then_some(Self { socket })
    }

    fn ask(&self, cmd: &str) -> Option<serde_json::Value> {
        let mut s = UnixStream::connect(&self.socket).ok()?;
        s.set_read_timeout(Some(Duration::from_millis(80))).ok()?;
        s.write_all(cmd.as_bytes()).ok()?;
        let mut out = Vec::new();
        s.read_to_end(&mut out).ok()?;
        serde_json::from_slice(&out).ok()
    }

    /// Janela maximizada mantém a faixa visível; só tela cheia de verdade conta.
    pub fn covered(&self, monitor: &str) -> bool {
        let Some(win) = self.ask("j/activewindow") else {
            return false;
        };
        is_fullscreen(&win)
            && self
                .ask("j/activeworkspace")
                .and_then(|w| w.get("monitor")?.as_str().map(|m| m == monitor))
                .unwrap_or(true)
    }
}

pub fn is_fullscreen(window: &serde_json::Value) -> bool {
    match window.get("fullscreen") {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(v) => v.as_i64().unwrap_or(0) >= 2,
        None => false,
    }
}
