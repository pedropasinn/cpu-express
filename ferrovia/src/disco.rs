//! Save atômico, preferências e o bilhete em PNG.
use crate::mundo::Mundo;
use cpu_express::canvas::Canvas;
use cpu_express::theme::flat_toml;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

const VERSAO: u32 = 2;

fn base(var: &str, padrao: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(padrao))
        .join("cpu-express-ferrovia")
}

pub fn pasta_estado() -> PathBuf {
    base("XDG_STATE_HOME", ".local/state")
}

#[derive(Serialize, Deserialize)]
struct Arquivo {
    versao: u32,
    mundo: Mundo,
}

#[derive(Serialize)]
struct ArquivoRef<'a> {
    versao: u32,
    mundo: &'a Mundo,
}

pub struct Disco {
    arquivo: PathBuf,
    /// Save de versão futura ou que não deu para guardar: nunca sobrescrever.
    travado: bool,
}

impl Disco {
    pub fn novo(dir: &Path) -> Self {
        Self { arquivo: dir.join("save.json"), travado: false }
    }

    /// Onde fica a vista guardada de um dia.
    pub fn postal(&self, data: &str) -> PathBuf {
        self.arquivo.with_file_name("postais").join(format!("{data}.png"))
    }

    pub fn ler(&mut self) -> Option<Mundo> {
        let texto = match std::fs::read_to_string(&self.arquivo) {
            Ok(t) => t,
            Err(e) => {
                self.travado = e.kind() != io::ErrorKind::NotFound;
                return None;
            }
        };
        let versao = serde_json::from_str::<serde_json::Value>(&texto).ok().and_then(|v| v.get("versao")?.as_u64());
        if versao.is_some_and(|v| v > u64::from(VERSAO)) {
            eprintln!("ferrovia: o save é de uma versão mais nova; nada será gravado nesta sessão");
            self.travado = true;
            return None;
        }
        if let Ok(mut a) = serde_json::from_str::<Arquivo>(&texto)
            && a.mundo.valido()
        {
            a.mundo.recuperar();
            return Some(a.mundo);
        }
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let lado = self.arquivo.with_extension(format!("danificado-{s}.json"));
        eprintln!("ferrovia: save ilegível, guardado em {}", lado.display());
        self.travado = std::fs::rename(&self.arquivo, &lado).is_err();
        None
    }

    pub fn gravar(&self, mundo: &Mundo) -> io::Result<()> {
        self.preparar(mundo)?.map_or(Ok(()), |g| g())
    }

    /// O retrato do mundo é tirado já; a escrita, que espera o disco, pode ir para outra linha.
    pub fn preparar(&self, mundo: &Mundo) -> io::Result<Option<impl FnOnce() -> io::Result<()> + Send + 'static>> {
        if self.travado {
            return Ok(None);
        }
        let texto = serde_json::to_string(&ArquivoRef { versao: VERSAO, mundo }).map_err(io::Error::other)?;
        let arquivo = self.arquivo.clone();
        Ok(Some(move || escrever(&arquivo, &texto)))
    }
}

fn escrever(arquivo: &Path, texto: &str) -> io::Result<()> {
    if let Some(d) = arquivo.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = arquivo.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    io::Write::write_all(&mut f, texto.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, arquivo)
}

const MODELO: &str = "\
# CPU Express. Feche o jogo e abra de novo para aplicar.

# Monitor da faixa, como em `hyprctl monitors`. Vazio usa o primeiro.
monitor = \"\"
# \"base\" ou \"topo\" da tela.
posicao = \"base\"
# Altura da faixa, em pixels do jogo: de 34 (só o trem) a 64 (bastante céu).
altura = 38
# Tamanho de cada pixel do jogo, em pixels da tela. 0 escolhe pela resolução.
pixel = 0
# Quadros por segundo da faixa. Na bateria, metade.
fps = 60
# Sons. Com o painel fechado, só se você ligar o som da faixa no painel (tecla n).
som = true
";

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub monitor: Option<String>,
    pub topo: bool,
    pub altura: i32,
    pub pixel: i32,
    pub fps: u32,
    pub som: bool,
}

impl Config {
    pub fn parse(texto: &str) -> Self {
        let m = flat_toml(texto);
        let num = |k: &str, d: i32| m.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        Self {
            monitor: m.get("monitor").filter(|v| !v.is_empty()).cloned(),
            topo: m.get("posicao").is_some_and(|v| v == "topo"),
            altura: num("altura", 38).clamp(34, 64),
            pixel: num("pixel", 0).clamp(0, 8),
            fps: num("fps", 60).clamp(10, 60) as u32,
            som: m.get("som").is_none_or(|v| v == "true"),
        }
    }

    pub fn ler() -> Self {
        let arq = base("XDG_CONFIG_HOME", ".config").join("config.toml");
        match std::fs::read_to_string(&arq) {
            Ok(t) => Self::parse(&t),
            Err(e) => {
                if e.kind() == io::ErrorKind::NotFound
                    && let Some(d) = arq.parent()
                {
                    let _ = std::fs::create_dir_all(d).and_then(|()| std::fs::write(&arq, MODELO));
                }
                Self::parse(MODELO)
            }
        }
    }
}

/// Grava a imagem ampliada `k` vezes.
pub fn png(arq: &Path, c: &Canvas, k: usize) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(d) = arq.parent() {
        std::fs::create_dir_all(d)?;
    }
    let (w, h) = (c.w as usize, c.h as usize);
    let mut dados = Vec::with_capacity(w * h * k * k * 3);
    for y in 0..h * k {
        for x in 0..w * k {
            let p = c.px[y / k * w + x / k];
            dados.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
    let f = io::BufWriter::new(std::fs::File::create(arq)?);
    let mut e = png::Encoder::new(f, (w * k) as u32, (h * k) as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&dados)?;
    Ok(())
}

/// Lê de volta uma imagem gravada por `png` em tamanho natural.
pub fn ler_png(arq: &Path) -> Option<Canvas> {
    let d = png::Decoder::new(io::BufReader::new(std::fs::File::open(arq).ok()?));
    let mut r = d.read_info().ok()?;
    let (w, h) = (r.info().width as i32, r.info().height as i32);
    if !(1..=2000).contains(&w) || !(1..=2000).contains(&h) || r.info().color_type != png::ColorType::Rgb {
        return None;
    }
    let mut b = vec![0; (w * h * 3) as usize];
    r.next_frame(&mut b).ok()?;
    let mut c = Canvas::new(w, h);
    for (p, q) in c.px.iter_mut().zip(b.as_chunks::<3>().0) {
        *p = u32::from(q[0]) << 16 | u32::from(q[1]) << 8 | u32::from(q[2]);
    }
    Some(c)
}

/// Pasta de imagens do usuário, como configurada no sistema.
pub fn pasta_imagens() -> PathBuf {
    std::process::Command::new("xdg-user-dir")
        .arg("PICTURES")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| PathBuf::from(s.trim()))
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()))
        .join("CPU Express")
}
