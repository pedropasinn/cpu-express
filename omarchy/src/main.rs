use cpu_express::game::Game;
use cpu_express::ipc::{self, Request};
use cpu_express::{save, wayland};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitCode};

const AJUDA: &str = "\
cpu-express — um roguelite ferroviário que mora na borda da sua tela

  cpu-express                 abre a faixa (ou o painel, se ela já estiver aberta)
  cpu-express toggle          abre ou fecha o painel
  cpu-express strip           esconde ou mostra a faixa
  cpu-express pause           pausa ou retoma
  cpu-express auto            liga ou desliga o piloto automático
  cpu-express carga COMANDO   roda o comando e o transporta como encomenda no trem
  cpu-express status          JSON para a barra do Omarchy ou a Waybar
  cpu-express reload-theme    relê o tema ativo do Omarchy
  cpu-express quit            salva e encerra

Preferências: ~/.config/cpu-express/config.toml
Progresso:    ~/.local/state/cpu-express/save.json";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = args.first().map_or("", String::as_str);
    if matches!(word, "carga" | "run") {
        return carga(&args[1..]);
    }
    if matches!(word, "-h" | "--help" | "ajuda" | "help") {
        println!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    if matches!(word, "-V" | "--version") {
        println!("cpu-express {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let req = match word {
        "" => Request::Open,
        "toggle" => Request::Toggle,
        "strip" => Request::Strip,
        "pause" => Request::Pause,
        "auto" => Request::Auto,
        "status" => Request::Status,
        "reload-theme" => Request::ReloadTheme,
        "quit" => Request::Quit,
        _ => {
            eprintln!("cpu-express: não conheço \"{word}\"\n\n{AJUDA}");
            return ExitCode::from(2);
        }
    };
    let Some(path) = ipc::socket_path() else {
        eprintln!("cpu-express: XDG_RUNTIME_DIR não está definido");
        return ExitCode::FAILURE;
    };
    match ipc::send(&path, &req) {
        Ok(Some(reply)) => {
            if req == Request::Status {
                println!("{reply}");
            }
            ExitCode::SUCCESS
        }
        Ok(None) => match req {
            // Com o jogo fechado, a barra mostra só o ícone apagado.
            Request::Status => {
                println!(r#"{{"text":"󰔬","tooltip":"CPU Express: fechado","class":"off"}}"#);
                ExitCode::SUCCESS
            }
            Request::Open | Request::Toggle | Request::Strip => {
                start(&path, req == Request::Toggle)
            }
            _ => ExitCode::SUCCESS,
        },
        Err(e) => {
            eprintln!("cpu-express: {e}");
            ExitCode::FAILURE
        }
    }
}

fn start(socket: &Path, panel: bool) -> ExitCode {
    let listener = match ipc::listen(socket) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cpu-express: {e}");
            return ExitCode::FAILURE;
        }
    };
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let game = Game::new(Some(&save::state_dir()), seed);
    let result = wayland::run(game, listener, panel);
    let _ = std::fs::remove_file(socket);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cpu-express: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Transparente: mesma entrada, mesma saída, mesmo código, com ou sem o jogo aberto.
fn carga(cmd: &[String]) -> ExitCode {
    let Some((bin, rest)) = cmd.split_first() else {
        eprintln!("uso: cpu-express carga COMANDO [ARGUMENTOS]");
        return ExitCode::from(2);
    };
    let id = u64::from(std::process::id());
    let tell = |r: Request| {
        if let Some(p) = ipc::socket_path() {
            let _ = ipc::send(&p, &r);
        }
    };
    let label = label(bin, rest);
    let mut child = match Command::new(bin).args(rest).spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("cpu-express: {bin}: {e}");
            return ExitCode::from(127);
        }
    };
    tell(Request::ParcelStart { id, label });
    let code = match child.wait() {
        Ok(s) => s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(1)),
        Err(_) => 1,
    };
    tell(Request::ParcelEnd { id, code });
    ExitCode::from(code as u8)
}

/// Nome curto; demais argumentos podem conter segredos e ficam de fora.
fn label(bin: &str, rest: &[String]) -> String {
    let base = Path::new(bin)
        .file_name()
        .map_or_else(|| bin.into(), |n| n.to_string_lossy().into_owned());
    match rest.first() {
        Some(a)
            if a.len() <= 12
                && a.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                && !a.starts_with('-') =>
        {
            format!("{base} {a}")
        }
        _ => base,
    }
}
