// Janela egui: tema OLED, lista de dispositivos à esquerda, abas por dispositivo.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Vec2};

use crate::audio;
use crate::config::Config;
use crate::device_art;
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

pub struct HidraApp {
    shared: Arc<Mutex<Shared>>,
    worker_tx: Sender<Job>,
    macro_shared: Arc<Mutex<MacroState>>,
    macro_tx: Sender<MacroCmd>,
    selected: Option<DeviceKey>,
    drafts_for: Option<DeviceKey>,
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
        .fill(theme::SURFACE2)
        .stroke(egui::Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).color(theme::MUTED));
        });
}

fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        egui::RichText::new(text.into())
            .size(11.5)
            .color(theme::MUTED),
    );
}

fn battery_bar(ui: &mut egui::Ui, id: egui::Id, frac: f32, color: Color32) {
    let w = ui.available_width().clamp(120.0, 360.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 10.0), egui::Sense::hover());
    let animated = ui
        .ctx()
        .animate_value_with_time(id, frac.clamp(0.0, 1.0), 0.8);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), theme::SURFACE2);
    let mut fill = rect;
    fill.set_width(rect.width() * animated);
    if fill.width() > 4.0 {
        painter.rect_filled(fill, CornerRadius::same(5), color);
    }
}

fn device_card(ui: &mut egui::Ui, d: &DeviceView, selected: bool) -> egui::Response {
    let id = egui::Id::unique(("devcard", &d.key.path, d.key.index));
    let desired = Vec2::new(ui.available_width(), 54.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &d.name));
    let target = if selected {
        1.0
    } else if resp.hovered() {
        0.55
    } else {
        0.0
    };
    let t = ui.ctx().animate_value_with_time(id, target, 0.15);
    let bg = theme::lerp_color(theme::BG, theme::SURFACE2, t);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    if selected {
        let bar = egui::Rect::from_min_size(
            rect.min + Vec2::new(0.0, 9.0),
            Vec2::new(3.0, rect.height() - 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    }
    painter.text(
        rect.left_top() + Vec2::new(12.0, 9.0),
        Align2::LEFT_TOP,
        truncar(&d.name, 32),
        FontId::proportional(12.5),
        if selected {
            theme::TEXT
        } else {
            Color32::from_rgb(0xD0, 0xD0, 0xD0)
        },
    );
    let mut meta = d.kind.label().to_string();
    if let Some(b) = &d.battery {
        meta.push_str("  ·  ");
        if let Some(p) = b.percent {
            meta.push_str(&format!("{p}%"));
        } else if let Some(mv) = b.millivolts {
            meta.push_str(&format!("{mv} mV"));
        }
    }
    painter.text(
        rect.left_top() + Vec2::new(12.0, 30.0),
        Align2::LEFT_TOP,
        meta,
        FontId::proportional(11.0),
        theme::MUTED,
    );
    let dot = egui::Pos2::new(rect.right() - 14.0, rect.center().y);
    painter.circle_filled(
        dot,
        3.0,
        if d.battery.is_some() {
            theme::OK.gamma_multiply(0.9)
        } else {
            theme::MUTED.gamma_multiply(0.5)
        },
    );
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
        let config = Config::load();
        let _ = macro_tx.send(MacroCmd::ListDevices);
        Self {
            shared,
            worker_tx,
            macro_shared,
            macro_tx,
            selected: None,
            drafts_for: None,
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
        egui::Panel::top("topo").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("●").color(theme::ACCENT).size(11.0));
                ui.label(egui::RichText::new("Hidra").size(17.0).strong());
                ui.add_space(6.0);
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
            ui.add_space(4.0);
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui, devices: &[DeviceView]) {
        egui::Panel::left("dispositivos")
            .resizable(true)
            .default_size(270.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("DISPOSITIVOS")
                        .size(10.0)
                        .color(theme::MUTED),
                );
                ui.add_space(4.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for d in devices {
                        let selected = self.selected.as_ref() == Some(&d.key);
                        if device_card(ui, d, selected).clicked() {
                            self.selected = Some(d.key.clone());
                            self.tab = Tab::Status;
                            self.config.selected_device = Some(d.name.clone());
                            self.config.save();
                            self.load_drafts(d);
                        }
                        ui.add_space(4.0);
                    }
                });
            });
    }

    fn render_status(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        theme::card().show(ui, |ui| {
            device_art::draw(ui, d.kind, 128.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&d.name).size(16.0).strong());
                chip(ui, d.kind.label());
                chip(ui, &format!("HID++ {}", d.protocol));
                if let Some(fw) = &d.firmware {
                    chip(ui, &format!("fw {fw}"));
                }
            });
            ui.add_space(4.0);
            match &d.battery {
                Some(b) => {
                    ui.horizontal(|ui| {
                        if let Some(p) = b.percent {
                            ui.label(egui::RichText::new(format!("{p}%")).size(28.0).strong());
                        } else if let Some(mv) = b.millivolts {
                            ui.label(egui::RichText::new(format!("{mv} mV")).size(28.0).strong());
                        }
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
                            if !b.status.is_empty() {
                                muted(ui, &b.status);
                            }
                        });
                    });
                }
                None => muted(ui, "sem leitura de bateria"),
            }
        });
        ui.add_space(10.0);
        theme::card().show(ui, |ui| {
            egui::Grid::new("status_grid")
                .num_columns(2)
                .spacing([14.0, 7.0])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Nó").color(theme::MUTED));
                    ui.monospace(format!("{} índice {}", d.key.path, d.key.index));
                    ui.end_row();
                    if let Some(buttons) = d.buttons {
                        ui.label(egui::RichText::new("Controles").color(theme::MUTED));
                        ui.label(format!("{buttons}"));
                        ui.end_row();
                    }
                    if let Some(dpi) = &d.dpi {
                        ui.label(egui::RichText::new("Sensor").color(theme::MUTED));
                        ui.label(format!(
                            "{} sensor(es) · faixa {}–{} · passo {}",
                            dpi.sensors, dpi.min, dpi.max, dpi.step
                        ));
                        ui.end_row();
                    }
                });
        });
        ui.add_space(10.0);
        theme::card().show(ui, |ui| {
            egui::CollapsingHeader::new(
                egui::RichText::new(format!("Features ({})", d.features.len())).color(theme::MUTED),
            )
            .show(ui, |ui| {
                for (id, name) in &d.features {
                    ui.monospace(
                        egui::RichText::new(format!("{name}  0x{id:04X}")).color(theme::MUTED),
                    );
                }
            });
        });
    }

    fn render_mouse(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        let Some(dpi) = &d.dpi else {
            muted(ui, "Este dispositivo não expõe DPI ajustável.");
            return;
        };
        theme::card().show(ui, |ui| {
            ui.label(egui::RichText::new("DPI").size(10.5).color(theme::MUTED));
            let mut resumo = format!("{} sensor(es) · atual {}", dpi.sensors, dpi.current);
            if dpi.default > 0 {
                resumo.push_str(&format!(" · padrão {}", dpi.default));
            }
            if dpi.max > 0 {
                resumo.push_str(&format!(" · faixa {}–{}", dpi.min, dpi.max));
            }
            if dpi.step > 0 {
                resumo.push_str(&format!(" · passo {}", dpi.step));
            }
            muted(ui, resumo);
            ui.add_space(4.0);
            if !dpi.supported.is_empty() {
                egui::ComboBox::from_id_salt("dpi_combo")
                    .selected_text(format!("{} DPI", self.dpi_draft))
                    .show_ui(ui, |ui| {
                        for v in &dpi.supported {
                            ui.selectable_value(&mut self.dpi_draft, *v, format!("{v} DPI"));
                        }
                    });
            } else {
                let min = dpi.min.max(100);
                let max = dpi.max.max(12000);
                let step = if dpi.step > 0 { dpi.step as f64 } else { 50.0 };
                ui.add(
                    egui::Slider::new(&mut self.dpi_draft, min..=max)
                        .step_by(step)
                        .suffix(" DPI"),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                muted(
                    ui,
                    "O sensor aplica na hora; o perfil onboard pode sobrescrever.",
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Aplicar DPI").clicked() {
                        self.send(Action::SetDpi, &d.key, self.dpi_draft);
                        self.drafts_for = None;
                    }
                });
            });
        });
        ui.add_space(10.0);
        theme::card().show(ui, |ui| {
            ui.label(
                egui::RichText::new("TAXA DE POLLING")
                    .size(10.5)
                    .color(theme::MUTED),
            );
            match &d.report_rate {
                Some(rr) if !rr.supported_hz.is_empty() => {
                    ui.horizontal(|ui| {
                        for v in &rr.supported_hz {
                            if ui
                                .selectable_label(self.poll_draft == *v, format!("{v} Hz"))
                                .clicked()
                            {
                                self.poll_draft = *v;
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        muted(
                            ui,
                            "O firmware do G305 só aceita mudar pelo perfil onboard.",
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Aplicar polling").clicked() {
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

        theme::card().show(ui, |ui| {
            ui.label(egui::RichText::new("MACRO").size(10.5).color(theme::MUTED));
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
                    muted(ui, format!("{} evento(s):", rec.events.len()));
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
                    muted(ui, format!("({} eventos)", m.events.len()));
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
        theme::card().show(ui, |ui| {
            ui.label(
                egui::RichText::new("REMAPEAR BOTÃO")
                    .size(10.5)
                    .color(theme::MUTED),
            );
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
        theme::card().show(ui, |ui| {
            ui.label(
                egui::RichText::new("SIDETONE")
                    .size(10.5)
                    .color(theme::MUTED),
            );
            if d.sidetone.is_some() {
                let r = ui.add(egui::Slider::new(&mut self.side_draft, 0..=100).suffix("%"));
                if r.drag_stopped() {
                    self.send(Action::SetSidetone, &d.key, self.side_draft as u32);
                    self.drafts_for = None;
                }
            } else {
                muted(ui, "n/d neste dispositivo");
            }
        });
        ui.add_space(10.0);
        theme::card().show(ui, |ui| {
            ui.label(
                egui::RichText::new("SAÍDA DE ÁUDIO · PIPEWIRE")
                    .size(10.5)
                    .color(theme::MUTED),
            );
            let r = ui.add(
                egui::Slider::new(&mut self.vol, 0..=100)
                    .suffix("%")
                    .text("volume"),
            );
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
                    .size(10.5)
                    .color(theme::MUTED),
            );
            let r = ui.add(
                egui::Slider::new(&mut self.mic, 0..=100)
                    .suffix("%")
                    .text("volume"),
            );
            if r.changed() {
                audio::set_mic_volume(self.mic);
                self.last_audio_edit = Instant::now();
            }
            if ui.checkbox(&mut self.mic_muted, "mudo").changed() {
                audio::set_mic_mute(self.mic_muted);
                self.last_audio_edit = Instant::now();
            }
        });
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
        self.render_sidebar(ui, &devices);

        egui::CentralPanel::default().show(ui, |ui| {
            let Some(d) = selected_view else {
                ui.centered_and_justified(|ui| {
                    muted(
                        ui,
                        "Nenhum dispositivo HID++ encontrado. Conecte um periférico e clique em Atualizar.",
                    );
                });
                return;
            };
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Status, "Status");
                if d.kind == DeviceKind::Mouse {
                    ui.selectable_value(&mut self.tab, Tab::Mouse, "Mouse");
                }
                ui.selectable_value(&mut self.tab, Tab::Macros, "Botões e macros");
                if d.kind == DeviceKind::Headset {
                    ui.selectable_value(&mut self.tab, Tab::Audio, "Áudio");
                }
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                Tab::Status => self.render_status(ui, &d),
                Tab::Mouse => self.render_mouse(ui, &d),
                Tab::Macros => self.render_macros(ui),
                Tab::Audio => self.render_audio(ui, &d),
            });
        });
    }
}
