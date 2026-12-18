// Protocolo HID++ 2.0 sobre hidraw, sem dependências além de libc.
//
// Um pedido vai num relatório curto (0x10, 7 bytes) ou longo (0x11, 20 bytes):
//   [report_id, device_index, feature_index, (function << 4) | software_id, params...]
// A resposta volta com o mesmo software_id. Erro vem com feature_index 0xff e o
// código de erro no primeiro parâmetro.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const SW_ID: u8 = 0x0A;
pub const DEVICE_INDEX_DIRECT: u8 = 0xFF;

pub const FID_ROOT: u16 = 0x0000;
pub const FID_FEATURE_SET: u16 = 0x0001;
pub const FID_DEVICE_FW_VERSION: u16 = 0x0003;
pub const FID_DEVICE_NAME: u16 = 0x0005;
pub const FID_BATTERY_LEVEL_STATUS: u16 = 0x1000;
pub const FID_BATTERY_VOLTAGE: u16 = 0x1001;
pub const FID_UNIFIED_BATTERY: u16 = 0x1004;
pub const FID_REPROG_CONTROLS_V4: u16 = 0x1B04;
pub const FID_ADC_MEASUREMENT: u16 = 0x1F20;
pub const FID_ADJUSTABLE_DPI: u16 = 0x2201;
pub const FID_REPORT_RATE: u16 = 0x8060;
pub const FID_ONBOARD_PROFILES: u16 = 0x8100;
pub const FID_SIDETONE: u16 = 0x8300;

pub const KNOWN_FEATURES: &[(u16, &str)] = &[
    (FID_ROOT, "Root"),
    (FID_FEATURE_SET, "FeatureSet"),
    (FID_DEVICE_FW_VERSION, "DeviceFWVersion"),
    (FID_DEVICE_NAME, "DeviceName"),
    (FID_BATTERY_LEVEL_STATUS, "BatteryLevelStatus"),
    (FID_BATTERY_VOLTAGE, "BatteryVoltage"),
    (FID_UNIFIED_BATTERY, "UnifiedBattery"),
    (FID_REPROG_CONTROLS_V4, "ReprogControlsV4"),
    (FID_ADC_MEASUREMENT, "AdcMeasurement"),
    (FID_ADJUSTABLE_DPI, "AdjustableDpi"),
    (FID_REPORT_RATE, "ReportRate"),
    (FID_ONBOARD_PROFILES, "OnboardProfiles"),
    (FID_SIDETONE, "Sidetone"),
];

pub fn feature_name(id: u16) -> String {
    KNOWN_FEATURES
        .iter()
        .find(|(f, _)| *f == id)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| format!("0x{id:04X}"))
}

#[derive(Debug)]
pub enum HidppError {
    Io(io::Error),
    Timeout,
    Protocol(u8),
}

impl std::fmt::Display for HidppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HidppError::Io(e) => write!(f, "erro de I/O: {e}"),
            HidppError::Timeout => write!(f, "sem resposta do dispositivo"),
            HidppError::Protocol(c) => write!(f, "erro HID++: {}", describe_error(*c)),
        }
    }
}

impl std::error::Error for HidppError {}

impl From<io::Error> for HidppError {
    fn from(e: io::Error) -> Self {
        HidppError::Io(e)
    }
}

pub fn describe_error(code: u8) -> &'static str {
    match code {
        0x01 => "sub-id inválido",
        0x02 => "endereço inválido",
        0x03 => "valor fora do intervalo",
        0x04 => "erro de hardware",
        0x05 => "função inválida",
        0x06 => "feature inexistente",
        0x07 => "parâmetro inválido",
        0x08 => "dispositivo desconectado",
        0x09 => "não suportado",
        _ => "erro desconhecido",
    }
}

pub struct Hidpp {
    file: File,
    pub path: PathBuf,
    pub device_index: u8,
}

impl Hidpp {
    pub fn open(path: &Path, device_index: u8) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)?;
        Ok(Self {
            file,
            path: path.to_path_buf(),
            device_index,
        })
    }

    fn write_report(&mut self, feature: u8, function: u8, params: &[u8]) -> Result<(), HidppError> {
        // HID++ 2.0 usa o relatório longo (0x11, 20 bytes).
        let mut buf = [0u8; 20];
        buf[0] = 0x11;
        buf[1] = self.device_index;
        buf[2] = feature;
        buf[3] = (function << 4) | SW_ID;
        for (i, b) in params.iter().take(16).enumerate() {
            buf[4 + i] = *b;
        }
        self.file.write_all(&buf)?;
        Ok(())
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 32];
        loop {
            match self.file.read(&mut buf) {
                Ok(0) => break,
                Ok(_) => continue,
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
    }

    // Devolve (feature_index, params); feature 0xFF marca uma resposta de erro.
    fn read_response(
        &mut self,
        feature: u8,
        function: u8,
        timeout: Duration,
    ) -> Result<Option<(u8, Vec<u8>)>, HidppError> {
        let fd = self.file.as_raw_fd();
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            let mut pfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let ms = remaining.as_millis().min(i32::MAX as u128) as i32;
            let r = unsafe { libc::poll(&mut pfd, 1, ms) };
            if r == 0 {
                return Ok(None);
            }
            if r < 0 {
                let e = io::Error::last_os_error();
                if e.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(HidppError::Io(e));
            }
            let mut buf = [0u8; 32];
            match self.file.read(&mut buf) {
                Ok(n) => {
                    if n < 4 {
                        continue;
                    }
                    let report_id = buf[0];
                    let dev = buf[1];
                    let feat = buf[2];
                    let func = buf[3];
                    if dev != self.device_index {
                        continue;
                    }
                    if func & 0x0F != SW_ID {
                        continue; // notificação ou resposta de outro cliente
                    }
                    // casa a resposta com o pedido: feature e função ecoadas
                    if feat != 0xFF && (feat != feature || func >> 4 != function) {
                        continue;
                    }
                    let plen = match report_id {
                        0x10 => 3,
                        0x11 => 16,
                        _ => continue,
                    };
                    let end = n.min(4 + plen);
                    return Ok(Some((feat, buf[4..end].to_vec())));
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                Err(e) => return Err(HidppError::Io(e)),
            }
        }
    }

    // Pedido com reenvio: o link sem fio perde pacotes com alguma frequência.
    pub fn request(
        &mut self,
        feature: u8,
        function: u8,
        params: &[u8],
    ) -> Result<Vec<u8>, HidppError> {
        self.request_timeout(feature, function, params, Duration::from_millis(400), 3)
    }

    // Versão rápida para sondagem: uma tentativa só.
    pub fn request_probe(
        &mut self,
        feature: u8,
        function: u8,
        params: &[u8],
    ) -> Result<Vec<u8>, HidppError> {
        self.request_timeout(feature, function, params, Duration::from_millis(200), 1)
    }

    fn request_timeout(
        &mut self,
        feature: u8,
        function: u8,
        params: &[u8],
        timeout: Duration,
        attempts: u8,
    ) -> Result<Vec<u8>, HidppError> {
        let mut last = HidppError::Timeout;
        for _ in 0..attempts {
            self.drain();
            self.write_report(feature, function, params)?;
            match self.read_response(feature, function, timeout)? {
                // feature 0xFF = erro; o código vem no primeiro parâmetro
                Some((0xFF, p)) => return Err(HidppError::Protocol(*p.first().unwrap_or(&0))),
                Some((_, p)) => return Ok(p),
                None => {
                    last = HidppError::Timeout;
                    continue;
                }
            }
        }
        Err(last)
    }

    // Confirma que o índice responde e devolve a versão do protocolo.
    pub fn ping(&mut self) -> Result<(u8, u8), HidppError> {
        self.request_probe(0x00, 0x00, &[0x00, 0x00])?;
        let ver = self.request_probe(0x00, 0x01, &[]).unwrap_or_default();
        let (major, minor) = match ver.as_slice() {
            [v] if *v > 0x0F => (*v >> 4, *v & 0x0F),
            [maj, min, ..] => (*maj, *min),
            _ => (0, 0),
        };
        Ok((major, minor))
    }
}

#[derive(Clone, Debug, Default)]
pub struct BatteryInfo {
    pub percent: Option<u8>,
    pub millivolts: Option<u16>,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct DpiInfo {
    pub sensors: u8,
    pub current: u32,
    pub default: u32,
    pub min: u32,
    pub max: u32,
    pub step: u32,
    pub supported: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct ReportRateInfo {
    pub current_hz: u16,
    pub supported_hz: Vec<u16>,
}

pub struct Session {
    pub hidpp: Hidpp,
    features: HashMap<u16, u8>,
    pub protocol: (u8, u8),
}

impl Session {
    pub fn new(mut hidpp: Hidpp) -> Self {
        let protocol = hidpp.ping().unwrap_or((0, 0));
        Self {
            hidpp,
            features: HashMap::new(),
            protocol,
        }
    }

    pub fn discover(&mut self, ids: &[u16]) {
        for id in ids {
            if self.features.contains_key(id) {
                continue;
            }
            let hi = (*id >> 8) as u8;
            let lo = *id as u8;
            if let Ok(p) = self.hidpp.request_probe(FID_ROOT as u8, 0x00, &[hi, lo])
                && let Some(&idx) = p.first()
                && idx != 0
            {
                self.features.insert(*id, idx);
            }
        }
    }

    pub fn discover_known(&mut self) {
        let ids: Vec<u16> = KNOWN_FEATURES.iter().map(|(id, _)| *id).collect();
        self.discover(&ids);
    }

    pub fn feature(&mut self, id: u16) -> Option<u8> {
        if let Some(f) = self.features.get(&id) {
            return Some(*f);
        }
        let hi = (id >> 8) as u8;
        let lo = id as u8;
        let p = self.hidpp.request(FID_ROOT as u8, 0x00, &[hi, lo]).ok()?;
        let idx = *p.first()?;
        if idx == 0 {
            None
        } else {
            self.features.insert(id, idx);
            Some(idx)
        }
    }

    pub fn has(&mut self, id: u16) -> bool {
        self.feature(id).is_some()
    }

    pub fn feature_list(&self) -> Vec<(u16, String)> {
        let mut list: Vec<(u16, String)> = self
            .features
            .keys()
            .map(|id| (*id, feature_name(*id)))
            .collect();
        list.sort();
        list
    }

    pub fn device_name(&mut self) -> Option<String> {
        let f = self.feature(FID_DEVICE_NAME)?;
        let mut out = Vec::new();
        let mut offset = 0u8;
        // o parâmetro é o deslocamento em bytes; cada resposta traz 16 bytes
        while out.len() < 128 {
            let p = match self.hidpp.request(f, 0x01, &[offset]) {
                Ok(p) => p,
                Err(_) => break,
            };
            if p.is_empty() || p.iter().all(|b| *b == 0) {
                break;
            }
            let full = p.len() >= 16;
            out.extend_from_slice(&p);
            if !full {
                break;
            }
            offset = offset.saturating_add(16);
        }
        let name: String = out
            .iter()
            .copied()
            .take_while(|b| *b != 0)
            .map(|b| b as char)
            .collect();
        let name = name.trim().to_string();
        if name.is_empty() { None } else { Some(name) }
    }

    pub fn firmware(&mut self) -> Option<String> {
        let f = self.feature(FID_DEVICE_FW_VERSION)?;
        let n = *self.hidpp.request(f, 0x00, &[]).ok()?.first()?;
        for e in 0..n {
            if let Ok(p) = self.hidpp.request(f, 0x01, &[e])
                && p.len() >= 3
                && p[0] == 0
            {
                return Some(format!("{}.{}", p[1], p[2]));
            }
        }
        None
    }

    pub fn battery(&mut self) -> Option<BatteryInfo> {
        if let Some(f) = self.feature(FID_UNIFIED_BATTERY)
            && let Ok(p) = self.hidpp.request(f, 0x01, &[])
            && !p.is_empty()
        {
            let percent = p[0].min(100);
            let charging = p.get(2).map(|s| s & 0x03).unwrap_or(0);
            let status = match charging {
                0 => "descarregando",
                1 => "carregando",
                2 => "carregando (lento)",
                3 => "carregado",
                _ => "?",
            };
            return Some(BatteryInfo {
                percent: Some(percent),
                millivolts: None,
                status: status.to_string(),
            });
        }
        if let Some(f) = self.feature(FID_BATTERY_LEVEL_STATUS)
            && let Ok(p) = self.hidpp.request(f, 0x00, &[])
            && !p.is_empty()
        {
            let percent = p[0].min(100);
            // p[1] = próximo nível; p[2] = estado (bits 0-2) + fonte externa (0x80)
            let status = match p.get(2).map(|s| s & 0x07) {
                Some(0) => "descarregando".to_string(),
                Some(1) => "carregando".to_string(),
                Some(2) => "carga completa".to_string(),
                Some(3) => "erro de carga".to_string(),
                _ => String::new(),
            };
            return Some(BatteryInfo {
                percent: Some(percent),
                millivolts: None,
                status,
            });
        }
        if let Some(f) = self.feature(FID_BATTERY_VOLTAGE)
            && let Ok(p) = self.hidpp.request(f, 0x00, &[])
            && p.len() >= 2
        {
            let mv = u16::from_be_bytes([p[0], p[1]]);
            if mv > 0 {
                return Some(BatteryInfo {
                    percent: None,
                    millivolts: Some(mv),
                    status: "voltagem".to_string(),
                });
            }
        }
        if let Some(f) = self.feature(FID_ADC_MEASUREMENT) {
            // fn 0 = medição (valor big-endian + unidade); 0x01 = mV.
            // request (400 ms, 3 tentativas): a medição pode demorar no link
            // sem fio, e o request_probe de uma tentativa falhava intermitente.
            for cid in 0u8..=3 {
                if let Ok(p) = self.hidpp.request(f, 0x00, &[cid])
                    && p.len() >= 2
                {
                    let mv = u16::from_be_bytes([p[0], p[1]]);
                    if (2500..=5000).contains(&mv) {
                        return Some(BatteryInfo {
                            percent: None,
                            millivolts: Some(mv),
                            status: format!("ADC (cid {cid})"),
                        });
                    }
                }
            }
        }
        None
    }

    pub fn dpi(&mut self) -> Option<DpiInfo> {
        let f = self.feature(FID_ADJUSTABLE_DPI)?;
        let sensors = self
            .hidpp
            .request(f, 0x00, &[])
            .ok()
            .and_then(|p| p.first().copied())
            .unwrap_or(0);
        if sensors == 0 {
            return None;
        }
        let mut info = DpiInfo {
            sensors,
            min: u32::MAX,
            ..Default::default()
        };
        if let Ok(list) = self.hidpp.request(f, 0x01, &[0]) {
            // p[0] = eco do sensor; depois pares u16: DPI ou 0xE0xx+passo
            let mut i = 1;
            while i + 1 < list.len() {
                let v = u16::from_be_bytes([list[i], list[i + 1]]);
                if v == 0 {
                    break;
                }
                if v > 0xE000 {
                    info.step = (v - 0xE000) as u32;
                } else {
                    info.supported.push(v as u32);
                    info.min = info.min.min(v as u32);
                    info.max = info.max.max(v as u32);
                }
                i += 2;
            }
        }
        if info.min == u32::MAX {
            info.min = 0;
        }
        if let Ok(p) = self.hidpp.request(f, 0x02, &[0])
            && p.len() >= 5
        {
            info.current = u16::from_be_bytes([p[1], p[2]]) as u32;
            info.default = u16::from_be_bytes([p[3], p[4]]) as u32;
        }
        Some(info)
    }

    pub fn set_dpi(&mut self, dpi: u32) -> Result<(), HidppError> {
        let f = self
            .feature(FID_ADJUSTABLE_DPI)
            .ok_or(HidppError::Protocol(0x06))?;
        let d = dpi.min(0xFFFF) as u16;
        let p = self.hidpp.request(f, 0x03, &[0, (d >> 8) as u8, d as u8])?;
        // versões novas ecoam o valor aplicado; versão 0 não ecoa
        let echoed = p.get(1..3).map(|s| u16::from_be_bytes([s[0], s[1]]));
        if let Some(e) = echoed
            && e != 0
            && e != d
        {
            return Err(HidppError::Protocol(0x03));
        }
        Ok(())
    }

    pub fn report_rate(&mut self) -> Option<ReportRateInfo> {
        let f = self.feature(FID_REPORT_RATE)?;
        let mut info = ReportRateInfo::default();
        if let Ok(p) = self.hidpp.request(f, 0x00, &[]) {
            // máscara observada: bit i ligado = taxa (i+1)*125 Hz
            let mask = p.first().copied().unwrap_or(0);
            for bit in 0..8u8 {
                if mask & (1 << bit) != 0 {
                    info.supported_hz.push(((bit as u16) + 1) * 125);
                }
            }
            info.supported_hz.sort_unstable_by(|a, b| b.cmp(a));
        }
        let ms = self
            .hidpp
            .request(f, 0x01, &[0])
            .ok()
            .and_then(|p| p.first().copied())?;
        if ms > 0 {
            info.current_hz = (1000 / ms as u32) as u16;
        }
        Some(info)
    }

    pub fn set_report_rate(&mut self, hz: u16) -> Result<(), HidppError> {
        let f = self
            .feature(FID_REPORT_RATE)
            .ok_or(HidppError::Protocol(0x06))?;
        if hz == 0 {
            return Err(HidppError::Protocol(0x07));
        }
        let ms = (1000 / hz as u32).clamp(1, 255) as u8;
        self.hidpp.request(f, 0x02, &[ms]).map(|_| ())
    }

    pub fn sidetone(&mut self) -> Option<u8> {
        let f = self.feature(FID_SIDETONE)?;
        self.hidpp
            .request(f, 0x00, &[])
            .ok()
            .and_then(|p| p.first().copied())
    }

    pub fn set_sidetone(&mut self, level: u8) -> Result<(), HidppError> {
        let f = self
            .feature(FID_SIDETONE)
            .ok_or(HidppError::Protocol(0x06))?;
        self.hidpp.request(f, 0x01, &[level]).map(|_| ())
    }

    pub fn control_count(&mut self) -> Option<u8> {
        let f = self.feature(FID_REPROG_CONTROLS_V4)?;
        self.hidpp
            .request(f, 0x00, &[])
            .ok()
            .and_then(|p| p.first().copied())
    }

    // Diagnóstico cru para calibrar o protocolo no hardware real.
    pub fn debug_dump(&mut self) {
        let probes: &[(u16, u8, &[u8])] = &[
            (FID_BATTERY_LEVEL_STATUS, 0, &[]),
            (FID_BATTERY_VOLTAGE, 0, &[]),
            (FID_UNIFIED_BATTERY, 0, &[]),
            (FID_UNIFIED_BATTERY, 1, &[]),
            (FID_ADC_MEASUREMENT, 0, &[0]),
            (FID_ADJUSTABLE_DPI, 0, &[]),
            (FID_ADJUSTABLE_DPI, 1, &[0]),
            (FID_ADJUSTABLE_DPI, 2, &[0]),
            (FID_REPORT_RATE, 0, &[]),
            (FID_REPORT_RATE, 1, &[]),
            (FID_SIDETONE, 0, &[]),
            (FID_REPROG_CONTROLS_V4, 0, &[]),
            (FID_REPROG_CONTROLS_V4, 1, &[0]),
        ];
        for (fid, func, params) in probes {
            if let Some(f) = self.feature(*fid) {
                match self.hidpp.request_probe(f, *func, params) {
                    Ok(p) => eprintln!("{fid:04x} fn{func} {params:02x?} -> {p:02x?}"),
                    Err(e) => eprintln!("{fid:04x} fn{func} {params:02x?} -> err {e}"),
                }
            }
        }
    }
}
