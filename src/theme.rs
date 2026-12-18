// Tema OLED do Hidra: preto puro, superfícies discretas e acento azul.

use std::sync::Arc;

use eframe::egui;

pub const BG: egui::Color32 = egui::Color32::BLACK;
pub const SIDEBAR: egui::Color32 = egui::Color32::from_rgb(0x05, 0x05, 0x05);
pub const SURFACE: egui::Color32 = egui::Color32::from_rgb(0x0C, 0x0C, 0x0C);
pub const SURFACE2: egui::Color32 = egui::Color32::from_rgb(0x12, 0x12, 0x12);
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(0x1E, 0x1E, 0x1E);
pub const TEXT: egui::Color32 = egui::Color32::WHITE;
pub const MUTED: egui::Color32 = egui::Color32::from_rgb(0x9A, 0x9A, 0x9A);
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x00, 0x80, 0xFF);
pub const ACCENT_DIM: egui::Color32 = egui::Color32::from_rgb(0x00, 0x55, 0xAA);
pub const OK: egui::Color32 = egui::Color32::from_rgb(0x30, 0xD1, 0x58);
pub const WARN: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x9F, 0x0A);
pub const DANGER: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x45, 0x3A);

fn widget(
    bg: egui::Color32,
    border: egui::Color32,
    fg: egui::Color32,
) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: bg,
        bg_stroke: egui::Stroke::new(1.0, border),
        fg_stroke: egui::Stroke::new(1.0, fg),
        corner_radius: egui::CornerRadius::same(8),
        expansion: 0.0,
    }
}

pub fn apply(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = SURFACE2;
    v.faint_bg_color = SURFACE;
    v.window_stroke = egui::Stroke::new(1.0, BORDER);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = egui::Stroke::new(1.0, TEXT);
    v.widgets.noninteractive = widget(SURFACE, BORDER, TEXT);
    v.widgets.inactive = widget(SURFACE2, BORDER, TEXT);
    v.widgets.hovered = widget(
        egui::Color32::from_rgb(0x1A, 0x1A, 0x1A),
        egui::Color32::from_rgb(0x33, 0x33, 0x33),
        TEXT,
    );
    v.widgets.active = widget(egui::Color32::from_rgb(0x22, 0x22, 0x22), ACCENT, TEXT);
    v.widgets.open = widget(SURFACE2, BORDER, TEXT);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = v.clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        style.animation_time = 0.2;
        style.text_styles = [
            (
                egui::TextStyle::Heading,
                egui::FontId::new(20.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Body,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Button,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Small,
                egui::FontId::new(11.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Monospace,
                egui::FontId::new(12.5, egui::FontFamily::Monospace),
            ),
        ]
        .into();
    });
    load_fonts(ctx);
}

// Família em negrito de verdade (o egui não tem noção de peso; registramos o
// arquivo Bold como uma família separada e usamos .family() onde precisa).
pub fn familia_forte() -> egui::FontFamily {
    egui::FontFamily::Name("forte".into())
}

pub fn familia_media() -> egui::FontFamily {
    egui::FontFamily::Name("media".into())
}

// Usa as fontes do sistema quando existem; sem elas vale o padrão do egui.
fn load_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let mut carregar = |nome: &str, caminhos: &[&str]| -> bool {
        for path in caminhos {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert(nome.into(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };

    let regular = carregar(
        "hidra-ui",
        &[
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/cantarell/Cantarell-VF.otf",
        ],
    );
    let media = carregar(
        "hidra-ui-media",
        &["/usr/share/fonts/noto/NotoSans-Medium.ttf"],
    );
    let forte = carregar(
        "hidra-ui-forte",
        &["/usr/share/fonts/noto/NotoSans-Bold.ttf"],
    );
    let mono = carregar(
        "hidra-mono",
        &["/usr/share/fonts/noto/NotoSansMono-Regular.ttf"],
    );
    let mono_forte = carregar(
        "hidra-mono-forte",
        &["/usr/share/fonts/noto/NotoSansMono-Bold.ttf"],
    );

    if regular {
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "hidra-ui".into());
    }
    if media {
        fonts.families.insert(
            familia_media(),
            vec!["hidra-ui-media".into(), "hidra-ui".into()],
        );
    }
    if forte {
        fonts.families.insert(
            familia_forte(),
            vec!["hidra-ui-forte".into(), "hidra-ui".into()],
        );
    }
    if mono {
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "hidra-mono".into());
    }
    if mono_forte {
        fonts.families.insert(
            egui::FontFamily::Name("mono-forte".into()),
            vec!["hidra-mono-forte".into(), "hidra-mono".into()],
        );
    }
    ctx.set_fonts(fonts);
}

pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(18, 16))
}

pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

pub fn battery_color(percent: Option<u8>) -> egui::Color32 {
    match percent {
        Some(p) if p <= 15 => DANGER,
        Some(p) if p <= 35 => WARN,
        _ => OK,
    }
}
