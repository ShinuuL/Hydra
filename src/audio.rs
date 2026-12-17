// Volume e mute do PipeWire pelo wpctl (se instalado).

use std::process::Command;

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
