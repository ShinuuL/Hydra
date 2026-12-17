// Gravação e reprodução de macros e remapeamento de botões, via evdev/uinput.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, Device, EventType, InputEvent, KeyCode, RelativeAxisCode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroEvent {
    pub code: u16,
    pub value: i32,
    pub delay_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroDef {
    pub name: String,
    pub events: Vec<MacroEvent>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct RemapRule {
    pub device_name: String,
    pub button: u16,
    pub key: u16,
}

pub enum MacroCmd {
    ListDevices,
    StartRecord(PathBuf),
    Play(MacroDef),
    ArmRemap(PathBuf, Vec<(u16, u16)>),
    Stop,
}

pub struct MacroState {
    pub devices: Vec<(PathBuf, String)>,
    pub recording: Option<String>,
    pub last_recorded: Option<MacroDef>,
    pub remapping: Option<String>,
    pub message: String,
    pub stop_flag: Arc<AtomicBool>,
}

impl Default for MacroState {
    fn default() -> Self {
        Self {
            devices: Vec::new(),
            recording: None,
            last_recorded: None,
            remapping: None,
            message: String::new(),
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn list_input_devices() -> Vec<(PathBuf, String)> {
    let mut list: Vec<(PathBuf, String)> = evdev::enumerate()
        .filter_map(|(path, dev)| {
            let has_keys = dev
                .supported_keys()
                .map(|k| k.iter().next().is_some())
                .unwrap_or(false);
            let name = dev.name().unwrap_or("(sem nome)").to_string();
            has_keys.then_some((path, name))
        })
        .collect();
    list.sort_by(|a, b| a.1.cmp(&b.1));
    list
}

fn set_message(state: &Arc<Mutex<MacroState>>, msg: impl Into<String>) {
    state.lock().unwrap().message = msg.into();
}

pub fn spawn(rx: Receiver<MacroCmd>, state: Arc<Mutex<MacroState>>) {
    std::thread::Builder::new()
        .name("macro-engine".into())
        .spawn(move || {
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    MacroCmd::ListDevices => {
                        let list = list_input_devices();
                        state.lock().unwrap().devices = list;
                    }
                    MacroCmd::StartRecord(path) => record(&state, &path),
                    MacroCmd::Play(m) => play(&state, &m),
                    MacroCmd::ArmRemap(path, map) => remap(&state, &path, &map),
                    MacroCmd::Stop => {
                        state
                            .lock()
                            .unwrap()
                            .stop_flag
                            .store(true, Ordering::SeqCst);
                    }
                }
            }
        })
        .expect("thread da engine de macros");
}

fn record(state: &Arc<Mutex<MacroState>>, path: &Path) {
    let mut dev = match Device::open(path) {
        Ok(d) => d,
        Err(e) => return set_message(state, format!("não abriu {}: {e}", path.display())),
    };
    if let Err(e) = dev.set_nonblocking(true) {
        return set_message(state, format!("não configurou o dispositivo: {e}"));
    }
    let dev_name = dev.name().unwrap_or("?").to_string();
    {
        let mut s = state.lock().unwrap();
        s.stop_flag.store(false, Ordering::SeqCst);
        s.recording = Some(dev_name.clone());
        s.message = format!("gravando de {dev_name} — clique em Parar");
    }
    let mut events = Vec::new();
    let mut last = Instant::now();
    loop {
        if state.lock().unwrap().stop_flag.load(Ordering::SeqCst) {
            break;
        }
        match dev.fetch_events() {
            Ok(iter) => {
                for ev in iter {
                    if ev.event_type() == EventType::KEY {
                        let now = Instant::now();
                        let delay = now.duration_since(last).as_millis() as u64;
                        last = now;
                        events.push(MacroEvent {
                            code: ev.code(),
                            value: ev.value(),
                            delay_ms: delay,
                        });
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => {
                set_message(state, format!("leitura falhou: {e}"));
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut s = state.lock().unwrap();
    s.recording = None;
    if events.is_empty() {
        s.message = "macro vazia (nenhuma tecla capturada)".to_string();
    } else {
        let n = events.len();
        s.last_recorded = Some(MacroDef {
            name: format!("macro {secs}"),
            events,
        });
        s.message = format!("{n} evento(s) gravados de {dev_name}");
    }
}

fn keys_of(events: &[MacroEvent]) -> AttributeSet<KeyCode> {
    let mut keys = AttributeSet::<KeyCode>::new();
    for e in events {
        keys.insert(KeyCode::new(e.code));
    }
    keys
}

fn play(state: &Arc<Mutex<MacroState>>, m: &MacroDef) {
    if m.events.is_empty() {
        return set_message(state, "macro vazia");
    }
    let keys = keys_of(&m.events);
    let built = VirtualDevice::builder()
        .and_then(|b| b.name("Hidra macro").with_keys(&keys))
        .and_then(|b| b.build());
    let mut virt = match built {
        Ok(v) => v,
        Err(e) => return set_message(state, format!("uinput indisponível: {e}")),
    };
    {
        let mut s = state.lock().unwrap();
        s.stop_flag.store(false, Ordering::SeqCst);
        s.message = format!("tocando {}", m.name);
    }
    for e in &m.events {
        if state.lock().unwrap().stop_flag.load(Ordering::SeqCst) {
            break;
        }
        std::thread::sleep(Duration::from_millis(e.delay_ms.min(10_000)));
        if let Err(e) = virt.emit(&[InputEvent::new(EventType::KEY.0, e.code, e.value)]) {
            return set_message(state, format!("falha ao injetar: {e}"));
        }
    }
    // solta tudo o que ficou pressionado
    let mut released = Vec::new();
    for e in m.events.iter().filter(|e| e.value == 1) {
        released.push(InputEvent::new(EventType::KEY.0, e.code, 0));
    }
    let _ = virt.emit(&released);
    set_message(state, format!("{} terminou", m.name));
}

fn remap(state: &Arc<Mutex<MacroState>>, path: &Path, map: &[(u16, u16)]) {
    let mut dev = match Device::open(path) {
        Ok(d) => d,
        Err(e) => return set_message(state, format!("não abriu {}: {e}", path.display())),
    };
    let dev_name = dev.name().unwrap_or("?").to_string();
    if let Err(e) = dev.grab() {
        return set_message(state, format!("não conseguiu exclusividade: {e}"));
    }
    if let Err(e) = dev.set_nonblocking(true) {
        return set_message(state, format!("não configurou o dispositivo: {e}"));
    }
    let keys = dev
        .supported_keys()
        .map(|k| k.iter().collect::<AttributeSet<KeyCode>>())
        .unwrap_or_default();
    let rel = dev
        .supported_relative_axes()
        .map(|r| r.iter().collect::<AttributeSet<RelativeAxisCode>>());
    let mut builder =
        match VirtualDevice::builder().and_then(|b| b.name("Hidra remap").with_keys(&keys)) {
            Ok(b) => b,
            Err(e) => return set_message(state, format!("uinput indisponível: {e}")),
        };
    if let Some(rel) = &rel {
        builder = match builder.with_relative_axes(rel) {
            Ok(b) => b,
            Err(e) => return set_message(state, format!("eixos não aceitos: {e}")),
        };
    }
    let mut virt = match builder.build() {
        Ok(v) => v,
        Err(e) => return set_message(state, format!("uinput indisponível: {e}")),
    };
    {
        let mut s = state.lock().unwrap();
        s.stop_flag.store(false, Ordering::SeqCst);
        s.remapping = Some(dev_name.clone());
        s.message = format!("remapeando {dev_name} (Parar devolve o controle)");
    }
    loop {
        if state.lock().unwrap().stop_flag.load(Ordering::SeqCst) {
            break;
        }
        match dev.fetch_events() {
            Ok(iter) => {
                for ev in iter {
                    if ev.event_type() == EventType::SYNCHRONIZATION {
                        continue; // o emit gera o SYN
                    }
                    if ev.event_type() == EventType::KEY
                        && let Some(target) =
                            map.iter().find(|(b, _)| *b == ev.code()).map(|(_, k)| *k)
                        {
                            if ev.value() != 2
                                && let Err(e) = virt.emit(&[InputEvent::new(
                                    EventType::KEY.0,
                                    target,
                                    ev.value(),
                                )]) {
                                    set_message(state, format!("injeção falhou: {e}"));
                                }
                            continue;
                        }
                    let _ = virt.emit(&[ev]);
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => {
                set_message(state, format!("dispositivo sumiu: {e}"));
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = dev.ungrab();
    let mut s = state.lock().unwrap();
    s.remapping = None;
    s.message = format!("remapeamento de {dev_name} encerrado");
}
