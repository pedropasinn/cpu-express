//! Controle por linha de comando: uma linha de pedido, uma linha de resposta.
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Mostra ou esconde o painel.
    Toggle,
    Open,
    Close,
    /// Mostra ou esconde a faixa.
    Strip,
    Pause,
    Status,
    /// Repositório que vira ramal, ou deixa de ser.
    Project {
        add: bool,
        path: String,
    },
    ReloadTheme,
    Quit,
    ParcelStart {
        id: u64,
        label: String,
    },
    ParcelEnd {
        id: u64,
        code: i32,
    },
}

impl Request {
    pub fn encode(&self) -> String {
        match self {
            Self::Toggle => "toggle".into(),
            Self::Open => "open".into(),
            Self::Close => "close".into(),
            Self::Strip => "strip".into(),
            Self::Pause => "pause".into(),
            Self::Project { add, path } => format!("project {} {path}", if *add { "+" } else { "-" }),
            Self::Status => "status".into(),
            Self::ReloadTheme => "reload-theme".into(),
            Self::Quit => "quit".into(),
            Self::ParcelStart { id, label } => format!("parcel-start {id} {label}"),
            Self::ParcelEnd { id, code } => format!("parcel-end {id} {code}"),
        }
    }

    pub fn decode(line: &str) -> Option<Self> {
        let line = line.trim();
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        Some(match word {
            "toggle" => Self::Toggle,
            "open" => Self::Open,
            "close" => Self::Close,
            "strip" => Self::Strip,
            "pause" => Self::Pause,
            "project" => {
                let (sign, path) = rest.split_once(' ')?;
                Self::Project { add: sign == "+", path: path.into() }
            }
            "status" => Self::Status,
            "reload-theme" => Self::ReloadTheme,
            "quit" => Self::Quit,
            "parcel-start" => {
                let (id, label) = rest.split_once(' ')?;
                let label: String = label.chars().filter(|c| !c.is_control()).take(24).collect();
                Self::ParcelStart { id: id.parse().ok()?, label }
            }
            "parcel-end" => {
                let (id, code) = rest.split_once(' ')?;
                Self::ParcelEnd { id: id.parse().ok()?, code: code.parse().ok()? }
            }
            _ => return None,
        })
    }
}

/// Só o diretório de execução do usuário serve: `/tmp` seria de todos.
pub fn socket_path() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    dir.is_absolute().then(|| dir.join("cpu-express-ferrovia.sock"))
}

/// `Ok(None)` quando o jogo não está aberto.
pub fn send(path: &Path, req: &Request) -> std::io::Result<Option<String>> {
    let mut s = match UnixStream::connect(path) {
        Ok(s) => s,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
            return Ok(None);
        }
        Err(e) => return Err(e),
    };
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.write_all(format!("{}\n", req.encode()).as_bytes())?;
    let mut out = String::new();
    s.read_to_string(&mut out)?;
    Ok(Some(out.trim_end().to_string()))
}

/// Abre o socket; um arquivo órfão de uma sessão que caiu é substituído.
pub fn listen(path: &Path) -> std::io::Result<UnixListener> {
    let l = match UnixListener::bind(path) {
        Ok(l) => l,
        Err(e) if e.kind() == ErrorKind::AddrInUse => {
            if UnixStream::connect(path).is_ok() {
                return Err(std::io::Error::new(ErrorKind::AlreadyExists, "o jogo já está aberto"));
            }
            std::fs::remove_file(path)?;
            UnixListener::bind(path)?
        }
        Err(e) => return Err(e),
    };
    l.set_nonblocking(true)?;
    Ok(l)
}

/// Atende todos os pedidos pendentes; um cliente mudo não segura o jogo.
pub fn serve(l: &UnixListener, mut f: impl FnMut(Request) -> String) {
    while let Ok((mut s, _)) = l.accept() {
        let ready = s.set_nonblocking(false).is_ok()
            && s.set_read_timeout(Some(Duration::from_millis(150))).is_ok()
            && s.set_write_timeout(Some(Duration::from_millis(150))).is_ok();
        if !ready {
            continue;
        }
        let mut line = String::new();
        if BufReader::new((&s).take(4400)).read_line(&mut line).is_err() {
            continue;
        }
        let reply = Request::decode(&line).map_or_else(|| "erro: pedido desconhecido".into(), &mut f);
        let _ = writeln!(s, "{reply}");
    }
}
