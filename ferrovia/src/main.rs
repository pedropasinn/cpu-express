use ferrovia::ipc::{self, Request};
use ferrovia::{disco, jogo::Jogo, sistema, wayland};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitCode};

const AJUDA: &str = "\
ferrovia: o CPU Express que acompanha o seu dia

  ferrovia                    abre o jogo (ou o painel, se ele já estiver aberto)
  ferrovia toggle             abre ou fecha o painel
  ferrovia strip              esconde ou mostra a faixa
  ferrovia pause              pausa ou retoma
  ferrovia carga COMANDO      roda o comando e o engata no trem até terminar
  ferrovia projeto PASTA      transforma um repositório git em ramal (--remover desfaz)
  ferrovia status             JSON para a barra
  ferrovia quit               salva e encerra";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let palavra = args.first().map_or("", String::as_str);
    let pedido = match palavra {
        "carga" => return carga(&args[1..]),
        "-h" | "--help" | "ajuda" => {
            println!("{AJUDA}");
            return ExitCode::SUCCESS;
        }
        "-V" | "--version" => {
            println!("CPU Express {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        "projeto" => {
            let add = !args.iter().any(|a| a == "--remover");
            let pasta = args[1..].iter().find(|a| *a != "--remover").map_or(".", String::as_str);
            let Some(path) = sistema::raiz(Path::new(pasta)) else {
                eprintln!("ferrovia: {pasta} não é um repositório git");
                return ExitCode::FAILURE;
            };
            Request::Project { add, path }
        }
        "" => Request::Open,
        "toggle" => Request::Toggle,
        "strip" => Request::Strip,
        "pause" => Request::Pause,
        "status" => Request::Status,
        "reload-theme" => Request::ReloadTheme,
        "quit" => Request::Quit,
        _ => {
            eprintln!("ferrovia: não conheço \"{palavra}\"\n\n{AJUDA}");
            return ExitCode::from(2);
        }
    };
    let Some(soquete) = ipc::socket_path() else {
        eprintln!("ferrovia: XDG_RUNTIME_DIR não está definido");
        return ExitCode::FAILURE;
    };
    match ipc::send(&soquete, &pedido) {
        Ok(Some(r)) => {
            if matches!(pedido, Request::Status | Request::Project { .. }) {
                println!("{r}");
            }
            ExitCode::SUCCESS
        }
        Ok(None) => match pedido {
            Request::Status => {
                println!(r#"{{"text":"󰔬","tooltip":"CPU Express: fechado","class":"off"}}"#);
                ExitCode::SUCCESS
            }
            Request::Open | Request::Toggle | Request::Strip => abrir(&soquete, pedido == Request::Toggle),
            Request::Project { .. } => {
                eprintln!("ferrovia: abra o jogo primeiro");
                ExitCode::FAILURE
            }
            _ => ExitCode::SUCCESS,
        },
        Err(e) => {
            eprintln!("ferrovia: {e}");
            ExitCode::FAILURE
        }
    }
}

fn abrir(soquete: &Path, painel: bool) -> ExitCode {
    let ouvido = match ipc::listen(soquete) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("ferrovia: {e}");
            return ExitCode::FAILURE;
        }
    };
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let jogo = Jogo::novo(Some(&disco::pasta_estado()), seed);
    let fim = wayland::run(jogo, ouvido, painel);
    let _ = std::fs::remove_file(soquete);
    match fim {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ferrovia: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Transparente: mesma entrada, mesma saída, mesmo código, com ou sem o jogo aberto.
fn carga(cmd: &[String]) -> ExitCode {
    let Some((bin, resto)) = cmd.split_first() else {
        eprintln!("uso: ferrovia carga COMANDO [ARGUMENTOS]");
        return ExitCode::from(2);
    };
    let id = u64::from(std::process::id());
    let contar = |r: Request| {
        if let Some(p) = ipc::socket_path() {
            let _ = ipc::send(&p, &r);
        }
    };
    let mut filho = match Command::new(bin).args(resto).spawn() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("ferrovia: {bin}: {e}");
            return ExitCode::from(127);
        }
    };
    contar(Request::ParcelStart { id, label: rotulo(bin, resto) });
    let code = match filho.wait() {
        Ok(s) => s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(1)),
        Err(_) => 1,
    };
    contar(Request::ParcelEnd { id, code });
    ExitCode::from(code as u8)
}

/// Nome curto; os demais argumentos podem conter segredos e ficam de fora.
fn rotulo(bin: &str, resto: &[String]) -> String {
    let base = Path::new(bin).file_name().map_or_else(|| bin.into(), |n| n.to_string_lossy().into_owned());
    match resto.first() {
        Some(a) if a.len() <= 12 && !a.starts_with('-') && a.chars().all(|c| c.is_ascii_lowercase() || c == '-') => {
            format!("{base} {a}")
        }
        _ => base,
    }
}
