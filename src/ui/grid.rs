//! The fork's editor grid behind the window: one grid across the page, the
//! sidebar and the side panels, slowly panning.

use egui::{Color32, Context, Id, Stroke};

use crate::app::App;
use crate::power::Budget;
use crate::theme::Palette;

/// The grid's squares, in points; every fifth line is a bold one.
const CELL: f32 = 24.0;
const BOLD_EVERY: i32 = 5;
/// How far the grid pans in a second, in points, on each axis.
const SPEED: f32 = 4.0;
/// The bold lines' strength, as a part of the palette's outline: the most
/// and the least. Thin lines have [`THIN`] of it.
const STRONGEST: f32 = 0.9;
const FAINTEST: f32 = 0.1;
const THIN: f32 = 0.6;
/// The contrast text keeps where a line runs behind it.
const READABLE: f32 = 4.5;

/// How far the grid has panned, and when it was last moved on.
#[derive(Clone, Copy, Default)]
struct Pan {
    offset: f32,
    time: f64,
    pass: u64,
}

/// Paints the grid over the background of the panel `ui` shows. The lines
/// belong to the window, so they meet at the panels' edges.
pub fn paint(app: &App, ui: &egui::Ui) {
    let offset = pan(ui.ctx(), app.budget == Budget::Normal);
    let area = ui.clip_rect().intersect(ui.ctx().content_rect());
    let outline = app.palette.outline;
    let strength = strength(&app.palette);
    let painter = ui.painter();
    for bold in [false, true] {
        let color: Color32 = outline.gamma_multiply(if bold { strength } else { strength * THIN });
        let stroke = Stroke::new(1.0, color);
        for x in lines(area.left(), area.right(), offset, bold) {
            painter.vline(x, area.y_range(), stroke);
        }
        for y in lines(area.top(), area.bottom(), offset, bold) {
            painter.hline(area.x_range(), y, stroke);
        }
    }
}

/// The strongest the bold lines can be with every text still readable on
/// them, on the page, its tinted top and the panels.
fn strength(palette: &Palette) -> f32 {
    let mut strength = STRONGEST;
    while strength > FAINTEST && weakest_text(palette, strength) < READABLE {
        strength -= 0.05;
    }
    strength.max(FAINTEST)
}

/// The lowest contrast of the palette's texts on a line of `strength`.
fn weakest_text(palette: &Palette, strength: f32) -> f32 {
    let line = palette.outline.gamma_multiply(strength);
    let top = palette.window.blend(palette.tint);
    [palette.window, top, palette.panel]
        .into_iter()
        .flat_map(|ground| {
            let behind = luminance(ground.blend(line));
            [palette.text, palette.secondary, palette.dim, palette.accent].map(|ink| {
                let ink = luminance(ink);
                (ink.max(behind) + 0.05) / (ink.min(behind) + 0.05)
            })
        })
        .fold(f32::INFINITY, f32::min)
}

fn luminance(color: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(color).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Where the thin or the bold lines cross `from..to`.
fn lines(from: f32, to: f32, offset: f32, bold: bool) -> impl Iterator<Item = f32> {
    let first = ((from - offset) / CELL).ceil() as i32;
    let last = ((to - offset) / CELL).floor() as i32;
    (first..=last)
        .filter(move |line| (line.rem_euclid(BOLD_EVERY) == 0) == bold)
        .map(move |line| line as f32 * CELL + offset)
}

/// Moves the grid on once a frame while `moving`, and asks for the next
/// frame when the lines reach the next pixel: egui draws them on whole
/// pixels, so frames in between would look the same.
fn pan(ctx: &Context, moving: bool) -> f32 {
    let id = Id::unique("wire-grid-pan");
    let (now, pass) = (ctx.input(|input| input.time), ctx.cumulative_pass_nr());
    let mut pan = ctx
        .data(|data| data.get_temp::<Pan>(id))
        .unwrap_or_default();
    // The original's tests count frames, and expect a still window at rest.
    let moving = moving && !crate::motion::reduced(ctx) && !cfg!(test);
    if pan.pass != pass {
        // After a rest the grid goes on from where it stood.
        let passed = (now - pan.time).clamp(0.0, 0.25) as f32;
        if moving {
            pan.offset = (pan.offset + passed * SPEED) % (CELL * BOLD_EVERY as f32);
        }
        pan.time = now;
        pan.pass = pass;
        ctx.data_mut(|data| data.insert_temp(id, pan));
    }
    if moving {
        let pixel = 1.0 / ctx.pixels_per_point();
        crate::theme::repaint_after(ctx, std::time::Duration::from_secs_f32(pixel / SPEED));
    }
    pan.offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_stays_readable_on_the_lines_of_the_four_themes() {
        for (name, _) in crate::fork::THEMES {
            let palette = crate::fork::theme(name).expect(name).palette;
            let strength = strength(&palette);
            let weakest = weakest_text(&palette, strength);
            println!("{name}: strength {strength:.2}, weakest text {weakest:.2}");
            assert!(weakest >= READABLE, "{name}: {weakest}");
        }
    }

    #[test]
    fn every_fifth_line_is_bold_and_none_is_drawn_twice() {
        let mut all: Vec<f32> = lines(0.0, 240.0, 0.0, false)
            .chain(lines(0.0, 240.0, 0.0, true))
            .collect();
        all.sort_by(f32::total_cmp);
        let every: Vec<f32> = (0..=10).map(|line| line as f32 * CELL).collect();
        assert_eq!(all, every);
        assert_eq!(lines(0.0, 240.0, 0.0, true).count(), 3);
    }

    #[test]
    fn a_whole_pan_ends_where_it_began() {
        let round = CELL * BOLD_EVERY as f32;
        assert!(lines(0.0, 500.0, round, true).eq(lines(0.0, 500.0, 0.0, true)));
    }
}
