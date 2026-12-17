// Janela egui: lista de dispositivos à esquerda, abas por dispositivo.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::audio;
use crate::config::Config;
use crate::macros::{MacroCmd, MacroDef, MacroState, RemapRule};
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

impl HidraApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        shared: Arc<Mutex<Shared>>,
        worker_tx: Sender<Job>,
        macro_shared: Arc<Mutex<MacroState>>,
        macro_tx: Sender<MacroCmd>,
    ) -> Self {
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
            ui.horizontal(|ui| {
                ui.heading("Hidra");
                ui.separator();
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
                ui.label(status);
            });
            ui.add_space(2.0);
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui, devices: &[DeviceView]) {
        egui::Panel::left("dispositivos")
            .resizable(true)
            .default_size(260.0)
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.strong("Dispositivos");
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for d in devices {
                        let selected = self.selected.as_ref() == Some(&d.key);
                        let text = format!("{}  ·  {}", d.name, d.kind.label());
                        if ui.selectable_label(selected, text).clicked() {
                            self.selected = Some(d.key.clone());
                            self.tab = Tab::Status;
                            self.config.selected_device = Some(d.name.clone());
                            self.config.save();
                            self.load_drafts(d);
                        }
                        if let Some(b) = &d.battery {
                            let txt = match (b.percent, b.millivolts) {
                                (Some(p), _) => format!("{p}% · {}", b.status),
                                (None, Some(mv)) => format!("{mv} mV · {}", b.status),
                                _ => b.status.clone(),
                            };
                            ui.small(format!("    {txt}"));
                        }
                        ui.add_space(4.0);
                    }
                });
            });
    }

    fn render_status(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        egui::Grid::new("status_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.strong("Nome");
                ui.label(&d.name);
                ui.end_row();
                ui.strong("Tipo");
                ui.label(d.kind.label());
                ui.end_row();
                ui.strong("HID++");
                ui.label(&d.protocol);
                ui.end_row();
                ui.strong("Firmware");
                ui.label(d.firmware.clone().unwrap_or_else(|| "n/d".into()));
                ui.end_row();
                ui.strong("Nó");
                ui.monospace(format!("{} índice {}", d.key.path, d.key.index));
                ui.end_row();
                if let Some(buttons) = d.buttons {
                    ui.strong("Controles");
                    ui.label(format!("{buttons}"));
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
        ui.strong("Bateria");
        if let Some(b) = &d.battery {
            if let Some(p) = b.percent {
                ui.add(
                    egui::ProgressBar::new(p as f32 / 100.0)
                        .text(format!("{p}%"))
                        .desired_width(220.0),
                );
            }
            if let Some(mv) = b.millivolts {
                ui.label(format!("{mv} mV"));
            }
            ui.label(&b.status);
        } else {
            ui.weak("sem leitura de bateria");
        }
        ui.add_space(10.0);
        egui::CollapsingHeader::new(format!("Features ({})", d.features.len())).show(ui, |ui| {
            for (id, name) in &d.features {
                ui.monospace(format!("{name}  0x{id:04X}"));
            }
        });
    }

    fn render_mouse(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        let Some(dpi) = &d.dpi else {
            ui.weak("Este dispositivo não expõe DPI ajustável.");
            return;
        };
        ui.strong("DPI");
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
        ui.label(resumo);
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
        if ui.button("Aplicar DPI").clicked() {
            self.send(Action::SetDpi, &d.key, self.dpi_draft);
            self.drafts_for = None;
        }
        ui.add_space(10.0);
        ui.strong("Taxa de polling");
        if let Some(rr) = &d.report_rate {
            if rr.supported_hz.is_empty() {
                ui.label(format!("{} Hz", rr.current_hz));
            } else {
                egui::ComboBox::from_id_salt("poll_combo")
                    .selected_text(format!("{} Hz", self.poll_draft))
                    .show_ui(ui, |ui| {
                        for v in &rr.supported_hz {
                            ui.selectable_value(&mut self.poll_draft, *v, format!("{v} Hz"));
                        }
                    });
                if ui.button("Aplicar polling").clicked() {
                    self.send(Action::SetReportRate, &d.key, self.poll_draft as u32);
                    self.drafts_for = None;
                }
            }
        } else {
            ui.weak("n/d neste dispositivo");
        }
        ui.add_space(10.0);
        ui.weak(
            "O sensor aplica na hora; o perfil onboard do mouse pode sobrescrever o valor ativo.",
        );
    }

    fn render_macros(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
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
            && self.loaded_record_name.as_deref() != Some(rec.name.as_str()) {
                self.macro_name = rec.name.clone();
                self.loaded_record_name = Some(rec.name.clone());
            }

        ui.strong("Macro");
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
                    && let Some((path, _)) = self.record_device.and_then(|i| devices.get(i)) {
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
                ui.label(format!("{} evento(s):", rec.events.len()));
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
                ui.label(format!("{} ({} eventos)", m.name, m.events.len()));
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

        ui.add_space(12.0);
        ui.separator();
        ui.strong("Remapear botão");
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
                && let Some((_, name)) = self.remap_device.and_then(|i| devices.get(i)) {
                    self.config.remaps.push(RemapRule {
                        device_name: name.clone(),
                        button: self.remap_button,
                        key: self.remap_key,
                    });
                    self.config.save();
                }
            if remapping.is_none() {
                if ui.button("Ativar remapeamento").clicked()
                    && let Some((path, name)) = self.remap_device.and_then(|i| devices.get(i)) {
                        let rules: Vec<(u16, u16)> = self
                            .config
                            .remaps
                            .iter()
                            .filter(|r| &r.device_name == name)
                            .map(|r| (r.button, r.key))
                            .collect();
                        if rules.is_empty() {
                            // sem regras salvas, arma a escolhida agora
                            let _ = self.macro_tx.send(MacroCmd::ArmRemap(
                                path.clone(),
                                vec![(self.remap_button, self.remap_key)],
                            ));
                        } else {
                            let _ = self.macro_tx.send(MacroCmd::ArmRemap(path.clone(), rules));
                        }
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
                ui.small(format!(
                    "{}: {} → {}",
                    r.device_name,
                    code_label(&buttons, r.button),
                    code_label(&keys, r.key)
                ));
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
            ui.add_space(6.0);
            ui.weak(msg);
        }
        let _ = d;
    }

    fn render_audio(&mut self, ui: &mut egui::Ui, d: &DeviceView) {
        ui.strong("Sidetone (retorno do próprio microfone)");
        if d.sidetone.is_some() {
            let r = ui.add(egui::Slider::new(&mut self.side_draft, 0..=100).suffix("%"));
            if r.drag_stopped() {
                self.send(Action::SetSidetone, &d.key, self.side_draft as u32);
                self.drafts_for = None;
            }
        } else {
            ui.weak("n/d neste dispositivo");
        }
        ui.add_space(10.0);
        ui.strong("Saída de áudio (PipeWire)");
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
        ui.strong("Microfone");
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
    }
}

impl eframe::App for HidraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(300));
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
            && self.drafts_for.as_ref() != Some(&v.key) {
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
                    ui.label("Nenhum dispositivo HID++ encontrado. Conecte um periférico e clique em Atualizar.");
                });
                return;
            };
            ui.add_space(4.0);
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
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                Tab::Status => self.render_status(ui, &d),
                Tab::Mouse => self.render_mouse(ui, &d),
                Tab::Macros => self.render_macros(ui, &d),
                Tab::Audio => self.render_audio(ui, &d),
            });
        });
    }
}
