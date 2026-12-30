//! The fork's small shapes, from github.com/sanitytek/WireKit's DESIGN.md:
//! buttons are words, fields are a line, what matters gets four corners, and
//! things are paper drawn in their own colour.

use egui::{Color32, Painter, Rect, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use fastframe_ui::{
    ButtonConfiguration, ButtonStyle, ControlSizes, Size, ToggleConfiguration, ToggleLayout,
    ToggleStyle,
};

/// The outline of a shape.
pub const OUTLINE: f32 = 1.6;
/// How far the corners stand off what they frame.
const CORNER_GAP: f32 = 5.0;

/// The colour of titles, corners and what is chosen.
pub fn purple(ui: &Ui) -> Color32 {
    ui.visuals().selection.stroke.color
}

/// Four selection corners around `rect`, as an editor marks an object.
pub fn corners(painter: &Painter, rect: Rect, color: Color32) {
    let rect = rect.expand(CORNER_GAP);
    let long = 14.0_f32.min(rect.width() / 3.0).min(rect.height() / 3.0);
    let stroke = Stroke::new(2.5, color);
    for (corner, x, y) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.right_bottom(), -1.0, -1.0),
        (rect.left_bottom(), 1.0, -1.0),
    ] {
        painter.add(Shape::line(
            vec![
                corner + vec2(long * x, 0.0),
                corner,
                corner + vec2(0.0, long * y),
            ],
            stroke,
        ));
    }
}

/// An outlined diamond, or a filled one.
pub fn diamond(painter: &Painter, center: egui::Pos2, radius: f32, fill: Color32, line: Color32) {
    painter.add(Shape::convex_polygon(
        vec![
            center - vec2(0.0, radius),
            center + vec2(radius, 0.0),
            center + vec2(0.0, radius),
            center - vec2(radius, 0.0),
        ],
        fill,
        Stroke::new(1.5, line),
    ));
}

/// The line a text field stands on: purple while typing.
pub fn field_line(ui: &Ui, field: Rect, focused: bool) {
    let color = if focused {
        purple(ui)
    } else {
        ui.visuals().weak_text_color().gamma_multiply(0.6)
    };
    ui.painter()
        .hline(field.x_range(), field.bottom(), Stroke::new(1.5, color));
}

/// A button that is a word: bold and underlined, purple when it is the main
/// one or the mouse is on it.
pub struct Word {
    pub main: bool,
}

impl ButtonStyle for Word {
    fn paint(&self, ui: &Ui, button: &ButtonConfiguration<'_>) {
        let state = button.state;
        let ink = ui.visuals().text_color();
        let mut color = if self.main || state.hovered || state.focused {
            purple(ui)
        } else {
            ink
        };
        if !state.enabled {
            color = ui.visuals().weak_text_color().gamma_multiply(0.7);
        }
        button.paint_content(ui, color, false);
        let line = if self.main || state.hovered {
            color
        } else {
            color.gamma_multiply(0.4)
        };
        underline(button, WORD_PADDING, Stroke::new(1.5, line));
        crate::look::focus_ring(ui, button);
    }

    fn padding(&self, _controls: &ControlSizes, _size: Size, _compact: bool) -> f32 {
        WORD_PADDING
    }

    fn font(
        &self,
        _ctx: &egui::Context,
        _theme: &fastframe_ui::Tokens,
        _size: Size,
        _tint: Option<fastframe_ui::Tint>,
    ) -> egui::FontId {
        crate::theme::semibold(13.0)
    }
}

const WORD_PADDING: f32 = 10.0;

/// The line under a button's word.
pub fn underline(button: &ButtonConfiguration<'_>, padding: f32, stroke: Stroke) {
    let height = button.label().map_or(14.0, |label| label.size().y);
    let y = (button.rect.center().y + height / 2.0 + 3.0).min(button.rect.bottom() - 1.0);
    let x = button.rect.x_range().shrink(padding);
    button.painter().hline(x, y, stroke);
}

/// A switch drawn as the editor's square box, filled while on.
pub struct BoxSwitch;

const BOX: f32 = 18.0;

impl ToggleStyle for BoxSwitch {
    fn paint(&self, ui: &Ui, toggle: &ToggleConfiguration<'_>) {
        let painter = toggle.painter();
        let faded = |color: Color32| {
            if toggle.state.enabled {
                color
            } else {
                color.gamma_multiply(0.5)
            }
        };
        let on = toggle.progress.clamp(0.0, 1.0);
        let line = if toggle.is_on || toggle.state.hovered {
            purple(ui)
        } else {
            ui.visuals().weak_text_color()
        };
        let rect = Rect::from_center_size(toggle.indicator.center(), Vec2::splat(BOX));
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(OUTLINE, faded(line)),
            StrokeKind::Inside,
        );
        if on > 0.0 {
            let mark = Rect::from_center_size(rect.center(), Vec2::splat((BOX - 8.0) * on));
            painter.rect_filled(mark, 0.0, faded(purple(ui)));
        }
        toggle.paint_label(ui, faded(ui.visuals().text_color()));
        if toggle.state.focused {
            painter.rect_stroke(
                rect.expand(2.0),
                0.0,
                ui.visuals().selection.stroke,
                StrokeKind::Outside,
            );
        }
    }

    fn layout(&self, _size: Size) -> ToggleLayout {
        ToggleLayout::Indicator {
            size: vec2(BOX, 22.0),
            line_height: Some(22.0),
        }
    }

    fn role(&self) -> egui::Role {
        egui::Role::Switch
    }
}

/// WireTune's icon: a play mark as a small wireframe, in four corners, on
/// night paper. Drawn from distances, so it is sharp at every size.
pub fn icon_rgba(size: usize) -> Vec<u8> {
    const PAPER: [f32; 3] = [20.0, 19.0, 31.0];
    const PURPLE: [f32; 3] = [183.0, 146.0, 255.0];
    const FACES: [[f32; 3]; 3] = [
        [70.0, 48.0, 128.0],
        [106.0, 62.0, 178.0],
        [44.0, 36.0, 82.0],
    ];
    // On a square of 64: the play mark's points, and the one that lifts it.
    let (a, b, c) = (pos2(21.0, 15.0), pos2(51.0, 32.0), pos2(21.0, 49.0));
    let top = pos2(29.0, 30.0);
    let unit = size as f32 / 64.0;
    // Thin lines vanish in a 16-pixel icon.
    let outer = (1.9_f32).max(0.9 / unit);
    let inner = (0.8_f32).max(0.5 / unit);
    let small = size < 28;
    let side = |p: egui::Pos2, q: egui::Pos2, r: egui::Pos2| (q - p).rot90().dot(r - p);
    let inside = |p: egui::Pos2, [q, r, s]: [egui::Pos2; 3]| {
        let (d, e, f) = (side(q, r, p), side(r, s, p), side(s, q, p));
        (d >= 0.0 && e >= 0.0 && f >= 0.0) || (d <= 0.0 && e <= 0.0 && f <= 0.0)
    };
    let distance = |p: egui::Pos2, q: egui::Pos2, r: egui::Pos2| {
        let along = ((p - q).dot(r - q) / (r - q).length_sq()).clamp(0.0, 1.0);
        p.distance(q + (r - q) * along)
    };
    let near = |p: egui::Pos2, lines: &[(egui::Pos2, egui::Pos2)]| {
        lines
            .iter()
            .map(|&(q, r)| distance(p, q, r))
            .fold(f32::INFINITY, f32::min)
    };
    let mut frame = Vec::new();
    for (x, y) in [(5.0, 5.0), (59.0, 5.0), (59.0, 59.0), (5.0, 59.0)] {
        let inward = |from: f32| if from < 32.0 { 11.0 } else { -11.0 };
        frame.push((pos2(x, y), pos2(x + inward(x), y)));
        frame.push((pos2(x, y), pos2(x, y + inward(y))));
    }
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let p = pos2(x as f32 + 0.5, y as f32 + 0.5) / unit;
            let mut color = PAPER;
            for (face, points) in [[a, b, top], [b, c, top], [c, a, top]].iter().enumerate() {
                if inside(p, *points) {
                    color = FACES[face];
                }
            }
            let mut draw = |distance: f32, half: f32| {
                let cover = ((half - distance) * unit + 0.5).clamp(0.0, 1.0);
                for (channel, line) in color.iter_mut().zip(PURPLE) {
                    *channel += (line - *channel) * cover;
                }
            };
            if !small {
                draw(near(p, &[(top, a), (top, b), (top, c)]), inner);
            }
            draw(near(p, &[(a, b), (b, c), (c, a)]), outer);
            draw(near(p, &frame), outer);
            rgba.extend(color.map(|channel| channel.round() as u8));
            rgba.push(255);
        }
    }
    rgba
}
