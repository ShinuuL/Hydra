// Ícones vetoriais desenhados com o painter do egui: um só estilo de traço
// (1.6px, cantos arredondados) para rail, cards e status.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

const TRAÇO: f32 = 1.6;

fn p_line(p: &egui::Painter, a: Pos2, b: Pos2, c: Color32) {
    p.line_segment([a, b], Stroke::new(TRAÇO, c));
}

fn p_rect(p: &egui::Painter, r: Rect, raio: u8, c: Color32) {
    p.rect_stroke(
        r,
        CornerRadius::same(raio),
        Stroke::new(TRAÇO, c),
        egui::StrokeKind::Inside,
    );
}

// Grade 2x2: tela inicial.
pub fn grade(p: &egui::Painter, r: Rect, c: Color32) {
    let lado = (r.width() - 3.0) / 2.0;
    for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let cel = Rect::from_min_size(
            Pos2::new(r.left() + i * (lado + 3.0), r.top() + j * (lado + 3.0)),
            Vec2::splat(lado),
        );
        p.rect_filled(cel, CornerRadius::same(2), c);
    }
}

// Mouse visto de cima: corpo arredondado, costura e rodinha.
pub fn mouse(p: &egui::Painter, r: Rect, c: Color32) {
    let corpo = Rect::from_center_size(
        r.center() + Vec2::new(0.0, 0.5),
        Vec2::new(r.width() * 0.52, r.height() * 0.86),
    );
    p_rect(p, corpo, (corpo.width() / 2.0) as u8, c);
    p_line(
        p,
        Pos2::new(corpo.center().x, corpo.top() + 1.5),
        Pos2::new(corpo.center().x, corpo.top() + corpo.height() * 0.42),
        c,
    );
    p_line(
        p,
        Pos2::new(corpo.center().x - 1.4, corpo.top() + corpo.height() * 0.24),
        Pos2::new(corpo.center().x + 1.4, corpo.top() + corpo.height() * 0.24),
        c,
    );
}

// Headset: arco da tiara e duas conchas.
pub fn headset(p: &egui::Painter, r: Rect, c: Color32) {
    let raio = r.width() * 0.31;
    let cy = r.center().y + r.height() * 0.04;
    let mut pts = Vec::new();
    for i in 0..=20 {
        let a = std::f32::consts::PI * (i as f32 / 20.0);
        pts.push(Pos2::new(
            r.center().x - raio * a.cos(),
            cy - raio * a.sin(),
        ));
    }
    p.add(egui::Shape::line(pts, Stroke::new(TRAÇO, c)));
    for lado in [-1.0f32, 1.0] {
        let concha = Rect::from_center_size(
            Pos2::new(r.center().x + lado * raio, cy + 3.0),
            Vec2::new(r.width() * 0.26, r.height() * 0.44),
        );
        p_rect(p, concha, 2, c);
    }
}

// Bateria: corpo, terminal e carga proporcional.
pub fn bateria(p: &egui::Painter, r: Rect, c: Color32, frac: f32) {
    let corpo = Rect::from_center_size(
        r.center() - Vec2::new(1.5, 0.0),
        Vec2::new(r.width() * 0.74, r.height() * 0.46),
    );
    p_rect(p, corpo, 2, c);
    let terminal = Rect::from_min_size(
        Pos2::new(corpo.right() + 1.5, corpo.center().y - 1.8),
        Vec2::new(2.0, 3.6),
    );
    p.rect_filled(terminal, CornerRadius::same(1), c);
    let mut carga = corpo.shrink(2.0);
    carga.set_width((corpo.width() - 4.0) * frac.clamp(0.12, 1.0));
    p.rect_filled(carga, CornerRadius::same(1), c);
}

// Seta para a direita: indicador de "abre detalhes".
pub fn seta(p: &egui::Painter, r: Rect, c: Color32) {
    let c0 = r.center();
    p_line(
        p,
        Pos2::new(c0.x - 2.5, c0.y - 4.5),
        Pos2::new(c0.x + 2.0, c0.y),
        c,
    );
    p_line(
        p,
        Pos2::new(c0.x + 2.0, c0.y),
        Pos2::new(c0.x - 2.5, c0.y + 4.5),
        c,
    );
}
