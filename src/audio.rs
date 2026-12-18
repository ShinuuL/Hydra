// Volume, mute e equalizador do PipeWire (wpctl/pactl + filter-chain).

use std::path::PathBuf;
use std::process::Command;

// Bandas do equalizador gráfico, em Hz.
pub const EQ_FREQS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const EQ_SINK: &str = "hidra-eq.sink";

fn wpctl(args: &[&str]) -> Option<String> {
    let out = Command::new("wpctl").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn parse_volume(s: &str) -> Option<(u8, bool)> {
    let rest = s.trim().strip_prefix("Volume:")?;
    let v: f32 = rest.split_whitespace().next()?.parse().ok()?;
    let muted = s.contains("MUTED");
    Some(((v * 100.0).round().clamp(0.0, 100.0) as u8, muted))
}

pub fn sink_volume() -> Option<(u8, bool)> {
    parse_volume(&wpctl(&["get-volume", "@DEFAULT_AUDIO_SINK@"])?)
}

pub fn mic_volume() -> Option<(u8, bool)> {
    parse_volume(&wpctl(&["get-volume", "@DEFAULT_AUDIO_SOURCE@"])?)
}

pub fn set_sink_volume(pct: u8) {
    let _ = wpctl(&[
        "set-volume",
        "@DEFAULT_AUDIO_SINK@",
        &format!("{}%", pct.min(100)),
    ]);
}

pub fn set_sink_mute(mute: bool) {
    let _ = wpctl(&[
        "set-mute",
        "@DEFAULT_AUDIO_SINK@",
        if mute { "1" } else { "0" },
    ]);
}

pub fn set_mic_volume(pct: u8) {
    let _ = wpctl(&[
        "set-volume",
        "@DEFAULT_AUDIO_SOURCE@",
        &format!("{}%", pct.min(100)),
    ]);
}

pub fn set_mic_mute(mute: bool) {
    let _ = wpctl(&[
        "set-mute",
        "@DEFAULT_AUDIO_SOURCE@",
        if mute { "1" } else { "0" },
    ]);
}

fn pactl(args: &[&str]) -> Option<String> {
    let out = Command::new("pactl").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn sink_padrao() -> Option<String> {
    pactl(&["get-default-sink"]).filter(|s| !s.is_empty())
}

pub fn definir_sink_padrao(nome: &str) {
    let _ = pactl(&["set-default-sink", nome]);
}

// ~/.config/pipewire/pipewire.conf.d/50-hidra-eq.conf
fn eq_conf_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    base.join("pipewire")
        .join("pipewire.conf.d")
        .join("50-hidra-eq.conf")
}

pub fn eq_conf_existe() -> bool {
    eq_conf_path().exists()
}

// Gera o filter-chain do equalizador apontando para a saída de áudio real.
pub fn escrever_eq(bandas: &[f32], high_pass: f32, alvo: &str) -> std::io::Result<()> {
    let mut nos = String::new();
    if high_pass > 0.0 {
        nos.push_str(&format!(
            "            {{ type = builtin name = hp label = bq_highpass control = {{ \"Freq\" = {high_pass:.0} \"Q\" = 0.7 }} }}\n"
        ));
    }
    for (i, (freq, ganho)) in EQ_FREQS.iter().zip(bandas.iter()).enumerate() {
        nos.push_str(&format!(
            "            {{ type = builtin name = b{i} label = bq_peaking control = {{ \"Freq\" = {freq} \"Q\" = 1.4 \"Gain\" = {ganho:.1} }} }}\n"
        ));
    }
    let conf = format!(
        "# Gerado pelo Hidra: equalizador da saída de áudio.\n\
         # Apague este arquivo (ou desligue o EQ no Hidra) para remover.\n\
         context.modules = [\n\
         \x20   {{ name = libpipewire-module-filter-chain\n\
         \x20     args = {{\n\
         \x20       node.description = \"Hidra Equalizador\"\n\
         \x20       media.name = \"Hidra Equalizador\"\n\
         \x20       filter.graph = {{\n\
         \x20         nodes = [\n\
         {nos}\
         \x20         ]\n\
         \x20       }}\n\
         \x20       capture.props = {{\n\
         \x20         node.name = \"{EQ_SINK}\"\n\
         \x20         node.description = \"Hidra Equalizador\"\n\
         \x20         media.class = Audio/Sink\n\
         \x20         priority.session = 2000\n\
         \x20         audio.position = [ FL FR ]\n\
         \x20       }}\n\
         \x20       playback.props = {{\n\
         \x20         node.name = \"hidra-eq.out\"\n\
         \x20         node.target = \"{alvo}\"\n\
         \x20         audio.position = [ FL FR ]\n\
         \x20       }}\n\
         \x20     }}\n\
         \x20   }}\n\
         ]\n"
    );
    let path = eq_conf_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, conf)
}

pub fn remover_eq() -> std::io::Result<()> {
    match std::fs::remove_file(eq_conf_path()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

// Reinicia os serviços de áudio do usuário para reler a configuração.
pub fn reiniciar_audio() -> bool {
    Command::new("systemctl")
        .args([
            "--user",
            "restart",
            "pipewire",
            "pipewire-pulse",
            "wireplumber",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_gera_filter_chain_valido() {
        let dir = std::env::temp_dir().join("hidra-eq-teste");
        let _ = std::fs::remove_dir_all(&dir);
        // XDG_CONFIG_HOME só neste teste (é o único que lê ambiente).
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        escrever_eq(
            &[1.0, 0.0, -1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            80.0,
            "saida-teste",
        )
        .unwrap();
        let conf = std::fs::read_to_string(eq_conf_path()).unwrap();
        assert!(conf.contains("libpipewire-module-filter-chain"));
        assert!(conf.contains("hidra-eq.sink"));
        assert!(conf.contains("node.target = \"saida-teste\""));
        assert!(conf.contains("bq_highpass"));
        assert!(conf.contains("bq_peaking"));
    }
}
