//! Preferências em `~/.config/cpu-express/config.toml`. Toda chave é opcional.
use crate::theme::flat_toml;
use std::path::PathBuf;

pub const MODELO: &str = "\
# CPU Express. Apague uma linha para voltar ao padrão; `cpu-express quit` e abra de novo para aplicar.

# Monitor da faixa, como em `hyprctl monitors`. Vazio usa o primeiro.
monitor = \"\"

# \"base\" ou \"topo\" da tela.
posicao = \"base\"

# true reserva o espaço da faixa; false a deixa por cima das janelas.
reservar = true

# Tamanho de cada pixel do jogo, em pixels da tela. 0 escolhe pela resolução.
pixel = 0

# Quadros por segundo da faixa (o painel usa 60).
fps = 30

# Efeitos sonoros, só com o painel aberto. A tecla m silencia durante o jogo.
som = true
";

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub monitor: Option<String>,
    pub top: bool,
    pub reserve: bool,
    pub pixel: i32,
    pub fps: u32,
    pub sound: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            monitor: None,
            top: false,
            reserve: true,
            pixel: 0,
            fps: 30,
            sound: true,
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Self {
        let map = flat_toml(text);
        let base = Self::default();
        let flag = |k: &str, d: bool| map.get(k).map_or(d, |v| v == "true");
        let num = |k: &str, d: i32| map.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        Self {
            monitor: map.get("monitor").filter(|m| !m.is_empty()).cloned(),
            top: map.get("posicao").is_some_and(|p| p == "topo"),
            reserve: flag("reservar", base.reserve),
            pixel: num("pixel", 0).clamp(0, 8),
            fps: num("fps", 30).clamp(5, 60) as u32,
            sound: flag("som", base.sound),
        }
    }

    pub fn path() -> PathBuf {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
            })
            .join("cpu-express/config.toml")
    }

    /// Cria o arquivo comentado na primeira execução.
    pub fn load() -> Self {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(dir) = path.parent() {
                    let _ =
                        std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, MODELO));
                }
                Self::default()
            }
            Err(e) => {
                eprintln!("cpu-express: não li {}: {e}", path.display());
                Self::default()
            }
        }
    }
}
