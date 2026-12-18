// Ilustrações vetoriais originais dos dispositivos, desenhadas com o painter do
// egui: nada de fotos ou assets de terceiros, e tudo animável. A silhueta tenta
// seguir o produto de verdade (G305, G535) em vez de um retângulo genérico.

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2};

use crate::theme;
use crate::worker::DeviceKind;

const CORPO: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
const CORPO_ALTO: Color32 = Color32::from_rgb(0x29, 0x29, 0x29);
const LINHA: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x4A);
const LINHA_FRACA: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const RECESSO: Color32 = Color32::from_rgb(0x08, 0x08, 0x08);

// Render oficial do produto (do site da Logitech) quando existe; o desenho
// vetorial fica para os modelos sem imagem.
pub fn imagem(kind: DeviceKind) -> Option<egui::ImageSource<'static>> {
    match kind {
        DeviceKind::Mouse => Some(egui::include_image!("../assets/g305.png")),
        DeviceKind::Headset => Some(egui::include_image!("../assets/g535.png")),
        _ => None,
    }
}

pub fn draw(ui: &mut egui::Ui, kind: DeviceKind, height: f32) {
    let width = ui.available_width();
    let (resp, painter) = ui.allocate_painter(Vec2::new(width, height), egui::Sense::hover());
    let t = ui.input(|i| i.time) as f32;
    draw_in(&painter, resp.rect, kind, t);
}

// Desenha num retângulo já alocado (usado pelos cards da grade).
pub fn draw_in(painter: &egui::Painter, rect: egui::Rect, kind: DeviceKind, t: f32) {
    let center = rect.center();
    let height = rect.height();
    let pulse = ((t * 1.6).sin() * 0.5 + 0.5).clamp(0.0, 1.0);

    // halo pulsante atrás do desenho, bem discreto
    let base = height * 0.22;
    for i in 0..3 {
        let r = base + i as f32 * height * 0.06 + pulse * height * 0.025;
        let alpha = ((10.0 - i as f32 * 3.0) * (0.55 + 0.45 * pulse)).max(0.0) as u8;
        painter.circle_filled(
            center,
            r,
            Color32::from_rgba_unmultiplied(0, 128, 255, alpha),
        );
    }

    let s = height / 140.0; // escala
    match kind {
        DeviceKind::Mouse => mouse(painter, center, s),
        DeviceKind::Headset => headset(painter, center, s, t),
        DeviceKind::Keyboard => keyboard(painter, center, s),
        DeviceKind::Receiver => receiver(painter, center, s),
        DeviceKind::Other => generic(painter, center, s),
    }
}

// Amostra um bezier cúbico em pontos, para montar silhuetas suaves.
fn bezier(p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, n: usize, out: &mut Vec<Pos2>) {
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        out.push(Pos2::new(
            u * u * u * p0.x + 3.0 * u * u * t * p1.x + 3.0 * u * t * t * p2.x + t * t * t * p3.x,
            u * u * u * p0.y + 3.0 * u * u * t * p1.y + 3.0 * u * t * t * p2.y + t * t * t * p3.y,
        ));
    }
}

fn ellipse(c: Pos2, rx: f32, ry: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn outline(p: &egui::Painter, rect: Rect, radius: u8, stroke: f32) {
    p.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(stroke, LINHA),
        egui::StrokeKind::Inside,
    );
}

// G305 (vista de cima): corpo alongado, botões principais, rodinha e laterais.
fn mouse(p: &egui::Painter, c: Pos2, s: f32) {
    let w = 20.0 * s; // meia largura
    let h = 37.0 * s; // meia altura
    let pt = |x: f32, y: f32| Pos2::new(c.x + x * w, c.y + y * h);

    // contorno do corpo, amostrado para reuso (botões seguem a mesma curva)
    let mut borda = Vec::new();
    bezier(
        pt(0.0, -1.0),
        pt(0.52, -0.96),
        pt(0.74, -0.74),
        pt(0.78, -0.44),
        10,
        &mut borda,
    );
    bezier(
        pt(0.78, -0.44),
        pt(0.98, -0.16),
        pt(1.0, 0.24),
        pt(0.90, 0.56),
        10,
        &mut borda,
    );
    bezier(
        pt(0.90, 0.56),
        pt(0.78, 0.86),
        pt(0.48, 1.0),
        pt(0.0, 1.0),
        10,
        &mut borda,
    );
    bezier(
        pt(0.0, 1.0),
        pt(-0.48, 1.0),
        pt(-0.78, 0.86),
        pt(-0.90, 0.56),
        10,
        &mut borda,
    );
    bezier(
        pt(-0.90, 0.56),
        pt(-1.0, 0.24),
        pt(-0.98, -0.16),
        pt(-0.78, -0.44),
        10,
        &mut borda,
    );
    bezier(
        pt(-0.78, -0.44),
        pt(-0.74, -0.74),
        pt(-0.52, -0.96),
        pt(0.0, -1.0),
        10,
        &mut borda,
    );

    let mut corpo = vec![pt(0.0, -1.0)];
    corpo.extend(borda.iter().copied());
    p.add(Shape::convex_polygon(
        corpo,
        CORPO,
        Stroke::new(1.3 * s, LINHA),
    ));

    // botões principais (esquerdo e direito), acima da costura
    let costura = |x: f32| {
        // curva da costura: mais alta no centro, desce para as bordas
        Pos2::new(c.x + x * w, c.y - 0.16 * h + 0.06 * h * x * x)
    };
    for side in [-1.0f32, 1.0] {
        let mut botao = vec![pt(0.0, -0.97)];
        let mut left: Vec<Pos2> = borda
            .iter()
            .copied()
            .filter(|q| (q.x - c.x) * side > 1.0 && q.y <= costura(0.0).y)
            .collect();
        if side < 0.0 {
            left.reverse();
        }
        botao.extend(left);
        // volta pela costura, da borda até o centro
        for i in 0..=8 {
            let x = (8 - i) as f32 / 8.0 * 0.92;
            botao.push(costura(x * side));
        }
        p.add(Shape::convex_polygon(
            botao,
            CORPO_ALTO,
            Stroke::new(0.9 * s, LINHA_FRACA),
        ));
    }

    // costura central entre os botões
    p.line_segment(
        [pt(0.0, -0.97), pt(0.0, -0.68)],
        Stroke::new(1.2 * s, RECESSO),
    );

    // recesso central entre os botões, com a rodinha
    let well = Rect::from_center_size(pt(0.0, -0.55), Vec2::new(8.5 * s, 20.0 * s));
    p.rect_filled(well, CornerRadius::same(4), RECESSO);
    let wheel = Rect::from_center_size(pt(0.0, -0.58), Vec2::new(6.0 * s, 13.0 * s));
    p.rect_filled(
        wheel,
        CornerRadius::same(3),
        Color32::from_rgb(0x38, 0x38, 0x38),
    );
    for i in 0..4 {
        let y = wheel.top() + 2.5 * s + i as f32 * 3.0 * s;
        p.line_segment(
            [
                Pos2::new(wheel.left() + 0.8 * s, y),
                Pos2::new(wheel.right() - 0.8 * s, y),
            ],
            Stroke::new(0.7 * s, RECESSO),
        );
    }

    // botão de DPI atrás da rodinha
    let dpi = Rect::from_center_size(pt(0.0, -0.24), Vec2::new(5.0 * s, 7.0 * s));
    p.rect_filled(
        dpi,
        CornerRadius::same(2),
        Color32::from_rgb(0x2E, 0x2E, 0x2E),
    );
    outline(p, dpi, 2, 0.8 * s);

    // botões laterais empilhados na lateral esquerda
    for i in 0..2 {
        let b = Rect::from_min_size(
            Pos2::new(c.x - w * 1.02, c.y - 8.0 * s + i as f32 * 8.0 * s),
            Vec2::new(3.5 * s, 5.5 * s),
        );
        p.rect_filled(
            b,
            CornerRadius::same(1),
            Color32::from_rgb(0x30, 0x30, 0x30),
        );
        outline(p, b, 1, 0.7 * s);
    }

    // área da palma: arco sutil marcando o casco traseiro
    let palma = Rect::from_center_size(pt(0.0, 0.52), Vec2::new(w * 1.5, h * 0.5));
    p.add(Shape::closed_line(
        ellipse(
            palma.center(),
            palma.width() / 2.0,
            palma.height() / 2.0,
            28,
        ),
        Stroke::new(0.8 * s, LINHA_FRACA),
    ));

    // textura de aderência nas laterais
    for side in [-1.0f32, 1.0] {
        for i in 0..3 {
            let y = c.y + (i as f32 - 0.6) * 4.5 * s;
            p.line_segment(
                [
                    Pos2::new(c.x + side * w * 0.99, y),
                    Pos2::new(c.x + side * w * 0.82, y + 2.0 * s),
                ],
                Stroke::new(0.7 * s, LINHA_FRACA),
            );
        }
    }
}

// G535 (vista frontal): arco da tiara, conchas ovais, anel de acento e microfone.
fn headset(p: &egui::Painter, c: Pos2, s: f32, t: f32) {
    let r = 30.0 * s;
    let cy = c.y + 8.0 * s;

    // tiara externa
    let mut band = Vec::new();
    for i in 0..=28 {
        let a = std::f32::consts::PI * (i as f32 / 28.0);
        band.push(Pos2::new(c.x - r * a.cos(), cy - 12.0 * s - r * a.sin()));
    }
    p.add(Shape::line(
        band.clone(),
        Stroke::new(6.0 * s, Color32::from_rgb(0x1C, 0x1C, 0x1C)),
    ));
    // almofada interna da tiara
    let inner: Vec<Pos2> = band
        .iter()
        .map(|q| Pos2::new(c.x + (q.x - c.x) * 0.86, q.y + 4.0 * s))
        .collect();
    p.add(Shape::line(
        inner,
        Stroke::new(2.0 * s, Color32::from_rgb(0x2C, 0x2C, 0x2C)),
    ));

    // conchas ovais
    let breath = 0.45 + 0.55 * ((t * 1.6).sin() * 0.5 + 0.5);
    for side in [-1.0f32, 1.0] {
        let cup = Pos2::new(c.x + side * r, cy + 2.0 * s);
        // haste de ligação tiara → concha
        p.line_segment(
            [
                Pos2::new(c.x + side * r * 0.86, cy - 12.0 * s - r * 0.5),
                Pos2::new(cup.x, cup.y - 13.0 * s),
            ],
            Stroke::new(3.0 * s, Color32::from_rgb(0x22, 0x22, 0x22)),
        );
        p.add(Shape::convex_polygon(
            ellipse(cup, 13.0 * s, 17.0 * s, 36),
            CORPO,
            Stroke::new(1.2 * s, LINHA),
        ));
        // espuma interna
        p.add(Shape::convex_polygon(
            ellipse(cup, 9.0 * s, 12.5 * s, 32),
            RECESSO,
            Stroke::NONE,
        ));
        p.add(Shape::convex_polygon(
            ellipse(cup, 6.0 * s, 8.5 * s, 28),
            Color32::from_rgb(0x12, 0x12, 0x12),
            Stroke::NONE,
        ));
        // anel de acento respirando
        p.add(Shape::closed_line(
            ellipse(cup, 10.5 * s, 14.0 * s, 32),
            Stroke::new(1.2 * s, theme::ACCENT.gamma_multiply(breath)),
        ));
    }

    // microfone: haste curva saindo da concha esquerda
    let mic0 = Pos2::new(c.x - r - 6.0 * s, cy + 8.0 * s);
    let mut arm = vec![mic0];
    bezier(
        mic0,
        Pos2::new(mic0.x - 8.0 * s, mic0.y + 2.0 * s),
        Pos2::new(mic0.x - 10.0 * s, mic0.y + 9.0 * s),
        Pos2::new(mic0.x - 6.0 * s, mic0.y + 13.0 * s),
        8,
        &mut arm,
    );
    p.add(Shape::line(
        arm.clone(),
        Stroke::new(2.0 * s, Color32::from_rgb(0x2E, 0x2E, 0x2E)),
    ));
    let tip = arm.last().copied().unwrap_or(mic0);
    p.add(Shape::convex_polygon(
        ellipse(tip, 3.2 * s, 2.2 * s, 16),
        Color32::from_rgb(0x35, 0x35, 0x35),
        Stroke::NONE,
    ));

    // rodinha de volume na concha direita
    let knob = Rect::from_center_size(
        Pos2::new(c.x + r + 13.5 * s, cy + 4.0 * s),
        Vec2::new(2.5 * s, 8.0 * s),
    );
    p.rect_filled(
        knob,
        CornerRadius::same(1),
        Color32::from_rgb(0x2A, 0x2A, 0x2A),
    );
}

fn keyboard(p: &egui::Painter, c: Pos2, s: f32) {
    let body = Rect::from_center_size(c, Vec2::new(100.0 * s, 36.0 * s));
    p.rect_filled(body, CornerRadius::same(6), CORPO);
    outline(p, body, 6, 1.2 * s);

    let pad = 4.0 * s;
    let rows = 4;
    let kh = (body.height() - pad * (rows as f32 + 1.0)) / rows as f32;
    for row in 0..rows {
        let y = body.top() + pad + row as f32 * (kh + pad);
        let (count, special) = match row {
            3 => (5, true),
            _ => (12, false),
        };
        let kw = (body.width() - pad * (count as f32 + 1.0)) / count as f32;
        for col in 0..count {
            let x = body.left() + pad + col as f32 * (kw + pad);
            let mut key = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh));
            if special && col == 2 {
                // barra de espaço
                key.set_width(kw * 2.0 + pad);
            }
            let lit = row == 0 && col == 3;
            p.rect_filled(
                key,
                CornerRadius::same(2),
                if lit {
                    theme::ACCENT.gamma_multiply(0.75)
                } else {
                    Color32::from_rgb(0x24, 0x24, 0x24)
                },
            );
        }
    }
}

fn receiver(p: &egui::Painter, c: Pos2, s: f32) {
    // dongle USB-A em pé: conector metálico em cima, corpo abaixo
    let body = Rect::from_center_size(c + Vec2::new(0.0, 6.0 * s), Vec2::new(20.0 * s, 34.0 * s));
    p.rect_filled(body, CornerRadius::same(4), CORPO);
    outline(p, body, 4, 1.2 * s);

    let plug = Rect::from_center_size(
        Pos2::new(c.x, body.top() - 5.0 * s),
        Vec2::new(14.0 * s, 12.0 * s),
    );
    p.rect_filled(
        plug,
        CornerRadius::same(2),
        Color32::from_rgb(0x3A, 0x3A, 0x3A),
    );
    outline(p, plug, 2, 0.8 * s);
    for side in [-1.0f32, 1.0] {
        let hole = Rect::from_center_size(
            Pos2::new(plug.center().x + side * 3.5 * s, plug.center().y),
            Vec2::new(3.0 * s, 5.0 * s),
        );
        p.rect_filled(hole, CornerRadius::same(1), RECESSO);
    }

    // LED de status e detalhe do botão de pareamento
    p.circle_filled(
        Pos2::new(body.center().x, body.top() + 9.0 * s),
        1.8 * s,
        theme::ACCENT.gamma_multiply(0.85),
    );
    let sw = Rect::from_center_size(
        Pos2::new(body.center().x, body.bottom() - 9.0 * s),
        Vec2::new(9.0 * s, 4.0 * s),
    );
    p.rect_filled(
        sw,
        CornerRadius::same(2),
        Color32::from_rgb(0x2A, 0x2A, 0x2A),
    );
}

fn generic(p: &egui::Painter, c: Pos2, s: f32) {
    let body = Rect::from_center_size(c, Vec2::splat(42.0 * s));
    p.rect_filled(body, CornerRadius::same(9), CORPO);
    outline(p, body, 9, 1.2 * s);
    // detalhe de porta/entrada na base
    let slot = Rect::from_center_size(
        Pos2::new(body.center().x, body.bottom() - 8.0 * s),
        Vec2::new(14.0 * s, 3.0 * s),
    );
    p.rect_filled(slot, CornerRadius::same(1), RECESSO);
    p.text(
        body.center() - Vec2::new(0.0, 3.0 * s),
        egui::Align2::CENTER_CENTER,
        "HID",
        FontId::monospace(11.0 * s),
        theme::MUTED,
    );
    p.circle_filled(
        Pos2::new(body.right() - 7.0 * s, body.top() + 7.0 * s),
        1.6 * s,
        theme::ACCENT.gamma_multiply(0.8),
    );
}
