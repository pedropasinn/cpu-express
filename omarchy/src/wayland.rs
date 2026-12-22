//! Janelas: a faixa e o painel como superfícies `wlr-layer-shell`, em pixels físicos exatos.
use crate::audio::Audio;
use crate::canvas::Canvas;
use crate::config::Config;
use crate::game::{Ask, Game, Key, PANEL_H, PANEL_W, STRIP_H};
use crate::hypr::Hypr;
use crate::ipc::{self, Request};
use crate::theme::Watcher;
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
    delegate_compositor, delegate_keyboard, delegate_layer, delegate_output, delegate_pointer,
    delegate_registry, delegate_seat, delegate_shm,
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
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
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

pub fn physical(logical: i32, scale: u32) -> i32 {
    (logical * scale as i32 + 60) / 120
}

/// Menor tamanho lógico que cobre `px` pixels físicos.
pub fn logical(px: i32, scale: u32) -> i32 {
    (px * 120 + scale as i32 - 1) / scale as i32
}

/// Pixels grandes o bastante para ler, pequenos o bastante para não incomodar.
pub fn strip_pixel(height: i32) -> i32 {
    ((height + 270) / 540).max(1)
}

pub fn panel_pixel(w: i32, h: i32) -> i32 {
    let fit = (w as f32 * 0.8 / PANEL_W as f32).min(h as f32 * 0.8 / PANEL_H as f32);
    (fit as i32).max(1)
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
    game: Game,
    config: Config,
    theme: Watcher,
    audio: Option<Audio>,
    hypr: Option<Hypr>,
    covered: bool,
    last: Instant,
    chores: Instant,
    drawn: Instant,
    stop: LoopSignal,
}

impl App {
    fn output_for_strip(&self) -> Option<wl_output::WlOutput> {
        let all: Vec<_> = self.outputs.outputs().collect();
        let named = self.config.monitor.as_ref().and_then(|name| {
            all.iter()
                .find(|o| self.outputs.info(o).and_then(|i| i.name).as_ref() == Some(name))
        });
        named.or(all.first()).cloned()
    }

    fn measured(&self, output: Option<&wl_output::WlOutput>) -> (i32, i32, u32) {
        output
            .and_then(|o| self.outputs.info(o))
            .map_or((1920, 1080, 120), |i| measure(&i))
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
            Kind::Strip => (Layer::Top, "cpu-express", output.clone()),
            // Sem saída definida, o painel nasce no monitor em foco.
            Kind::Panel => (Layer::Overlay, "cpu-express-panel", None),
        };
        let layer =
            self.shell
                .create_layer_surface(&self.qh, surface, level, Some(name), on.as_ref());
        let ws = layer.wl_surface().clone();
        let s = Surface {
            kind,
            viewport: self
                .viewporter
                .as_ref()
                .map(|v| v.get_viewport(&ws, &self.qh, ())),
            fractional: self
                .fractions
                .as_ref()
                .filter(|_| exact)
                .map(|f| f.get_fractional_scale(&ws, &self.qh, kind)),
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
            pool: None,
        };
        match kind {
            Kind::Strip => {
                let edge = if self.config.top {
                    Anchor::TOP
                } else {
                    Anchor::BOTTOM
                };
                s.layer.set_anchor(edge | Anchor::LEFT | Anchor::RIGHT);
                s.layer
                    .set_keyboard_interactivity(KeyboardInteractivity::None);
                self.strip = Some(s);
            }
            Kind::Panel => {
                s.layer
                    .set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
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
                s.pixel = if cfg.pixel > 0 {
                    cfg.pixel
                } else {
                    strip_pixel(h)
                };
                let tall = logical(STRIP_H * s.pixel, s.scale);
                s.layer.set_size(0, tall as u32);
                s.layer
                    .set_exclusive_zone(if cfg.reserve { tall } else { 0 });
            }
            Kind::Panel => {
                s.pixel = panel_pixel(w, h);
                let size = (
                    logical(PANEL_W * s.pixel, s.scale),
                    logical(PANEL_H * s.pixel, s.scale),
                );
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
        [&self.strip, &self.panel]
            .into_iter()
            .flatten()
            .find(|s| s.layer.wl_surface() == ws)
            .map(|s| s.kind)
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
        if on && self.panel.is_none() {
            self.open(Kind::Panel);
            if self.config.sound {
                self.audio = Some(Audio::open());
            }
        } else if !on {
            self.panel = None;
            self.audio = None;
            self.game.save();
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
            Request::Pause => self.game.paused = !self.game.paused,
            Request::Auto => self.game.toggle_auto(),
            Request::Status => {
                return self.game.status();
            }
            Request::ReloadTheme => {
                self.theme.forget();
                self.reload_theme();
            }
            Request::Quit => self.stop.stop(),
            Request::ParcelStart { id, label } => self.game.parcel_start(id, label),
            Request::ParcelEnd { id, code } => self.game.parcel_end(id, code),
        }
        "ok".into()
    }

    fn reload_theme(&mut self) {
        if let Some(t) = self.theme.poll() {
            self.game.theme = t;
            if let Some(p) = &mut self.panel {
                p.shown.clear();
            }
        }
    }

    /// Há alguém vendo? Sem quadros apresentados (tela apagada, faixa coberta), o jogo espera.
    fn seen(&self) -> bool {
        let live = |s: &Surface| {
            s.configured && !(s.waiting && s.asked.elapsed() > Duration::from_millis(1500))
        };
        self.panel.as_ref().is_some_and(live)
            || !self.covered && self.strip.as_ref().is_some_and(live)
    }

    /// Um passo do laço; devolve quando quer ser chamado de novo.
    fn beat(&mut self) -> Duration {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if now.duration_since(self.chores) > Duration::from_secs(1) {
            self.chores = now;
            self.chore();
        }
        let seen = self.seen();
        if seen {
            self.game.update(dt);
        }
        let sounds = std::mem::take(&mut self.game.sounds);
        if !self.game.meta.muted
            && let Some(a) = &mut self.audio
        {
            // Rajadas iguais no mesmo quadro soam como uma só.
            for (i, s) in sounds.iter().enumerate() {
                if !sounds[..i].contains(s) {
                    a.play(*s);
                }
            }
        }
        let frame = Duration::from_secs(1) / self.config.fps;
        if self.panel.is_some() {
            self.draw(Kind::Panel);
        }
        if now.duration_since(self.drawn) + Duration::from_millis(2) >= frame {
            self.drawn = now;
            if !self.covered {
                self.draw(Kind::Strip);
            }
        }
        if !seen {
            Duration::from_millis(250)
        } else if self.panel.is_some() {
            Duration::from_micros(16_600)
        } else if self.game.paused {
            Duration::from_millis(150)
        } else {
            frame
        }
    }

    fn chore(&mut self) {
        self.reload_theme();
        let name = self
            .strip
            .as_ref()
            .and_then(|s| self.outputs.info(s.output.as_ref()?)?.name);
        self.covered = match (&self.hypr, name) {
            (Some(h), Some(n)) => h.covered(&n),
            _ => false,
        };
        // Encomenda cujo processo sumiu sem avisar não fica engatada para sempre.
        let lost: Vec<u64> = self
            .game
            .scene
            .parcels
            .iter()
            .map(|p| p.id)
            .filter(|id| !std::path::Path::new(&format!("/proc/{id}")).exists())
            .collect();
        for id in lost {
            self.game.parcel_end(id, -1);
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
            Kind::Strip => ((pw + s.pixel - 1) / s.pixel, STRIP_H),
            Kind::Panel => (PANEL_W, PANEL_H),
        };
        if (s.canvas.w, s.canvas.h) != (w, h) {
            s.canvas = Canvas::new(w, h);
        }
        match kind {
            Kind::Strip => game.draw_strip(&mut s.canvas),
            Kind::Panel => game.draw_panel(&mut s.canvas),
        }
        if s.shown == s.canvas.px {
            return;
        }
        if let Err(e) = present(s, pw, ph, &self.shm) {
            eprintln!("cpu-express: quadro perdido: {e}");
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

fn present(s: &mut Surface, pw: i32, ph: i32, shm: &Shm) -> Result<(), Box<dyn Error>> {
    let bytes = (pw * ph * 4) as usize;
    if s.pool.is_none() {
        s.pool = Some(SlotPool::new(bytes * 2, shm)?);
    }
    let Some(pool) = &mut s.pool else {
        return Ok(());
    };
    let (buffer, out) = pool.create_buffer(pw, ph, pw * 4, wl_shm::Format::Xrgb8888)?;
    upscale(&s.canvas, s.pixel, pw, out);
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

/// Ampliação por vizinho mais próximo; sobras de borda repetem o último pixel.
pub fn upscale(c: &Canvas, k: i32, pw: i32, out: &mut [u8]) {
    let stride = pw as usize * 4;
    let k = k.max(1) as usize;
    let mut last = usize::MAX;
    for y in 0..out.len() / stride {
        let row = (y / k).min(c.h as usize - 1);
        if row == last {
            out.copy_within((y - 1) * stride..y * stride, y * stride);
            continue;
        }
        last = row;
        let src = &c.px[row * c.w as usize..][..c.w as usize];
        let line = &mut out[y * stride..][..stride];
        for (x, block) in line.chunks_mut(k * 4).enumerate() {
            let p = (src[x.min(src.len() - 1)] | 0xff00_0000).to_le_bytes();
            for px in block.as_chunks_mut::<4>().0 {
                *px = p;
            }
        }
    }
}

pub fn run(game: Game, listener: UnixListener, panel: bool) -> Result<(), Box<dyn Error>> {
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
        shell: LayerShell::bind(&globals, &qh)
            .map_err(|_| "o compositor não oferece wlr-layer-shell")?,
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
        config: Config::load(),
        theme: Watcher::new(),
        audio: None,
        hypr: Hypr::find(),
        covered: false,
        last: now,
        chores: now,
        drawn: now,
        stop: events.get_signal(),
    };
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
    handle.insert_source(
        Generic::new(listener, Interest::READ, Mode::Level),
        |_, l, app: &mut App| {
            ipc::serve(l, |r| app.answer(r));
            Ok(PostAction::Continue)
        },
    )?;
    handle.insert_source(Timer::immediate(), |_, (), app| {
        TimeoutAction::ToDuration(app.beat())
    })?;
    events.run(None, &mut app, |_| {})?;
    app.game.save();
    Ok(())
}

impl CompositorHandler for App {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        ws: &wl_surface::WlSurface,
        factor: i32,
    ) {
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
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, ws: &wl_surface::WlSurface, _: u32) {
        if let Some(kind) = self.kind_of(ws)
            && let Some(s) = self.surface(kind)
        {
            s.waiting = false;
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
        if self
            .strip
            .as_ref()
            .is_some_and(|s| s.output.as_ref() == Some(&o))
        {
            // O laço reabre em outro monitor na próxima rodada de tarefas.
            self.strip = None;
        }
        if self
            .panel
            .as_ref()
            .is_some_and(|s| s.output.as_ref() == Some(&o))
        {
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
            && app
                .surface(*kind)
                .is_some_and(|s| s.fractional.as_ref() == Some(proxy))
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
    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        cap: Capability,
    ) {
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
    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        cap: Capability,
    ) {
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

pub fn translate(sym: Keysym, utf8: Option<&str>) -> Option<Key> {
    Some(match sym {
        Keysym::Left | Keysym::KP_Left => Key::Left,
        Keysym::Right | Keysym::KP_Right => Key::Right,
        Keysym::Up | Keysym::KP_Up => Key::Up,
        Keysym::Down | Keysym::KP_Down => Key::Down,
        Keysym::Return | Keysym::KP_Enter => Key::Enter,
        Keysym::Escape => Key::Esc,
        Keysym::Tab | Keysym::ISO_Left_Tab => Key::Tab,
        _ => Key::Char(utf8?.chars().next().filter(|c| !c.is_control())?),
    })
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
    fn press_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        e: KeyEvent,
    ) {
        // Atalhos do sistema não são jogadas.
        if self.panel.is_none() || self.mods.logo || self.mods.ctrl || self.mods.alt {
            return;
        }
        if let Some(k) = translate(e.keysym, e.utf8.as_deref()) {
            let ask = self.game.key(k);
            self.obey(ask);
        }
    }
    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: KeyEvent,
    ) {
    }
    fn release_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: KeyEvent,
    ) {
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
            let PointerEventKind::Press { button, .. } = e.kind else {
                continue;
            };
            let Some(kind) = self.kind_of(&e.surface) else {
                continue;
            };
            let Some(s) = self.surface(kind) else {
                continue;
            };
            let (x, y) = s.to_game(e.position);
            let w = s.canvas.w;
            let ask = match (kind, button) {
                (Kind::Strip, LEFT) => self.game.click_strip(x, y, w),
                (Kind::Panel, LEFT) => self.game.click_panel(x, y),
                (Kind::Strip, RIGHT) => {
                    self.game.paused = !self.game.paused;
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
