// Varredura e sessões HID++ num thread próprio; a GUI só lê o retrato compartilhado.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::hidpp::{BatteryInfo, DEVICE_INDEX_DIRECT, DpiInfo, Hidpp, ReportRateInfo, Session};

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct DeviceKey {
    pub path: String,
    pub index: u8,
}

impl DeviceKey {
    pub fn short(&self) -> String {
        let node = self.path.rsplit('/').next().unwrap_or(&self.path);
        format!("{node}:{}", self.index)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DeviceKind {
    #[default]
    Other,
    Mouse,
    Headset,
    Keyboard,
    Receiver,
}

impl DeviceKind {
    pub fn label(self) -> &'static str {
        match self {
            DeviceKind::Mouse => "Mouse",
            DeviceKind::Headset => "Headset",
            DeviceKind::Keyboard => "Teclado",
            DeviceKind::Receiver => "Receptor",
            DeviceKind::Other => "Outro",
        }
    }
}

#[derive(Clone, Default)]
pub struct DeviceView {
    pub key: DeviceKey,
    pub name: String,
    pub kind: DeviceKind,
    pub protocol: String,
    pub firmware: Option<String>,
    pub features: Vec<(u16, String)>,
    pub battery: Option<BatteryInfo>,
    pub dpi: Option<DpiInfo>,
    pub report_rate: Option<ReportRateInfo>,
    pub sidetone: Option<u8>,
    pub buttons: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Refresh,
    RefreshBattery,
    SetDpi,
    SetReportRate,
    SetSidetone,
}

pub struct Job {
    pub action: Action,
    pub key: Option<DeviceKey>,
    pub value: u32,
}

#[derive(Clone, Default)]
pub struct Shared {
    pub devices: Vec<DeviceView>,
    pub status: String,
    pub scanning: bool,
}

pub struct Worker {
    shared: Arc<Mutex<Shared>>,
    sessions: HashMap<DeviceKey, Session>,
}

fn read_uevent(sysdir: &Path) -> (u16, String) {
    let uevent = std::fs::read_to_string(sysdir.join("device/uevent")).unwrap_or_default();
    let mut vid = 0u16;
    let mut name = String::new();
    for line in uevent.lines() {
        if let Some(id) = line.strip_prefix("HID_ID=") {
            let parts: Vec<&str> = id.split(':').collect();
            if parts.len() == 3 {
                vid = u16::from_str_radix(parts[1].trim_start_matches("0000"), 16).unwrap_or(0);
            }
        }
        if let Some(n) = line.strip_prefix("HID_NAME=") {
            name = n.trim().to_string();
        }
    }
    (vid, name)
}

impl Worker {
    pub fn new(shared: Arc<Mutex<Shared>>) -> Self {
        Self {
            shared,
            sessions: HashMap::new(),
        }
    }

    fn scan(&mut self) {
        self.sessions.clear();
        let mut views = Vec::new();
        let mut nodes = Vec::new();
        if let Ok(rd) = std::fs::read_dir("/sys/class/hidraw") {
            for e in rd.flatten() {
                let sys = e.path();
                let sysname = e.file_name().to_string_lossy().into_owned();
                let (vid, name) = read_uevent(&sys);
                if vid == 0x046D {
                    nodes.push((sysname, name));
                }
            }
        }
        nodes.sort();

        for (sysname, hid_name) in nodes {
            let dev_path = format!("/dev/{sysname}");
            let is_receiver = hid_name.to_lowercase().contains("receiver");

            // O receptor pode ser HID++ 1.0 no índice 0xff; os dispositivos
            // pareados é que falam HID++ 2.0, então sonda os índices 1..6 também.
            let mut indexes: Vec<u8> = vec![DEVICE_INDEX_DIRECT];
            if is_receiver {
                indexes.extend(1..=6u8);
            }
            for index in indexes {
                let Ok(h) = Hidpp::open(Path::new(&dev_path), index) else {
                    continue;
                };
                let mut probe = h;
                if probe.ping().is_err() {
                    continue;
                }
                let key = DeviceKey {
                    path: dev_path.clone(),
                    index,
                };
                let mut session = Session::new(probe);
                session.discover_known();
                views.push(build_view(
                    &mut session,
                    key.clone(),
                    if index == DEVICE_INDEX_DIRECT {
                        &hid_name
                    } else {
                        "Dispositivo sem fio"
                    },
                    is_receiver,
                ));
                self.sessions.insert(key, session);
            }
        }

        let mut shared = self.shared.lock().unwrap();
        // O ADC/sidetone do headset às vezes para de responder (link sem fio
        // ocupado): mantém a última leitura boa em vez de apagar o dado.
        for v in &mut views {
            if let Some(antigo) = shared.devices.iter().find(|d| d.key == v.key) {
                if v.battery.is_none() {
                    v.battery = antigo.battery.clone();
                }
                if v.sidetone.is_none() {
                    v.sidetone = antigo.sidetone;
                }
                if v.dpi.is_none() {
                    v.dpi = antigo.dpi.clone();
                }
                if v.report_rate.is_none() {
                    v.report_rate = antigo.report_rate.clone();
                }
            }
        }
        shared.devices = views;
        shared.scanning = false;
        shared.status = match shared.devices.len() {
            0 => "nenhum dispositivo HID++".to_string(),
            1 => "1 dispositivo HID++ encontrado".to_string(),
            n => format!("{n} dispositivos HID++ encontrados"),
        };
    }

    fn refresh_battery(&mut self) {
        let mut updates = Vec::new();
        for (key, session) in self.sessions.iter_mut() {
            updates.push((key.clone(), session.battery()));
        }
        let mut shared = self.shared.lock().unwrap();
        for (key, battery) in updates {
            if let Some(d) = shared.devices.iter_mut().find(|d| d.key == key) {
                // leitura falha não apaga a última boa
                if battery.is_some() {
                    d.battery = battery;
                }
            }
        }
    }

    fn apply(&mut self, job: Job) {
        let Some(key) = job.key else { return };
        let Some(session) = self.sessions.get_mut(&key) else {
            return;
        };
        let result = match job.action {
            Action::SetDpi => session.set_dpi(job.value),
            Action::SetReportRate => session.set_report_rate(job.value as u16),
            Action::SetSidetone => session.set_sidetone(job.value as u8),
            _ => Ok(()),
        };
        let msg = match (&result, job.action) {
            (Ok(()), Action::SetDpi) => format!("DPI aplicado: {}", job.value),
            (Ok(()), Action::SetReportRate) => format!("polling aplicado: {} Hz", job.value),
            (Ok(()), Action::SetSidetone) => format!("sidetone aplicado: {}", job.value),
            (Ok(()), _) => "aplicado".to_string(),
            (Err(e), _) => format!("{}: falhou: {e}", session.hidpp.path.display()),
        };
        let mut shared = self.shared.lock().unwrap();
        shared.status = msg;
        // O firmware aceita a escrita mas costuma devolver leituras velhas na
        // mesma conexão; o retrato mostra o valor que foi aceito.
        if result.is_ok()
            && let Some(d) = shared.devices.iter_mut().find(|d| d.key == key)
        {
            match job.action {
                Action::SetDpi => {
                    if let Some(dpi) = &mut d.dpi {
                        dpi.current = job.value;
                    }
                }
                Action::SetReportRate => {
                    if let Some(rr) = &mut d.report_rate {
                        rr.current_hz = job.value as u16;
                    }
                }
                Action::SetSidetone => d.sidetone = Some(job.value as u8),
                _ => {}
            }
        }
    }
}

fn build_view(
    session: &mut Session,
    key: DeviceKey,
    fallback_name: &str,
    is_receiver: bool,
) -> DeviceView {
    let name = session
        .device_name()
        .or_else(|| (!fallback_name.is_empty()).then(|| fallback_name.to_string()))
        .unwrap_or_else(|| format!("HID++ {}", key.short()));
    let battery = session.battery();
    let dpi = session.dpi();
    let report_rate = session.report_rate();
    let sidetone = session.sidetone();
    let buttons = session.control_count();
    let kind = if session.has(crate::hidpp::FID_SIDETONE) {
        DeviceKind::Headset
    } else if session.has(crate::hidpp::FID_ADJUSTABLE_DPI) {
        DeviceKind::Mouse
    } else if is_receiver && key.index == DEVICE_INDEX_DIRECT {
        DeviceKind::Receiver
    } else if session.has(crate::hidpp::FID_REPROG_CONTROLS_V4) {
        DeviceKind::Keyboard
    } else {
        DeviceKind::Other
    };
    let (maj, min) = session.protocol;
    DeviceView {
        key,
        name,
        kind,
        protocol: format!("{maj}.{min}"),
        firmware: session.firmware(),
        features: session.feature_list(),
        battery,
        dpi,
        report_rate,
        sidetone,
        buttons,
    }
}

// Executa um comando e devolve o status resultante.
pub fn run_job(worker: &mut Worker, job: Job) -> String {
    match job.action {
        Action::Refresh => {
            worker.shared.lock().unwrap().scanning = true;
            worker.scan();
        }
        Action::RefreshBattery => worker.refresh_battery(),
        _ => worker.apply(job),
    }
    worker.shared.lock().unwrap().status.clone()
}

pub fn spawn(rx: Receiver<Job>, shared: Arc<Mutex<Shared>>) {
    std::thread::Builder::new()
        .name("hid-worker".into())
        .spawn(move || {
            let mut worker = Worker::new(shared);
            // primeira varredura já na subida
            run_job(
                &mut worker,
                Job {
                    action: Action::Refresh,
                    key: None,
                    value: 0,
                },
            );
            let mut last_battery = Instant::now();
            loop {
                match rx.recv_timeout(Duration::from_secs(30)) {
                    Ok(job) => match job.action {
                        Action::Refresh => {
                            run_job(&mut worker, job);
                            last_battery = Instant::now();
                        }
                        _ => {
                            run_job(&mut worker, job);
                        }
                    },
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        // re-leitura periódica de bateria sem reescanear
                        if last_battery.elapsed() >= Duration::from_secs(30) {
                            run_job(
                                &mut worker,
                                Job {
                                    action: Action::RefreshBattery,
                                    key: None,
                                    value: 0,
                                },
                            );
                            last_battery = Instant::now();
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        })
        .expect("thread do worker HID");
}

// Modo headless para conferir no terminal: `hidra --probe`.
pub fn probe() {
    let shared = Arc::new(Mutex::new(Shared::default()));
    let mut worker = Worker::new(shared);
    worker.scan();
    let debug = std::env::var_os("HIDRA_DEBUG").is_some();
    if debug {
        for session in worker.sessions.values_mut() {
            eprintln!("== {} ==", session.hidpp.path.display());
            session.debug_dump();
        }
    }
    for d in worker.shared.lock().unwrap().devices.clone() {
        println!(
            "{} [{}] {}  HID++ {}  fw {}  {}:{}",
            d.name,
            d.kind.label(),
            d.key.short(),
            d.protocol,
            d.firmware.unwrap_or_else(|| "-".into()),
            d.key.path,
            d.key.index
        );
        if let Some(b) = &d.battery {
            println!(
                "  bateria: {} {} {}",
                b.percent
                    .map(|p| format!("{p}%"))
                    .unwrap_or_else(|| "-".into()),
                b.millivolts.map(|v| format!("{v} mV")).unwrap_or_default(),
                b.status
            );
        }
        if let Some(dpi) = &d.dpi {
            println!(
                "  dpi: {} (padrão: {}) faixa {}..{} passo {} (suportados: {:?}) sensores: {}",
                dpi.current, dpi.default, dpi.min, dpi.max, dpi.step, dpi.supported, dpi.sensors
            );
        }
        if let Some(rr) = &d.report_rate {
            println!(
                "  polling: {} Hz (suportados: {:?})",
                rr.current_hz, rr.supported_hz
            );
        }
        if let Some(s) = d.sidetone {
            println!("  sidetone: {s}");
        }
        println!(
            "  features: {}",
            d.features
                .iter()
                .map(|(id, n)| format!("{n}(0x{id:04X})"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}
