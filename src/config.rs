// Configuração persistida em ~/.config/hidra/config.toml.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::macros::{MacroDef, RemapRule};

// Equalizador: 10 bandas (frequências fixas em audio::EQ_FREQS), ganho em dB,
// e um high-pass de frequência ajustável (0 = desligado).
#[derive(Clone, Serialize, Deserialize)]
pub struct EqConfig {
    #[serde(default)]
    pub ativo: bool,
    #[serde(default = "eq_bandas_padrao")]
    pub bandas: Vec<f32>,
    #[serde(default)]
    pub high_pass: f32,
    // Saída que estava em uso antes de ligar o EQ (para restaurar ao desligar).
    #[serde(default)]
    pub saida_anterior: Option<String>,
}

fn eq_bandas_padrao() -> Vec<f32> {
    vec![0.0; 10]
}

impl Default for EqConfig {
    fn default() -> Self {
        Self {
            ativo: false,
            bandas: eq_bandas_padrao(),
            high_pass: 0.0,
            saida_anterior: None,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub selected_device: Option<String>,
    #[serde(default)]
    pub macros: Vec<MacroDef>,
    #[serde(default)]
    pub remaps: Vec<RemapRule>,
    #[serde(default)]
    pub eq: EqConfig,
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    base.join("hidra").join("config.toml")
}

impl Config {
    pub fn load() -> Self {
        std::fs::read_to_string(config_path())
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = toml::to_string_pretty(self) {
            let _ = std::fs::write(path, s);
        }
    }
}
