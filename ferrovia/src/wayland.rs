//! Janelas: a faixa e o painel como superfícies `wlr-layer-shell`, em pixels físicos exatos.
use crate::ambiente::{Ambiente, Som};
use crate::camadas::Fino;
use crate::disco::Config;
use crate::ipc::{self, Request};
use crate::jogo::{Jogo, PAINEL_H as PANEL_H, PAINEL_W as PANEL_W};
use crate::sistema;
use crate::ui;
use cpu_express::canvas::Canvas;
use cpu_express::game::Ask;
use cpu_express::theme::Watcher;
use cpu_express::wayland::{logical, panel_pixel, physical, strip_pixel, translate, upscale};
use smithay_client_toolkit::reexports::calloop::{
    EventLoop, Interest, LoopSignal, Mode, PostAction,
    generic::Generic,
    timer::{TimeoutAction, Timer},
};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::registry_queue_init,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface},
};
use smithay_client_toolkit::reexports::protocols::wp::{
    fractional_scale::v1::client::{
        wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
        wp_fractional_scale_v1::{self, WpFractionalScaleV1},
    },
    viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_keyboard, delegate_layer, delegate_output, delegate_pointer, delegate_registry,
    delegate_seat, delegate_shm,
    output::{OutputHandler, OutputInfo, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{PointerEvent, PointerEventKind, PointerHandler},
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
        },
    },
    shm::{Shm, ShmHandler, slot::SlotPool},
};
use std::error::Error;
use std::os::unix::net::UnixListener;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Strip,
    Panel,
}

/// Uma superfície e como ela mapeia pixels do jogo em pixels físicos.
struct Surface {
    kind: Kind,
    layer: LayerSurface,
    viewport: Option<WpViewport>,
    fractional: Option<WpFractionalScaleV1>,
    output: Option<wl_output::WlOutput>,
    /// Escala do compositor em 120 avos, como no protocolo.
    scale: u32,
    /// Pixels físicos por pixel do jogo.
    pixel: i32,
    logical: (i32, i32),
    configured: bool,
    /// Quadro enviado e ainda não apresentado.
    waiting: bool,
    asked: Instant,
    canvas: Canvas,
    shown: Vec<u32>,
    /// Cena em pixels da tela: a faixa inteira, ou a janela do trem no painel.
    fino: Option<Fino>,
    /// Tempo desde o último quadro desenhado, para respeitar `fps`.
    devido: f32,
    pool: Option<SlotPool>,
}

impl Drop for Surface {
    fn drop(&mut self) {
        if let Some(v) = self.viewport.take() {
            v.destroy();
        }
        if let Some(f) = self.fractional.take() {
            f.destroy();
        }
    }
}

impl Surface {
    fn physical(&self) -> (i32, i32) {
        let f = |v: i32| physical(v, self.scale);
        (f(self.logical.0), f(self.logical.1))
    }

    fn to_game(&self, pos: (f64, f64)) -> (i32, i32) {
        let k = f64::from(self.scale) / 120.0 / f64::from(self.pixel);
        ((pos.0 * k) as i32, (pos.1 * k) as i32)
    }
}

/// Tamanho físico e escala fracionária deduzidos do que o compositor informa.
fn measure(info: &OutputInfo) -> (i32, i32, u32) {
    let mode = info.modes.iter().find(|m| m.current).map(|m| m.dimensions);
    let logical = info.logical_size.filter(|l| l.0 > 0 && l.1 > 0);
    match (mode, logical) {
        (Some(m), Some(l)) => {
            // O modo não considera rotação; o tamanho lógico, sim.
            let turned = (m.0 > m.1) != (l.0 > l.1);
            let (w, h) = if turned { (m.1, m.0) } else { m };
            let scale = (f64::from(w) * 120.0 / f64::from(l.0)).round() as u32;
            (w, h, scale.clamp(60, 1200))
        }
        (Some(m), None) => (m.0, m.1, info.scale_factor.max(1) as u32 * 120),
        _ => (1920, 1080, 120),
    }
}

pub struct App {
    registry: RegistryState,
    seats: SeatState,
    outputs: OutputState,
    shm: Shm,
    compositor: CompositorState,
    shell: LayerShell,
    viewporter: Option<WpViewporter>,
    fractions: Option<WpFractionalScaleManagerV1>,
    qh: QueueHandle<App>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<wl_pointer::WlPointer>,
    mods: Modifiers,
    strip: Option<Surface>,
    panel: Option<Surface>,
    strip_wanted: bool,
    game: Jogo,
    /// Rolagem acumulada até completar um passo.
    rolagem: f64,
    config: Config,
    theme: Watcher,
    som: Option<Som>,
    ouvido: Option<Ambiente>,
    vigia: sistema::Vigia,
    covered: bool,
    bateria: bool,
    last: Instant,
    chores: Instant,
    /// Superfície que marca o compasso e a hora do último quadro dela, em ms do compositor.
    marca: Option<(Kind, u32)>,
    stop: LoopSignal,
}

impl App {
    fn output_for_strip(&self) -> Option<wl_output::WlOutput> {
        let all: Vec<_> = self.outputs.outputs().collect();
        let named = self
            .config
            .monitor
            .as_ref()
            .and_then(|name| all.iter().find(|o| self.outputs.info(o).and_then(|i| i.name).as_ref() == Some(name)));
        named.or(all.first()).cloned()
    }

    fn measured(&self, output: Option<&wl_output::WlOutput>) -> (i32, i32, u32) {
        output.and_then(|o| self.outputs.info(o)).map_or((1920, 1080, 120), |i| measure(&i))
    }

    fn open(&mut self, kind: Kind) {
        let output = self.output_for_strip();
        if output.is_none() {
            return;
        }
        let (w, h, mut scale) = self.measured(output.as_ref());
        let exact = self.viewporter.is_some();
        if !exact {
            // Sem viewporter só existem escalas inteiras.
            scale = scale.div_ceil(120) * 120;
        }
        let surface = self.compositor.create_surface(&self.qh);
        let (level, name, on) = match kind {
            Kind::Strip => (Layer::Top, "cpu-express-ferrovia", output.clone()),
            // Sem saída definida, o painel nasce no monitor em foco.
            Kind::Panel => (Layer::Overlay, "cpu-express-ferrovia-painel", None),
        };
        let layer = self.shell.create_layer_surface(&self.qh, surface, level, Some(name), on.as_ref());
        let ws = layer.wl_surface().clone();
        let s = Surface {
            kind,
            viewport: self.viewporter.as_ref().map(|v| v.get_viewport(&ws, &self.qh, ())),
            fractional: self.fractions.as_ref().filter(|_| exact).map(|f| f.get_fractional_scale(&ws, &self.qh, kind)),
            layer,
            output,
            scale,
            pixel: 1,
            logical: (0, 0),
            configured: false,
            waiting: false,
            asked: Instant::now(),
            canvas: Canvas::new(1, 1),
            shown: Vec::new(),
            fino: None,
            devido: 1.0,
            pool: None,
        };
        match kind {
            Kind::Strip => {
                let edge = if self.config.topo { Anchor::TOP } else { Anchor::BOTTOM };
                s.layer.set_anchor(edge | Anchor::LEFT | Anchor::RIGHT);
                s.layer.set_keyboard_interactivity(KeyboardInteractivity::None);
                self.strip = Some(s);
            }
            Kind::Panel => {
                s.layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
                self.panel = Some(s);
            }
        }
        self.resize(kind, w, h);
    }

    /// Pede ao compositor o tamanho certo para a escala e a resolução atuais.
    fn resize(&mut self, kind: Kind, w: i32, h: i32) {
        let cfg = self.config.clone();
        let Some(s) = self.surface(kind) else { return };
        match kind {
            Kind::Strip => {
                s.pixel = if cfg.pixel > 0 { cfg.pixel } else { strip_pixel(h) };
                let tall = logical(cfg.altura * s.pixel, s.scale);
                s.layer.set_size(0, tall as u32);
                s.layer.set_exclusive_zone(tall);
            }
            Kind::Panel => {
                s.pixel = panel_pixel(w, h);
                let size = (logical(PANEL_W * s.pixel, s.scale), logical(PANEL_H * s.pixel, s.scale));
                s.layer.set_exclusive_zone(-1);
                s.layer.set_size(size.0 as u32, size.1 as u32);
            }
        }
        s.shown.clear();
        s.layer.commit();
    }

    fn surface(&mut self, kind: Kind) -> Option<&mut Surface> {
        match kind {
            Kind::Strip => self.strip.as_mut(),
            Kind::Panel => self.panel.as_mut(),
        }
    }

    fn kind_of(&self, ws: &wl_surface::WlSurface) -> Option<Kind> {
        [&self.strip, &self.panel].into_iter().flatten().find(|s| s.layer.wl_surface() == ws).map(|s| s.kind)
    }

    fn rescale(&mut self, kind: Kind, scale: u32) {
        let Some(s) = self.surface(kind) else { return };
        if s.scale == scale || scale == 0 {
            return;
        }
        s.scale = scale;
        let output = s.output.clone();
        let (w, h, _) = self.measured(output.as_ref());
        self.resize(kind, w, h);
    }

    fn show_panel(&mut self, on: bool) {
        self.game.abrir(on);
        if on && self.panel.is_none() {
            self.open(Kind::Panel);
        } else if !on {
            self.panel = None;
            self.game.salvar();
        }
    }

    fn obey(&mut self, ask: Ask) {
        match ask {
            Ask::Nothing => {}
            Ask::OpenPanel => self.show_panel(true),
            Ask::ClosePanel => self.show_panel(false),
        }
    }

    fn answer(&mut self, req: Request) -> String {
        match req {
            Request::Toggle => {
                let open = self.panel.is_some();
                self.show_panel(!open);
            }
            Request::Open => self.show_panel(true),
            Request::Close => self.show_panel(false),
            Request::Strip => {
                self.strip_wanted = !self.strip_wanted;
                if self.strip_wanted {
                    self.open(Kind::Strip);
                } else {
                    self.strip = None;
                }
            }
            Request::Pause => self.game.pausado = !self.game.pausado,
            Request::Project { add, path } => return self.game.projeto(add, path),
            Request::Status => {
                return self.game.status();
            }
            Request::ReloadTheme => {
                self.theme.forget();
                self.reload_theme();
            }
            Request::Quit => self.stop.stop(),
            Request::ParcelStart { id, label } => self.game.comando_inicio(id, label),
            Request::ParcelEnd { id, code } => self.game.comando_fim(id, Some(code)),
        }
        "ok".into()
    }

    fn reload_theme(&mut self) {
        if let Some(t) = self.theme.poll() {
            self.game.tema = t;
            if let Some(p) = &mut self.panel {
                p.shown.clear();
            }
        }
    }

    /// Há alguém vendo? Sem quadros apresentados (tela apagada, faixa coberta), o jogo espera.
    fn seen(&self) -> bool {
        let live = |s: &Surface| s.configured && !(s.waiting && s.asked.elapsed() > Duration::from_millis(1500));
        self.panel.as_ref().is_some_and(live) || !self.covered && self.strip.as_ref().is_some_and(live)
    }

    /// Superfície cujo monitor dita o ritmo do jogo.
    fn guia(&self) -> Option<Kind> {
        if !self.covered && self.strip.as_ref().is_some_and(|s| s.configured) {
            Some(Kind::Strip)
        } else {
            self.panel.as_ref().filter(|s| s.configured).map(|s| s.kind)
        }
    }

    fn avancar(&mut self, dt: f32) {
        self.last = Instant::now();
        self.game.avancar(dt);
        for s in [&mut self.strip, &mut self.panel].into_iter().flatten() {
            s.devido += dt;
        }
        let sounds = std::mem::take(&mut self.game.sons);
        let Some(a) = self.game.ouvir().filter(|_| self.config.som) else {
            // Largar o som fecha a saída, depois de um sumiço suave.
            self.som = None;
            return;
        };
        let som = self.som.get_or_insert_with(|| Som::abrir(a));
        if self.ouvido != Some(a) {
            self.ouvido = Some(a);
            som.clima(a);
        }
        if self.game.painel {
            // Rajadas iguais no mesmo quadro soam como uma só.
            for (i, s) in sounds.iter().enumerate() {
                if !sounds[..i].contains(s) {
                    som.efeito(*s);
                }
            }
        }
    }

    /// O monitor acabou de mostrar um quadro: anda exatamente o tempo dele e desenha o próximo.
    fn compasso(&mut self, kind: Kind, ms: u32) {
        if self.guia() == Some(kind) {
            let dt = match self.marca {
                Some((k, antes)) if k == kind && ms.wrapping_sub(antes) < 200 => ms.wrapping_sub(antes) as f32 / 1000.0,
                _ => self.last.elapsed().as_secs_f32(),
            };
            self.marca = Some((kind, ms));
            self.avancar(dt);
        }
        if kind == Kind::Strip && self.covered {
            return;
        }
        let fps = if self.bateria && kind == Kind::Strip { self.config.fps / 2 } else { self.config.fps };
        let qh = self.qh.clone();
        // Trem parado na estação: a paisagem não corre, metade dos quadros basta.
        let fps = if kind == Kind::Strip && self.game.cena.quieta(&self.game.mundo) { fps.min(30) } else { fps };
        let Some(s) = self.surface(kind) else { return };
        if s.devido + 0.002 < 1.0 / fps as f32 {
            // Cedo demais para este `fps`: só pede para ser chamado no próximo.
            let ws = s.layer.wl_surface();
            ws.frame(&qh, ws.clone());
            s.layer.commit();
            s.waiting = true;
            s.asked = Instant::now();
            return;
        }
        self.draw(kind);
    }

    /// Tarefas e partida: enquanto o monitor dita o ritmo, aqui quase nada acontece.
    fn beat(&mut self) -> Duration {
        let now = Instant::now();
        if now.duration_since(self.chores) > Duration::from_secs(1) {
            self.chores = now;
            self.chore();
        }
        if !self.seen() {
            // Ninguém vendo, ninguém ouvindo.
            self.som = None;
            self.last = now;
            self.marca = None;
        }
        let livre = |s: &Option<Surface>| s.as_ref().is_some_and(|s| s.configured && !s.waiting);
        let guia_livre = match self.guia() {
            Some(Kind::Strip) => livre(&self.strip),
            Some(Kind::Panel) => livre(&self.panel),
            None => false,
        };
        if guia_livre {
            // Nada mudou no último quadro, então ninguém nos chamou.
            self.marca = None;
            self.avancar(now.duration_since(self.last).as_secs_f32());
        }
        if !self.covered && livre(&self.strip) {
            self.draw(Kind::Strip);
        }
        if livre(&self.panel) {
            self.draw(Kind::Panel);
        }
        Duration::from_millis(if self.game.pausado && self.panel.is_none() {
            150
        } else if self.seen() {
            33
        } else {
            250
        })
    }

    fn chore(&mut self) {
        self.reload_theme();
        self.bateria = self.vigia.bateria();
        self.covered = self.vigia.coberta();
        let name = self.strip.as_ref().and_then(|s| self.outputs.info(s.output.as_ref()?)?.name);
        self.vigia.monitor(name);
        // Encomenda cujo processo sumiu sem avisar não fica engatada para sempre.
        let lost: Vec<u64> = self
            .game
            .cena
            .comandos
            .iter()
            .map(|p| p.id)
            .filter(|id| !std::path::Path::new(&format!("/proc/{id}")).exists())
            .collect();
        for id in lost {
            self.game.comando_fim(id, None);
        }
        if self.strip_wanted && self.strip.is_none() {
            self.open(Kind::Strip);
        }
    }

    fn draw(&mut self, kind: Kind) {
        let (surface, game) = match kind {
            Kind::Strip => (&mut self.strip, &mut self.game),
            Kind::Panel => (&mut self.panel, &mut self.game),
        };
        let Some(s) = surface.as_mut().filter(|s| s.configured && !s.waiting) else {
            return;
        };
        let (pw, ph) = s.physical();
        let (w, h) = match kind {
            Kind::Strip => ((pw + s.pixel - 1) / s.pixel, self.config.altura),
            Kind::Panel => (PANEL_W, PANEL_H),
        };
        if (s.canvas.w, s.canvas.h) != (w, h) {
            s.canvas = Canvas::new(w, h);
        }
        s.devido = 0.0;
        let fino = match kind {
            Kind::Strip => {
                game.mundo.largura = w as f32;
                Some(game.faixa_fina(w, h, s.pixel))
            }
            Kind::Panel => {
                game.desenhar_painel(&mut s.canvas);
                game.janela_fina(s.pixel)
            }
        };
        let igual = match (&s.fino, &fino) {
            (Some(a), Some(b)) => a.px == b.px,
            (None, None) => true,
            _ => false,
        };
        if igual && s.shown == s.canvas.px {
            return;
        }
        s.fino = fino;
        if let Err(e) = present(s, pw, ph, &self.shm) {
            eprintln!("ferrovia: quadro perdido: {e}");
            return;
        }
        s.shown.clone_from(&s.canvas.px);
        let ws = s.layer.wl_surface();
        ws.frame(&self.qh, ws.clone());
        s.layer.commit();
        s.waiting = true;
        s.asked = Instant::now();
    }
}

/// Copia a cena para o quadro, repetindo só as linhas: as colunas já são da tela.
fn imprime(f: &Fino, pw: i32, y0: i32, borda: i32, out: &mut [u8]) {
    let stride = pw as usize * 4;
    let (a, b) = (borda, f.w.min(pw) - borda);
    for y in 0..f.h {
        let src = &f.px[(y * f.w + a) as usize..(y * f.w + b) as usize];
        for k in 0..f.esc {
            let ini = ((y0 + y) * f.esc + k) as usize * stride;
            let Some(linha) = out.get_mut(ini + a as usize * 4..ini + b as usize * 4) else { return };
            for (d, c) in linha.as_chunks_mut::<4>().0.iter_mut().zip(src) {
                *d = (c | 0xff00_0000).to_le_bytes();
            }
        }
    }
}

fn present(s: &mut Surface, pw: i32, ph: i32, shm: &Shm) -> Result<(), Box<dyn Error>> {
    let bytes = (pw * ph * 4) as usize;
    if s.pool.is_none() {
        s.pool = Some(SlotPool::new(bytes * 2, shm)?);
    }
    let Some(pool) = &mut s.pool else {
        return Ok(());
    };
    let (buffer, out) = pool.create_buffer(pw, ph, pw * 4, wl_shm::Format::Xrgb8888)?;
    if s.kind == Kind::Panel {
        upscale(&s.canvas, s.pixel, pw, out);
        if let Some(f) = &s.fino {
            // A moldura do painel fica por cima nas laterais.
            imprime(f, pw, ui::CENA_Y, s.pixel, out);
        }
    } else if let Some(f) = &s.fino {
        imprime(f, pw, 0, 0, out);
    }
    let ws = s.layer.wl_surface();
    buffer.attach_to(ws)?;
    ws.damage_buffer(0, 0, pw, ph);
    if let Some(v) = &s.viewport {
        v.set_destination(s.logical.0, s.logical.1);
    } else {
        ws.set_buffer_scale((s.scale / 120).max(1) as i32);
    }
    Ok(())
}

pub fn run(game: Jogo, listener: UnixListener, panel: bool) -> Result<(), Box<dyn Error>> {
    let conn = Connection::connect_to_env()
        .map_err(|e| format!("sem sessão Wayland ({e}); abra o jogo de dentro do Hyprland"))?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh = queue.handle();
    let mut events: EventLoop<App> = EventLoop::try_new()?;
    let handle = events.handle();
    let now = Instant::now();
    let mut app = App {
        registry: RegistryState::new(&globals),
        seats: SeatState::new(&globals, &qh),
        outputs: OutputState::new(&globals, &qh),
        shm: Shm::bind(&globals, &qh)?,
        compositor: CompositorState::bind(&globals, &qh)?,
        shell: LayerShell::bind(&globals, &qh).map_err(|_| "o compositor não oferece wlr-layer-shell")?,
        viewporter: globals.bind(&qh, 1..=1, ()).ok(),
        fractions: globals.bind(&qh, 1..=1, ()).ok(),
        qh: qh.clone(),
        keyboard: None,
        pointer: None,
        mods: Modifiers::default(),
        strip: None,
        panel: None,
        strip_wanted: true,
        game,
        rolagem: 0.0,
        config: Config::ler(),
        theme: Watcher::new(),
        som: None,
        ouvido: None,
        vigia: sistema::Vigia::novo(),
        covered: false,
        bateria: false,
        last: now,
        chores: now,
        marca: None,
        stop: events.get_signal(),
    };
    app.game.cena_a_parte = true;
    app.reload_theme();
    let mut queue = queue;
    // Duas voltas: descobrir as saídas e receber as medidas delas.
    queue.roundtrip(&mut app)?;
    queue.roundtrip(&mut app)?;
    if app.strip.is_none() {
        app.open(Kind::Strip);
    }
    if panel {
        app.show_panel(true);
    }
    WaylandSource::new(conn, queue).insert(handle.clone())?;
    handle.insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, l, app: &mut App| {
        ipc::serve(l, |r| app.answer(r));
        Ok(PostAction::Continue)
    })?;
    handle.insert_source(Timer::immediate(), |_, (), app| TimeoutAction::ToDuration(app.beat()))?;
    events.run(None, &mut app, |_| {})?;
    app.game.salvar();
    Ok(())
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, ws: &wl_surface::WlSurface, factor: i32) {
        if let Some(kind) = self.kind_of(ws)
            && self.surface(kind).is_some_and(|s| s.fractional.is_none())
        {
            self.rescale(kind, factor.max(1) as u32 * 120);
        }
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, ws: &wl_surface::WlSurface, ms: u32) {
        if let Some(kind) = self.kind_of(ws)
            && let Some(s) = self.surface(kind)
        {
            s.waiting = false;
            self.compasso(kind, ms);
        }
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        ws: &wl_surface::WlSurface,
        output: &wl_output::WlOutput,
    ) {
        let Some(kind) = self.kind_of(ws) else { return };
        let (w, h, _) = self.measured(Some(output));
        let Some(s) = self.surface(kind) else { return };
        s.output = Some(output.clone());
        if kind == Kind::Panel && panel_pixel(w, h) != s.pixel {
            self.resize(kind, w, h);
        }
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        let name = self.outputs.info(&o).and_then(|i| i.name);
        let wanted = self.config.monitor.is_some() && self.config.monitor == name;
        // O monitor preferido voltou: a faixa volta para ele.
        if self.strip_wanted && wanted && self.strip.as_ref().is_some_and(|s| s.output != Some(o)) {
            self.strip = None;
            self.open(Kind::Strip);
        }
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        let (w, h, scale) = self.measured(Some(&o));
        for kind in [Kind::Strip, Kind::Panel] {
            if let Some(s) = self.surface(kind)
                && s.output.as_ref() == Some(&o)
            {
                if s.viewport.is_some() {
                    s.scale = scale;
                }
                self.resize(kind, w, h);
            }
        }
    }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        if self.strip.as_ref().is_some_and(|s| s.output.as_ref() == Some(&o)) {
            // O laço reabre em outro monitor na próxima rodada de tarefas.
            self.strip = None;
        }
        if self.panel.as_ref().is_some_and(|s| s.output.as_ref() == Some(&o)) {
            self.show_panel(false);
        }
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        match self.kind_of(layer.wl_surface()) {
            Some(Kind::Strip) => self.strip = None,
            Some(Kind::Panel) => self.show_panel(false),
            None => {}
        }
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        c: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(kind) = self.kind_of(layer.wl_surface()) else {
            return;
        };
        let Some(s) = self.surface(kind) else { return };
        s.logical = (c.new_size.0.max(1) as i32, c.new_size.1.max(1) as i32);
        s.configured = true;
        s.waiting = false;
        s.shown.clear();
        self.draw(kind);
    }
}

impl Dispatch<WpFractionalScaleV1, Kind> for App {
    fn event(
        app: &mut Self,
        proxy: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        kind: &Kind,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event
            && app.surface(*kind).is_some_and(|s| s.fractional.as_ref() == Some(proxy))
        {
            app.rescale(*kind, scale);
        }
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, cap: Capability) {
        match cap {
            Capability::Keyboard if self.keyboard.is_none() => {
                self.keyboard = self.seats.get_keyboard(qh, &seat, None).ok();
            }
            Capability::Pointer if self.pointer.is_none() => {
                self.pointer = self.seats.get_pointer(qh, &seat).ok();
            }
            _ => {}
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, cap: Capability) {
        match cap {
            Capability::Keyboard => {
                if let Some(k) = self.keyboard.take() {
                    k.release();
                }
            }
            Capability::Pointer => {
                if let Some(p) = self.pointer.take() {
                    p.release();
                }
            }
            _ => {}
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl KeyboardHandler for App {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
    }
    fn leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
    ) {
    }
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        // Atalhos do sistema não são jogadas.
        if self.panel.is_none() || self.mods.logo || self.mods.ctrl || self.mods.alt {
            return;
        }
        if let Some(k) = translate(e.keysym, e.utf8.as_deref()) {
            let ask = self.game.tecla(k);
            self.obey(ask);
        }
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {}
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {
    }
    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        m: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
        self.mods = m;
    }
}

const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;

impl PointerHandler for App {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for e in events {
            let Some(kind) = self.kind_of(&e.surface) else {
                continue;
            };
            let button = match e.kind {
                PointerEventKind::Press { button, .. } => button,
                PointerEventKind::Axis { vertical, .. } if kind == Kind::Panel && vertical.absolute != 0.0 => {
                    self.rolagem += vertical.absolute;
                    while self.rolagem.abs() >= 15.0 {
                        self.game.roda(self.rolagem > 0.0);
                        self.rolagem -= 15.0 * self.rolagem.signum();
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(s) = self.surface(kind) else {
                continue;
            };
            let (x, y) = s.to_game(e.position);
            let ask = match (kind, button) {
                (Kind::Strip, LEFT) => Ask::OpenPanel,
                (Kind::Panel, LEFT) => self.game.clique(x, y),
                (Kind::Strip, RIGHT) => {
                    self.game.pausado = !self.game.pausado;
                    Ask::Nothing
                }
                _ => Ask::Nothing,
            };
            self.obey(ask);
        }
    }
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

delegate_compositor!(App);
delegate_output!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_keyboard!(App);
delegate_pointer!(App);
delegate_layer!(App);
delegate_registry!(App);
delegate_noop!(App: WpViewporter);
delegate_noop!(App: WpViewport);
delegate_noop!(App: WpFractionalScaleManagerV1);
