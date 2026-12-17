// Ilustrações vetoriais originais dos dispositivos, desenhadas com o painter do
// egui: nada de fotos ou assets de terceiros, e tudo animável.

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2};

use crate::theme;
use crate::worker::DeviceKind;

const CORPO: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const LINHA: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);

pub fn draw(ui: &mut egui::Ui, kind: DeviceKind, height: f32) {
    let width = ui.available_width();
    let (resp, painter) = ui.allocate_painter(Vec2::new(width, height), egui::Sense::hover());
    let rect = resp.rect;
    let center = rect.center();
    let t = ui.input(|i| i.time) as f32;
    let pulse = ((t * 1.6).sin() * 0.5 + 0.5).clamp(0.0, 1.0);

    // halo pulsante atrás do desenho
    let base = height * 0.30;
    for i in 0..4 {
        let r = base + i as f32 * height * 0.055 + pulse * height * 0.03;
        let alpha = ((14.0 - i as f32 * 3.0) * (0.55 + 0.45 * pulse)).max(0.0) as u8;
        painter.circle_filled(
            center,
            r,
            Color32::from_rgba_unmultiplied(0, 128, 255, alpha),
        );
    }

    let s = height / 140.0; // escala
    match kind {
        DeviceKind::Mouse => mouse(&painter, center, s),
        DeviceKind::Headset => headset(&painter, center, s, t),
        DeviceKind::Keyboard => keyboard(&painter, center, s),
        DeviceKind::Receiver => receiver(&painter, center, s),
        DeviceKind::Other => generic(&painter, center, s),
    }
}

fn outline(p: &egui::Painter, rect: Rect, radius: u8, stroke: f32) {
    p.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(stroke, LINHA),
        egui::StrokeKind::Inside,
    );
}

fn mouse(p: &egui::Painter, c: Pos2, s: f32) {
    let w = 46.0 * s;
    let h = 74.0 * s;
    let body = Rect::from_center_size(c + Vec2::new(0.0, 2.0 * s), Vec2::new(w, h));
    let r = (w / 2.0) as u8;
    p.rect_filled(body, CornerRadius::same(r), CORPO);
    outline(p, body, r, 1.5 * s);

    // divisão dos botões
    let y = c.y - h * 0.20;
    p.line_segment(
        [
            Pos2::new(body.left() + 5.0 * s, y),
            Pos2::new(body.right() - 5.0 * s, y),
        ],
        Stroke::new(1.0 * s, LINHA),
    );
    // rodinha
    let wheel =
        Rect::from_center_size(Pos2::new(c.x, c.y - h * 0.24), Vec2::new(6.0 * s, 15.0 * s));
    p.rect_filled(
        wheel,
        CornerRadius::same(3),
        theme::ACCENT.gamma_multiply(0.9),
    );
    // botões laterais
    for i in 0..2 {
        let b = Rect::from_min_size(
            Pos2::new(body.left() - 3.0 * s, c.y - h * 0.16 + i as f32 * 9.0 * s),
            Vec2::new(4.0 * s, 6.0 * s),
        );
        p.rect_filled(
            b,
            CornerRadius::same(2),
            Color32::from_rgb(0x22, 0x22, 0x22),
        );
    }
}

fn headset(p: &egui::Painter, c: Pos2, s: f32, t: f32) {
    let r = 34.0 * s;
    let cy = c.y + 4.0 * s;
    // arco
    let mut pts = Vec::new();
    for i in 0..=32 {
        let a = std::f32::consts::PI * (i as f32 / 32.0);
        pts.push(Pos2::new(c.x - r * a.cos(), cy - 8.0 * s - r * a.sin()));
    }
    p.add(Shape::line(
        pts,
        Stroke::new(6.0 * s, Color32::from_rgb(0x2A, 0x2A, 0x2A)),
    ));
    // conchas com anel de acento respirando
    let cup = Vec2::new(16.0 * s, 26.0 * s);
    let breath = 0.55 + 0.45 * ((t * 1.6).sin() * 0.5 + 0.5);
    for x in [-1.0f32, 1.0] {
        let rc = Rect::from_center_size(Pos2::new(c.x + x * r, cy + 6.0 * s), cup);
        p.rect_filled(rc, CornerRadius::same(8), CORPO);
        outline(p, rc, 8, 1.5 * s);
        p.circle_stroke(
            rc.center(),
            5.0 * s,
            Stroke::new(1.5 * s, theme::ACCENT.gamma_multiply(breath)),
        );
    }
    // haste do microfone
    let start = Pos2::new(c.x - r, cy + 8.0 * s);
    let end = Pos2::new(c.x - r - 8.0 * s, cy + 22.0 * s);
    p.line_segment([start, end], Stroke::new(2.0 * s, LINHA));
    p.circle_filled(end, 2.5 * s, Color32::from_rgb(0x2E, 0x2E, 0x2E));
}

fn keyboard(p: &egui::Painter, c: Pos2, s: f32) {
    let body = Rect::from_center_size(c, Vec2::new(96.0 * s, 34.0 * s));
    p.rect_filled(body, CornerRadius::same(6), CORPO);
    outline(p, body, 6, 1.5 * s);
    let cols = 10;
    let rows = 3;
    let pad = 3.0 * s;
    let kw = (body.width() - pad * (cols as f32 + 1.0)) / cols as f32;
    let kh = (body.height() - pad * (rows as f32 + 1.0)) / rows as f32;
    for row in 0..rows {
        for col in 0..cols {
            let x = body.left() + pad + col as f32 * (kw + pad);
            let y = body.top() + pad + row as f32 * (kh + pad);
            let key = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh));
            let lit = (row * cols + col) % 7 == 0;
            p.rect_filled(
                key,
                CornerRadius::same(2),
                if lit {
                    theme::ACCENT.gamma_multiply(0.75)
                } else {
                    Color32::from_rgb(0x1E, 0x1E, 0x1E)
                },
            );
        }
    }
}

fn receiver(p: &egui::Painter, c: Pos2, s: f32) {
    let body = Rect::from_center_size(c, Vec2::new(22.0 * s, 46.0 * s));
    p.rect_filled(body, CornerRadius::same(4), CORPO);
    outline(p, body, 4, 1.5 * s);
    let cap = Rect::from_min_size(
        Pos2::new(body.left(), body.top() + 30.0 * s),
        Vec2::new(body.width(), 16.0 * s),
    );
    p.rect_filled(
        cap,
        CornerRadius::same(2),
        Color32::from_rgb(0x26, 0x26, 0x26),
    );
    p.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, body.top() + 12.0 * s), Vec2::splat(5.0 * s)),
        CornerRadius::same(2),
        theme::ACCENT.gamma_multiply(0.8),
    );
}

fn generic(p: &egui::Painter, c: Pos2, s: f32) {
    let body = Rect::from_center_size(c, Vec2::splat(40.0 * s));
    p.rect_filled(body, CornerRadius::same(8), CORPO);
    outline(p, body, 8, 1.5 * s);
    p.text(
        body.center(),
        egui::Align2::CENTER_CENTER,
        "HID",
        FontId::monospace(10.0 * s),
        theme::MUTED,
    );
}
