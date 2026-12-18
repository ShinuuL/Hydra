// Janela egui: tema OLED, lista de dispositivos à esquerda, abas por dispositivo.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Vec2};

use crate::audio;
use crate::config::Config;
use crate::device_art;
use crate::icons;
use crate::macros::{MacroCmd, MacroDef, MacroState, RemapRule};
use crate::theme;
use crate::worker::{Action, DeviceKey, DeviceKind, DeviceView, Job, Shared};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Status,
    Mouse,
    Macros,
    Audio,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Inicio,
    Dispositivo,
}

pub struct HidraApp {
    shared: Arc<Mutex<Shared>>,
    worker_tx: Sender<Job>,
    macro_shared: Arc<Mutex<MacroState>>,
    macro_tx: Sender<MacroCmd>,
    selected: Option<DeviceKey>,
    drafts_for: Option<DeviceKey>,
    view: View,
    tab: Tab,
    config: Config,
    dpi_draft: u32,
    poll_draft: u16,
    side_draft: u8,
    vol: u8,
    vol_muted: bool,
    mic: u8,
    mic_muted: bool,
    last_audio_edit: Instant,
    eq_msg: Option<String>,
    macro_name: String,
    loaded_record_name: Option<String>,
    record_device: Option<usize>,
    remap_device: Option<usize>,
    remap_button: u16,
    remap_key: u16,
}

fn key_choices() -> Vec<(u16, &'static str)> {
    use evdev::KeyCode as K;
    let pairs: &[(K, &str)] = &[
        (K::KEY_A, "A"),
        (K::KEY_B, "B"),
        (K::KEY_C, "C"),
        (K::KEY_D, "D"),
        (K::KEY_E, "E"),
        (K::KEY_F, "F"),
        (K::KEY_G, "G"),
        (K::KEY_H, "H"),
        (K::KEY_I, "I"),
        (K::KEY_J, "J"),
        (K::KEY_K, "K"),
        (K::KEY_L, "L"),
        (K::KEY_M, "M"),
        (K::KEY_N, "N"),
        (K::KEY_O, "O"),
        (K::KEY_P, "P"),
        (K::KEY_Q, "Q"),
        (K::KEY_R, "R"),
        (K::KEY_S, "S"),
        (K::KEY_T, "T"),
        (K::KEY_U, "U"),
        (K::KEY_V, "V"),
        (K::KEY_W, "W"),
        (K::KEY_X, "X"),
        (K::KEY_Y, "Y"),
        (K::KEY_Z, "Z"),
        (K::KEY_1, "1"),
        (K::KEY_2, "2"),
        (K::KEY_3, "3"),
        (K::KEY_4, "4"),
        (K::KEY_5, "5"),
        (K::KEY_6, "6"),
        (K::KEY_7, "7"),
        (K::KEY_8, "8"),
        (K::KEY_9, "9"),
        (K::KEY_0, "0"),
        (K::KEY_F1, "F1"),
        (K::KEY_F2, "F2"),
        (K::KEY_F3, "F3"),
        (K::KEY_F4, "F4"),
        (K::KEY_F5, "F5"),
        (K::KEY_F6, "F6"),
        (K::KEY_F7, "F7"),
        (K::KEY_F8, "F8"),
        (K::KEY_F9, "F9"),
        (K::KEY_F10, "F10"),
        (K::KEY_F11, "F11"),
        (K::KEY_F12, "F12"),
        (K::KEY_SPACE, "Espaço"),
        (K::KEY_ENTER, "Enter"),
        (K::KEY_ESC, "Esc"),
        (K::KEY_TAB, "Tab"),
        (K::KEY_BACKSPACE, "Backspace"),
        (K::KEY_DELETE, "Delete"),
        (K::KEY_LEFT, "←"),
        (K::KEY_RIGHT, "→"),
        (K::KEY_UP, "↑"),
        (K::KEY_DOWN, "↓"),
        (K::KEY_LEFTCTRL, "Ctrl esq"),
        (K::KEY_LEFTSHIFT, "Shift esq"),
        (K::KEY_LEFTALT, "Alt esq"),
        (K::KEY_LEFTMETA, "Super esq"),
        (K::KEY_HOME, "Home"),
        (K::KEY_END, "End"),
        (K::KEY_PAGEUP, "PgUp"),
        (K::KEY_PAGEDOWN, "PgDn"),
    ];
    pairs.iter().map(|(k, n)| (k.code(), *n)).collect()
}

fn button_choices() -> Vec<(u16, &'static str)> {
    use evdev::KeyCode as K;
    vec![
        (K::BTN_LEFT.code(), "Botão esquerdo"),
        (K::BTN_RIGHT.code(), "Botão direito"),
        (K::BTN_MIDDLE.code(), "Botão do meio"),
        (K::BTN_SIDE.code(), "Lateral"),
        (K::BTN_EXTRA.code(), "Extra"),
        (K::BTN_FORWARD.code(), "Avançar"),
        (K::BTN_BACK.code(), "Voltar"),
        (K::BTN_TASK.code(), "Task"),
    ]
}

fn code_label(choices: &[(u16, &'static str)], code: u16) -> String {
    choices
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| format!("código {code}"))
}

fn truncar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

fn chip(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgb(0x23, 0x23, 0x23),
        ))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).color(theme::MUTED));
        });
}

fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        egui::RichText::new(text.into())
            .size(12.0)
            .color(theme::MUTED),
    );
}

// Card ocupando a largura toda da área, como no mockup.
fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    theme::card().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add(ui);
    });
}

// Título de card do mockup: caixa alta pequena e apagada.
fn card_title(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(11.0)
            .family(theme::familia_media())
            .color(theme::MUTED),
    );
    ui.add_space(8.0);
}

// Controle segmentado (abas/polling): grupo com borda e a opção ativa em branco.
fn segmented<T: Copy + PartialEq>(ui: &mut egui::Ui, current: &mut T, items: &[(T, String)]) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgb(0x1A, 0x1A, 0x1A);
                ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
                ui.visuals_mut().widgets.active.bg_fill = Color32::from_rgb(0x22, 0x22, 0x22);
                ui.visuals_mut().widgets.active.bg_stroke = egui::Stroke::NONE;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (value, label) in items {
                        let on = current == value;
                        let text = egui::RichText::new(label)
                            .size(12.0)
                            .family(if on {
                                theme::familia_media()
                            } else {
                                egui::FontFamily::Proportional
                            })
                            .color(if on { Color32::BLACK } else { theme::MUTED });
                        let mut button = egui::Button::new(text)
                            .corner_radius(CornerRadius::same(7))
                            .min_size(Vec2::new(0.0, 22.0));
                        if on {
                            button = button.fill(Color32::WHITE);
                        }
                        if ui.add(button).clicked() {
                            *current = *value;
                        }
                    }
                });
            });
        });
}

// Ação principal do card: azul cheio do mockup (contraste 5,8:1 com o branco).
fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(text)
                .size(12.5)
                .family(theme::familia_media())
                .color(Color32::WHITE),
        )
        .fill(Color32::from_rgb(0x00, 0x66, 0xCC))
        .corner_radius(CornerRadius::same(8)),
    )
}

fn contar(n: usize, um: &str, muitos: &str) -> String {
    if n == 1 {
        format!("1 {um}")
    } else {
        format!("{n} {muitos}")
    }
}

fn field(ui: &mut egui::Ui, label: &str, value: &str, mono: bool) {
    ui.label(egui::RichText::new(label).size(12.0).color(theme::MUTED));
    if mono {
        ui.monospace(egui::RichText::new(value).size(12.0).color(theme::TEXT));
    } else {
        ui.label(egui::RichText::new(value).size(13.0).color(theme::TEXT));
    }
    ui.end_row();
}

fn battery_bar(ui: &mut egui::Ui, id: egui::Id, frac: f32, color: Color32) {
    let w = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 8.0), egui::Sense::hover());
    let animated = ui
        .ctx()
        .animate_value_with_time(id, frac.clamp(0.0, 1.0), 0.8);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(4), theme::SURFACE2);
    let mut fill = rect;
    fill.set_width(rect.width() * animated);
    if fill.width() > 4.0 {
        painter.rect_filled(fill, CornerRadius::same(4), color);
    }
}

fn device_card(ui: &mut egui::Ui, d: &DeviceView, selected: bool) -> egui::Response {
    let id = egui::Id::unique(("devcard", &d.key.path, d.key.index));
    let desired = Vec2::new(ui.available_width(), 56.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &d.name));
    let target = if selected {
        1.0
    } else if resp.hovered() {
        0.45
    } else {
        0.0
    };
    let t = ui.ctx().animate_value_with_time(id, target, 0.15);
    let bg = theme::lerp_color(theme::SIDEBAR, theme::SURFACE2, t);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    if selected {
        painter.rect_stroke(
            rect,
            CornerRadius::same(10),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0x24, 0x24, 0x24)),
            egui::StrokeKind::Inside,
        );
        let bar = egui::Rect::from_min_size(
            rect.min + Vec2::new(0.0, 9.0),
            Vec2::new(3.0, rect.height() - 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    }
    let inner = rect.shrink2(Vec2::new(12.0, 8.0));
    painter.text(
        inner.left_top(),
        Align2::LEFT_TOP,
        truncar(&d.name, 36),
        FontId::new(13.0, theme::familia_media()),
        if selected {
            theme::TEXT
        } else {
            Color32::from_rgb(0xE0, 0xE0, 0xE0)
        },
    );
    let meta_y = inner.top() + 22.0;
    let mut job = egui::text::LayoutJob::default();
    job.append(
        d.kind.label(),
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(11.0),
            color: theme::MUTED,
            ..Default::default()
        },
    );
    if let Some(b) = &d.battery {
        let value = b
            .percent
            .map(|p| format!("{p}%"))
            .or_else(|| b.millivolts.map(|mv| format!("{mv} mV")));
        if let Some(value) = value {
            job.append(
                &format!("   {value}"),
                0.0,
                egui::TextFormat {
                    font_id: FontId::new(11.0, theme::familia_forte()),
                    color: theme::TEXT,
                    ..Default::default()
                },
            );
        }
    }
    let galley = painter.layout_job(job);
    painter.galley(egui::Pos2::new(inner.left(), meta_y), galley, theme::MUTED);
    resp
}

// Curvas prontas do equalizador (ganho em dB por banda).
const EQ_PRESETS: [(&str, [f32; 10]); 4] = [
    ("Plano", [0.0; 10]),
    (
        "Graves",
        [5.0, 4.0, 3.0, 1.0, 0.0, 0.0, -0.5, -1.0, -1.5, -2.0],
    ),
    ("Voz", [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 3.0, 1.5, 0.0]),
    (
        "Agudos",
        [-1.0, -1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.5, 5.0],
    ),
];

fn freq_label(i: usize) -> String {
    let f = audio::EQ_FREQS[i];
    if f >= 1000.0 {
        format!("{:.0}k", f / 1000.0)
    } else {
        format!("{f:.0}")
    }
}

// Depois de reiniciar o áudio o pipewire-pulse demora um instante para subir.
fn definir_sink_padrao_com_retry(nome: &str) {
    if nome.is_empty() {
        return;
    }
    for _ in 0..8 {
        audio::definir_sink_padrao(nome);
        if audio::sink_padrao().as_deref() == Some(nome) {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

// Slider com marcas de escala embaixo, no estilo dos faders do painel de áudio.
fn fader(ui: &mut egui::Ui, value: &mut u8, texto: &str) -> egui::Response {
    ui.spacing_mut().slider_width = (ui.available_width() - 170.0).max(120.0);
    let resp = ui.add(egui::Slider::new(value, 0..=100).suffix("%").text(texto));
    let largura = ui.spacing().slider_width;
    let (marcas, _) = ui.allocate_exact_size(Vec2::new(largura, 9.0), egui::Sense::hover());
    let painter = ui.painter();
    let x0 = marcas.left() + 6.0;
    let y = marcas.top() + 1.0;
    for i in 0..=20 {
        let x = x0 + (largura - 12.0) * i as f32 / 20.0;
        let alto = i % 5 == 0;
        painter.vline(
            x,
            y..=y + if alto { 6.0 } else { 3.0 },
            egui::Stroke::new(1.0, theme::BORDER),
        );
    }
    resp
}

// Ilustração do dispositivo: render oficial quando existe, senão o vetor.
fn render_art(ui: &mut egui::Ui, kind: DeviceKind, altura: f32) {
    if let Some(src) = device_art::imagem(kind) {
        ui.add(egui::Image::new(src).max_height(altura));
    } else {
        device_art::draw(ui, kind, altura);
    }
}

fn bateria_frac(b: &crate::hidpp::BatteryInfo) -> f32 {
    b.percent
        .map(|p| p as f32 / 100.0)
        .or_else(|| b.millivolts.map(|mv| (mv as f32 - 3000.0) / 1200.0))
        .unwrap_or(0.0)
}

// Card da grade inicial: nome, status, ilustração grande e seta de abrir.
fn device_tile(ui: &mut egui::Ui, d: &DeviceView) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(296.0, 240.0), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &d.name));
    let id = egui::Id::unique(("tile", &d.key.path, d.key.index));
    let hover = ui
        .ctx()
        .animate_value_with_time(id, if resp.hovered() { 1.0 } else { 0.0 }, 0.15);
    let painter = ui.painter().clone();
    painter.rect_filled(
        rect,
        CornerRadius::same(12),
        theme::lerp_color(theme::SURFACE, theme::SURFACE2, hover),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        egui::Stroke::new(
            1.0,
            theme::lerp_color(theme::BORDER, Color32::from_rgb(0x38, 0x38, 0x38), hover),
        ),
        egui::StrokeKind::Inside,
    );

    painter.text(
        rect.left_top() + Vec2::new(16.0, 13.0),
        Align2::LEFT_TOP,
        truncar(&d.name, 30),
        FontId::new(13.5, theme::familia_media()),
        theme::TEXT,
    );

    // linha de status: tipo e bateria
    let mut x = rect.left() + 16.0;
    let y = rect.top() + 36.0;
    painter.text(
        Pos2::new(x, y),
        Align2::LEFT_TOP,
        d.kind.label(),
        FontId::proportional(11.0),
        theme::MUTED,
    );
    x += 56.0;
    if let Some(b) = &d.battery {
        icons::bateria(
            &painter,
            Rect::from_min_size(Pos2::new(x, y + 1.5), Vec2::new(18.0, 10.0)),
            theme::MUTED,
            bateria_frac(b),
        );
        x += 23.0;
        let texto = b
            .percent
            .map(|p| format!("{p}%"))
            .or_else(|| b.millivolts.map(|mv| format!("{mv} mV")));
        if let Some(texto) = texto {
            painter.text(
                Pos2::new(x, y),
                Align2::LEFT_TOP,
                texto,
                FontId::proportional(11.0),
                theme::MUTED,
            );
        }
    }

    // ilustração do produto
    let arte = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + 52.0),
        Pos2::new(rect.right(), rect.bottom() - 30.0),
    );
    let mut arte_ui = ui.new_child(egui::UiBuilder::new().max_rect(arte).layout(
        egui::Layout::centered_and_justified(egui::Direction::TopDown),
    ));
    if let Some(src) = device_art::imagem(d.kind) {
        arte_ui.add(egui::Image::new(src).max_height(arte.height() - 8.0));
    } else {
        let t = ui.input(|i| i.time) as f32;
        device_art::draw_in(arte_ui.painter(), arte, d.kind, t);
    }

    // seta de abrir (o card inteiro é clicável)
    let abrir = Rect::from_min_size(
        Pos2::new(rect.right() - 40.0, rect.bottom() - 40.0),
        Vec2::splat(24.0),
    );
    painter.rect_stroke(
        abrir,
        CornerRadius::same(6),
        egui::Stroke::new(1.0, theme::BORDER),
        egui::StrokeKind::Inside,
    );
    icons::seta(&painter, abrir, theme::MUTED);

    resp
}

impl HidraApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        shared: Arc<Mutex<Shared>>,
        worker_tx: Sender<Job>,
        macro_shared: Arc<Mutex<MacroState>>,
        macro_tx: Sender<MacroCmd>,
    ) -> Self {
        theme::apply(&cc.egui_ctx);
        let mut config = Config::load();
        // o estado do sistema manda: filter-chain existente = EQ ligado
        config.eq.ativo = audio::eq_conf_existe();
        if config.eq.bandas.len() != audio::EQ_FREQS.len() {
            config.eq.bandas = vec![0.0; audio::EQ_FREQS.len()];
        }
        let _ = macro_tx.send(MacroCmd::ListDevices);
        Self {
            shared,
            worker_tx,
            macro_shared,
            macro_tx,
            selected: None,
            drafts_for: None,
            view: View::Inicio,
            tab: Tab::Status,
            config,
            dpi_draft: 0,
            poll_draft: 0,
            side_draft: 0,
            vol: 0,
            vol_muted: false,
            mic: 0,
            mic_muted: false,
            last_audio_edit: Instant::now() - Duration::from_secs(10),
            eq_msg: None,
            macro_name: String::new(),
            loaded_record_name: None,
            record_device: None,
            remap_device: None,
            remap_button: evdev::KeyCode::BTN_LEFT.code(),
            remap_key: evdev::KeyCode::KEY_ENTER.code(),
        }
    }

    fn load_drafts(&mut self, d: &DeviceView) {
        self.dpi_draft = d.dpi.as_ref().map(|x| x.current).unwrap_or(0);
        self.poll_draft = d.report_rate.as_ref().map(|x| x.current_hz).unwrap_or(0);
        self.side_draft = d.sidetone.unwrap_or(0);
        self.drafts_for = Some(d.key.clone());
    }

    fn send(&self, action: Action, key: &DeviceKey, value: u32) {
        let _ = self.worker_tx.send(Job {
            action,
            key: Some(key.clone()),
            value,
        });
    }

    fn render_top(&mut self, ui: &mut egui::Ui, status: &str, scanning: bool) {
        egui::Panel::top("topo")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(
                        egui::RichText::new("Hid")
                            .size(17.0)
                            .family(theme::familia_forte())
                            .color(theme::TEXT),
                    );
                    ui.label(
                        egui::RichText::new("ra")
                            .size(17.0)
                            .family(theme::familia_forte())
                            .color(theme::ACCENT),
                    );
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add_space(4.0);
                    if ui.button("Atualizar").clicked() {
                        let _ = self.worker_tx.send(Job {
                            action: Action::Refresh,
                            key: None,
                            value: 0,
                        });
                    }
                    if scanning {
                        ui.spinner();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        muted(ui, status);
                    });
                });
                ui.add_space(2.0);
                ui.separator();
            });
    }

    fn render_rail(&mut self, ui: &mut egui::Ui, devices: &[DeviceView]) {
        egui::Panel::left("trilho")
            .exact_size(56.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(8, 12)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                self.rail_botao(ui, View::Inicio, icons::grade, "Início");
                let selecionado = self
                    .selected
                    .as_ref()
                    .and_then(|k| devices.iter().find(|d| &d.key == k));
                if let Some(d) = selecionado {
                    let icone: fn(&egui::Painter, Rect, Color32) = match d.kind {
                        DeviceKind::Headset => icons::headset,
                        _ => icons::mouse,
                    };
                    self.rail_botao(ui, View::Dispositivo, icone, &d.name);
                }
            });
    }

    fn rail_botao(
        &mut self,
        ui: &mut egui::Ui,
        view: View,
        icone: fn(&egui::Painter, Rect, Color32),
        dica: &str,
    ) {
        let ativo = self.view == view;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, dica));
        let painter = ui.painter();
        if ativo {
            painter.rect_filled(rect, CornerRadius::same(10), theme::ACCENT);
        } else if resp.hovered() {
            painter.rect_filled(rect, CornerRadius::same(10), theme::SURFACE2);
        }
        let cor = if ativo { Color32::WHITE } else { theme::MUTED };
        icone(
            painter,
            Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
            cor,
        );
        if resp.clicked() {
            self.view = view;
        }
        resp.on_hover_text(dica);
    }

    fn render_home(&mut self, ui: &mut egui::Ui, devices: &[DeviceView]) {
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("Meus dispositivos")
                .size(18.0)
                .family(theme::familia_forte())
                .color(theme::TEXT),
        );
        muted(ui, "Escolha um periférico para ajustar");
        ui.add_space(14.0);
        if devices.is_empty() {
            ui.add_space(20.0);
            muted(
                ui,
                "Nenhum dispositivo HID++ encontrado. Conecte um periférico e clique em Atualizar.",
            );
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
            for d in devices {
                if device_tile(ui, d).clicked() {
                    self.selected = Some(d.key.clone());
                    self.view = View::Dispositivo;
                    self.tab = Tab::Status;
                    self.config.selected_device = Some(d.name.clone());
                    self.config.save();
                    self.load_drafts(d);
                }
            }
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui, devices: &[DeviceView]) {
        egui::Panel::left("dispositivos")
            .exact_size(292.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("DISPOSITIVOS")
                        .size(11.0)
                        .family(theme::familia_media())
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for d in devices {
                        let selected = self.selected.as_ref() == Some(&d.key);
                        if device_card(ui, d, selected).clicked() {
                            self.selected = Some(d.key.clone());
                            self.view = View::Dispositivo;
                            self.tab = Tab::Status;
                            self.config.selected_device = Some(d.name.clone());
                            self.config.save();
                            self.load_drafts(d);
                        }
                        ui.add_space(2.0);
                    }
                });
            });
    }

    fn render_header(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        // em janela estreita a arte sai e o texto usa a largura toda
        let com_arte = ui.available_width() >= 400.0;
        ui.horizontal(|ui| {
            let largura = if com_arte {
                (ui.available_width() - 170.0).max(220.0)
            } else {
                ui.available_width()
            };
            ui.allocate_ui_with_layout(
                Vec2::new(largura, 104.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.label(
                        egui::RichText::new(&d.name)
                            .size(18.0)
                            .family(theme::familia_forte())
                            .color(theme::TEXT),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        chip(ui, d.kind.label());
                        chip(ui, &format!("HID++ {}", d.protocol));
                        if let Some(fw) = &d.firmware {
                            chip(ui, &format!("fw {fw}"));
                        }
                        chip(
                            ui,
                            &format!("{}:{}", d.key.path.trim_start_matches("/dev/"), d.key.index),
                        );
                    });
                },
            );
            if com_arte {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(170.0, 104.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            render_art(ui, d.kind, 104.0);
                        },
                    );
                });
            }
        });
    }

    fn render_status(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        card(ui, |ui| {
            card_title(ui, "BATERIA");
            match &d.battery {
                Some(b) => {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if let Some(p) = b.percent {
                                ui.label(
                                    egui::RichText::new(p.to_string())
                                        .size(36.0)
                                        .family(theme::familia_forte())
                                        .color(theme::TEXT),
                                );
                                ui.label(egui::RichText::new("%").size(15.0).color(theme::MUTED));
                            } else if let Some(mv) = b.millivolts {
                                ui.label(
                                    egui::RichText::new(mv.to_string())
                                        .size(36.0)
                                        .family(theme::familia_forte())
                                        .color(theme::TEXT),
                                );
                                ui.label(egui::RichText::new("mV").size(15.0).color(theme::MUTED));
                            }
                        });
                        ui.vertical(|ui| {
                            let frac = b
                                .percent
                                .map(|p| p as f32 / 100.0)
                                .or_else(|| b.millivolts.map(|mv| (mv as f32 - 3000.0) / 1200.0))
                                .unwrap_or(0.0);
                            battery_bar(
                                ui,
                                egui::Id::unique(("bat", &d.key.path, d.key.index)),
                                frac,
                                theme::battery_color(b.percent),
                            );
                            ui.add_space(4.0);
                            if !b.status.is_empty() {
                                muted(ui, &b.status);
                            }
                        });
                    });
                }
                None => muted(ui, "sem leitura de bateria"),
            }
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            card_title(ui, "DISPOSITIVO");
            egui::Grid::new("status_grid")
                .num_columns(2)
                .spacing([16.0, 8.0])
                .show(ui, |ui| {
                    field(
                        ui,
                        "Nó",
                        &format!("{} índice {}", d.key.path, d.key.index),
                        true,
                    );
                    if let Some(buttons) = d.buttons {
                        field(ui, "Controles", &buttons.to_string(), false);
                    }
                    if let Some(dpi) = &d.dpi {
                        field(
                            ui,
                            "Sensor",
                            &format!(
                                "{} · faixa {}–{} · passo {}",
                                contar(dpi.sensors as usize, "sensor", "sensores"),
                                dpi.min,
                                dpi.max,
                                dpi.step
                            ),
                            false,
                        );
                    }
                });
            if !d.features.is_empty() {
                ui.add_space(6.0);
                ui.separator();
                egui::CollapsingHeader::new(
                    egui::RichText::new(format!("Recursos ({})", d.features.len()))
                        .size(12.0)
                        .color(theme::MUTED),
                )
                .show(ui, |ui| {
                    for (id, name) in &d.features {
                        ui.monospace(
                            egui::RichText::new(format!("{name}  0x{id:04X}")).color(theme::MUTED),
                        );
                    }
                });
            }
        });
    }

    fn render_mouse(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        let Some(dpi) = &d.dpi else {
            muted(ui, "Este dispositivo não expõe DPI ajustável.");
            return;
        };
        card(ui, |ui| {
            card_title(ui, "DPI");
            let mut resumo = contar(dpi.sensors as usize, "sensor", "sensores");
            if dpi.default > 0 {
                resumo.push_str(&format!(" · padrão {}", dpi.default));
            }
            if dpi.max > 0 {
                resumo.push_str(&format!(" · faixa {}–{}", dpi.min, dpi.max));
            }
            if dpi.step > 0 {
                resumo.push_str(&format!(" · passo {}", dpi.step));
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    egui::RichText::new(self.dpi_draft.to_string())
                        .size(20.0)
                        .family(theme::familia_forte())
                        .color(theme::TEXT),
                );
                ui.label(egui::RichText::new("DPI").size(12.0).color(theme::MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    muted(ui, &resumo);
                });
            });
            ui.add_space(6.0);
            if dpi.max > dpi.min && dpi.step > 0 {
                let min = dpi.min.max(100);
                let max = dpi.max;
                let step = dpi.step as f64;
                ui.spacing_mut().slider_width = (ui.available_width() - 20.0).max(160.0);
                ui.add(
                    egui::Slider::new(&mut self.dpi_draft, min..=max)
                        .step_by(step)
                        .show_value(false),
                );
            } else if !dpi.supported.is_empty() {
                egui::ComboBox::from_id_salt("dpi_combo")
                    .selected_text(format!("{} DPI", self.dpi_draft))
                    .show_ui(ui, |ui| {
                        for v in &dpi.supported {
                            ui.selectable_value(&mut self.dpi_draft, *v, format!("{v} DPI"));
                        }
                    });
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                muted(
                    ui,
                    "O sensor aplica na hora; o perfil onboard pode sobrescrever.",
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, "Aplicar").clicked() {
                        self.send(Action::SetDpi, &d.key, self.dpi_draft);
                        self.drafts_for = None;
                    }
                });
            });
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            card_title(ui, "TAXA DE POLLING");
            match &d.report_rate {
                Some(rr) if !rr.supported_hz.is_empty() => {
                    let items: Vec<(u16, String)> = rr
                        .supported_hz
                        .iter()
                        .map(|v| (*v, format!("{v}")))
                        .collect();
                    segmented(ui, &mut self.poll_draft, &items);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        muted(ui, "Se o firmware recusar, mude pelo perfil onboard.");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, "Aplicar").clicked() {
                                self.send(Action::SetReportRate, &d.key, self.poll_draft as u32);
                                self.drafts_for = None;
                            }
                        });
                    });
                }
                Some(rr) => {
                    ui.label(format!("{} Hz", rr.current_hz));
                }
                None => muted(ui, "n/d neste dispositivo"),
            }
        });
    }

    fn render_macros(&mut self, ui: &mut egui::Ui) {
        let (devices, recording, last_recorded, remapping, msg) = {
            let m = self.macro_shared.lock().unwrap();
            (
                m.devices.clone(),
                m.recording.clone(),
                m.last_recorded.clone(),
                m.remapping.clone(),
                m.message.clone(),
            )
        };
        if let Some(rec) = &last_recorded
            && self.loaded_record_name.as_deref() != Some(rec.name.as_str())
        {
            self.macro_name = rec.name.clone();
            self.loaded_record_name = Some(rec.name.clone());
        }

        card(ui, |ui| {
            card_title(ui, "MACRO");
            egui::ComboBox::from_id_salt("rec_dev")
                .selected_text(
                    self.record_device
                        .and_then(|i| devices.get(i))
                        .map(|(_, n)| n.clone())
                        .unwrap_or_else(|| "escolha o dispositivo".into()),
                )
                .show_ui(ui, |ui| {
                    for (i, (_, name)) in devices.iter().enumerate() {
                        ui.selectable_value(&mut self.record_device, Some(i), name);
                    }
                });
            ui.horizontal(|ui| {
                if recording.is_none() {
                    let can = self.record_device.and_then(|i| devices.get(i)).is_some();
                    if ui.add_enabled(can, egui::Button::new("Gravar")).clicked()
                        && let Some((path, _)) = self.record_device.and_then(|i| devices.get(i))
                    {
                        let _ = self.macro_tx.send(MacroCmd::StartRecord(path.clone()));
                    }
                } else if ui.button("Parar").clicked() {
                    let _ = self.macro_tx.send(MacroCmd::Stop);
                }
                if let Some(rec) = &recording {
                    ui.spinner();
                    ui.label(format!("gravando de {rec}"));
                }
            });
            if let Some(rec) = &last_recorded {
                ui.horizontal(|ui| {
                    muted(
                        ui,
                        format!("{}:", contar(rec.events.len(), "evento", "eventos")),
                    );
                    ui.text_edit_singleline(&mut self.macro_name);
                    if ui.button("Salvar macro").clicked() {
                        let mut m = MacroDef {
                            name: self.macro_name.trim().to_string(),
                            events: rec.events.clone(),
                        };
                        if m.name.is_empty() {
                            m.name = rec.name.clone();
                        }
                        self.config.macros.push(m);
                        self.config.save();
                    }
                    if ui.button("Tocar").clicked() {
                        let _ = self.macro_tx.send(MacroCmd::Play(rec.clone()));
                    }
                });
            }
            let mut to_delete = None;
            for (i, m) in self.config.macros.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.monospace(&m.name);
                    muted(
                        ui,
                        format!("({})", contar(m.events.len(), "evento", "eventos")),
                    );
                    if ui.small_button("Tocar").clicked() {
                        let _ = self.macro_tx.send(MacroCmd::Play(m.clone()));
                    }
                    if ui.small_button("Apagar").clicked() {
                        to_delete = Some(i);
                    }
                });
            }
            if let Some(i) = to_delete {
                self.config.macros.remove(i);
                self.config.save();
            }
        });

        ui.add_space(10.0);
        card(ui, |ui| {
            card_title(ui, "REMAPEAR BOTÃO");
            egui::ComboBox::from_id_salt("remap_dev")
                .selected_text(
                    self.remap_device
                        .and_then(|i| devices.get(i))
                        .map(|(_, n)| n.clone())
                        .unwrap_or_else(|| "escolha o dispositivo".into()),
                )
                .show_ui(ui, |ui| {
                    for (i, (_, name)) in devices.iter().enumerate() {
                        ui.selectable_value(&mut self.remap_device, Some(i), name);
                    }
                });
            let buttons = button_choices();
            let keys = key_choices();
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("remap_btn")
                    .selected_text(code_label(&buttons, self.remap_button))
                    .show_ui(ui, |ui| {
                        for (c, n) in &buttons {
                            ui.selectable_value(&mut self.remap_button, *c, *n);
                        }
                    });
                ui.label("→");
                egui::ComboBox::from_id_salt("remap_key")
                    .selected_text(code_label(&keys, self.remap_key))
                    .show_ui(ui, |ui| {
                        for (c, n) in &keys {
                            ui.selectable_value(&mut self.remap_key, *c, *n);
                        }
                    });
            });
            ui.horizontal(|ui| {
                if ui.button("Adicionar regra").clicked()
                    && let Some((_, name)) = self.remap_device.and_then(|i| devices.get(i))
                {
                    self.config.remaps.push(RemapRule {
                        device_name: name.clone(),
                        button: self.remap_button,
                        key: self.remap_key,
                    });
                    self.config.save();
                }
                if remapping.is_none() {
                    if ui.button("Ativar remapeamento").clicked()
                        && let Some((path, name)) = self.remap_device.and_then(|i| devices.get(i))
                    {
                        let rules: Vec<(u16, u16)> = self
                            .config
                            .remaps
                            .iter()
                            .filter(|r| &r.device_name == name)
                            .map(|r| (r.button, r.key))
                            .collect();
                        let rules = if rules.is_empty() {
                            vec![(self.remap_button, self.remap_key)]
                        } else {
                            rules
                        };
                        let _ = self.macro_tx.send(MacroCmd::ArmRemap(path.clone(), rules));
                    }
                } else if ui.button("Parar remapeamento").clicked() {
                    let _ = self.macro_tx.send(MacroCmd::Stop);
                }
                if let Some(r) = &remapping {
                    ui.spinner();
                    ui.label(format!("ativo em {r}"));
                }
            });
            let mut del = None;
            for (i, r) in self.config.remaps.iter().enumerate() {
                ui.horizontal(|ui| {
                    muted(
                        ui,
                        format!(
                            "{}: {} → {}",
                            r.device_name,
                            code_label(&buttons, r.button),
                            code_label(&keys, r.key)
                        ),
                    );
                    if ui.small_button("x").clicked() {
                        del = Some(i);
                    }
                });
            }
            if let Some(i) = del {
                self.config.remaps.remove(i);
                self.config.save();
            }
            if !msg.is_empty() {
                ui.add_space(4.0);
                muted(ui, msg);
            }
        });
    }

    fn render_audio(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        card(ui, |ui| {
            card_title(ui, "SIDETONE");
            if d.sidetone.is_some() {
                let r = fader(ui, &mut self.side_draft, "");
                if r.drag_stopped() {
                    self.send(Action::SetSidetone, &d.key, self.side_draft as u32);
                    self.drafts_for = None;
                }
            } else {
                muted(ui, "n/d neste dispositivo");
            }
        });
        ui.add_space(10.0);
        card(ui, |ui| {
            card_title(ui, "SAÍDA DE ÁUDIO · PIPEWIRE");
            let r = fader(ui, &mut self.vol, "volume");
            if r.changed() {
                audio::set_sink_volume(self.vol);
                self.last_audio_edit = Instant::now();
            }
            if ui.checkbox(&mut self.vol_muted, "mudo").changed() {
                audio::set_sink_mute(self.vol_muted);
                self.last_audio_edit = Instant::now();
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("MICROFONE")
                    .size(11.0)
                    .family(theme::familia_media())
                    .color(theme::MUTED),
            );
            let r = fader(ui, &mut self.mic, "volume");
            if r.changed() {
                audio::set_mic_volume(self.mic);
                self.last_audio_edit = Instant::now();
            }
            if ui.checkbox(&mut self.mic_muted, "mudo").changed() {
                audio::set_mic_mute(self.mic_muted);
                self.last_audio_edit = Instant::now();
            }
        });
        ui.add_space(10.0);
        card(ui, |ui| {
            card_title(ui, "EQUALIZADOR DA SAÍDA");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.config.eq.ativo, "Ativo");
                ui.add_space(10.0);
                for (nome, valores) in EQ_PRESETS {
                    if ui.small_button(nome).clicked() {
                        self.config.eq.bandas = valores.to_vec();
                    }
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.spacing_mut().slider_width = 82.0;
                for (i, banda) in self.config.eq.bandas.iter_mut().enumerate() {
                    ui.vertical(|ui| {
                        let r = ui.add(
                            egui::Slider::new(banda, -12.0..=12.0)
                                .vertical()
                                .show_value(false),
                        );
                        r.on_hover_text(format!("{:.0} dB", *banda));
                        ui.label(
                            egui::RichText::new(freq_label(i))
                                .size(10.0)
                                .color(theme::MUTED),
                        );
                    });
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().slider_width = (ui.available_width() - 260.0).max(160.0);
                ui.add(
                    egui::Slider::new(&mut self.config.eq.high_pass, 0.0..=400.0)
                        .suffix(" Hz")
                        .text("high-pass"),
                );
                if self.config.eq.high_pass <= 0.0 {
                    muted(ui, "desligado");
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                muted(
                    ui,
                    "Aplicar grava a configuração do PipeWire e reinicia o áudio por ~1 s.",
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, "Aplicar no sistema").clicked() {
                        self.aplicar_eq();
                    }
                });
            });
            if let Some(msg) = &self.eq_msg {
                ui.add_space(4.0);
                muted(ui, msg);
            }
        });
    }

    fn aplicar_eq(&mut self) {
        let resultado = if self.config.eq.ativo {
            // ao religar, o alvo é a saída real, nunca o próprio EQ
            let atual = audio::sink_padrao().unwrap_or_default();
            let alvo = if atual == audio::EQ_SINK {
                self.config.eq.saida_anterior.clone().unwrap_or_default()
            } else {
                self.config.eq.saida_anterior = Some(atual.clone());
                atual
            };
            audio::escrever_eq(&self.config.eq.bandas, self.config.eq.high_pass, &alvo)
        } else {
            audio::remover_eq()
        };
        match resultado {
            Ok(()) => {
                self.config.save();
                let reiniciou = audio::reiniciar_audio();
                if self.config.eq.ativo {
                    definir_sink_padrao_com_retry(audio::EQ_SINK);
                } else if let Some(anterior) = self.config.eq.saida_anterior.take() {
                    definir_sink_padrao_com_retry(&anterior);
                    self.config.save();
                }
                self.eq_msg = Some(if reiniciou {
                    "Equalizador aplicado; o áudio reiniciou.".to_string()
                } else {
                    "Configuração gravada, mas não consegui reiniciar o áudio.".to_string()
                });
            }
            Err(e) => self.eq_msg = Some(format!("Falha ao gravar a configuração: {e}")),
        }
    }
}

impl eframe::App for HidraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // 30 fps para as animações do tema
        ctx.request_repaint_after(Duration::from_millis(33));
        let (devices, status, scanning) = {
            let s = self.shared.lock().unwrap();
            (s.devices.clone(), s.status.clone(), s.scanning)
        };

        if self.selected.is_none() {
            self.selected = self
                .config
                .selected_device
                .as_ref()
                .and_then(|n| devices.iter().find(|d| &d.name == n).map(|d| d.key.clone()))
                .or_else(|| devices.first().map(|d| d.key.clone()));
        }
        let selected_view = self
            .selected
            .as_ref()
            .and_then(|k| devices.iter().find(|d| &d.key == k).cloned());
        if let Some(v) = &selected_view
            && self.drafts_for.as_ref() != Some(&v.key)
        {
            self.load_drafts(v);
        }

        if self.tab == Tab::Audio && self.last_audio_edit.elapsed() > Duration::from_secs(3) {
            if let Some((v, m)) = audio::sink_volume() {
                self.vol = v;
                self.vol_muted = m;
            }
            if let Some((v, m)) = audio::mic_volume() {
                self.mic = v;
                self.mic_muted = m;
            }
        }

        self.render_top(ui, &status, scanning);
        self.render_rail(ui, &devices);
        if self.view == View::Dispositivo {
            self.render_sidebar(ui, &devices);
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(24, 18)),
            )
            .show(ui, |ui| {
                if self.view == View::Inicio {
                    self.render_home(ui, &devices);
                    return;
                }
                let Some(d) = selected_view else {
                    ui.centered_and_justified(|ui| {
                        muted(
                            ui,
                            "Nenhum dispositivo HID++ encontrado. Conecte um periférico e clique em Atualizar.",
                        );
                    });
                    return;
                };
                self.render_header(ui, &d);
                ui.add_space(12.0);
                let mut items = vec![(Tab::Status, "Status".to_string())];
                if d.kind == DeviceKind::Mouse {
                    items.push((Tab::Mouse, "Mouse".to_string()));
                }
                items.push((Tab::Macros, "Botões e macros".to_string()));
                // o áudio é do sistema (volume, EQ), não só do headset
                items.push((Tab::Audio, "Áudio".to_string()));
                if !items.iter().any(|(t, _)| *t == self.tab) {
                    self.tab = Tab::Status;
                }
                segmented(ui, &mut self.tab, &items);
                ui.add_space(12.0);
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Status => self.render_status(ui, &d),
                    Tab::Mouse => self.render_mouse(ui, &d),
                    Tab::Macros => self.render_macros(ui),
                    Tab::Audio => self.render_audio(ui, &d),
                });
            });
    }
}
