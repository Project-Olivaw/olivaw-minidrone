//! A small line plot drawn with the painter: a title, the newest values, a zero line, the traces.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use mini_bench::history::Trace;
use mini_bench::session::TRACE_LEN;

use super::theme;

/// One line of a plot.
pub struct Series<'a> {
    /// Legend label.
    pub label: &'a str,
    /// The samples.
    pub trace: &'a Trace,
    /// Line colour.
    pub color: Color32,
}

/// Draw a plot `size` large. `min_span` is the smallest vertical range shown; `unit` follows
/// the newest values in the legend, printed with `decimals` places.
pub fn show(
    ui: &mut egui::Ui,
    title: &str,
    unit: &str,
    decimals: usize,
    series: &[Series<'_>],
    min_span: f32,
    size: Vec2,
) {
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let rect = response.rect;
    painter.rect_filled(rect, 6.0, theme::PLOT);
    painter.rect_stroke(rect, 6.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);

    let font = FontId::proportional(13.0);
    painter.text(
        rect.min + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        title,
        font.clone(),
        theme::TEXT,
    );
    let mut x = rect.max.x - 10.0;
    for s in series.iter().rev() {
        let text = match s.trace.last() {
            Some(v) => format!("{} {v:+.decimals$} {unit}", s.label),
            None => format!("{} --", s.label),
        };
        let drawn = painter.text(
            Pos2::new(x, rect.min.y + 8.0),
            Align2::RIGHT_TOP,
            text,
            font.clone(),
            s.color,
        );
        x = drawn.min.x - 12.0;
    }

    let area = Rect::from_min_max(rect.min + Vec2::new(8.0, 30.0), rect.max - Vec2::new(8.0, 8.0));
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for s in series {
        let (a, b) = s.trace.range(0.0);
        if !s.trace.is_empty() {
            lo = lo.min(a);
            hi = hi.max(b);
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        painter.text(area.center(), Align2::CENTER_CENTER, "no data", font, theme::DIM);
        return;
    }
    if hi - lo < min_span {
        let mid = f32::midpoint(lo, hi);
        (lo, hi) = (mid - min_span / 2.0, mid + min_span / 2.0);
    }
    let pad = (hi - lo) * 0.08;
    (lo, hi) = (lo - pad, hi + pad);
    let y_of = |v: f32| area.max.y - (v - lo) / (hi - lo) * area.height();
    if lo < 0.0 && hi > 0.0 {
        let y = y_of(0.0);
        painter.line_segment(
            [Pos2::new(area.min.x, y), Pos2::new(area.max.x, y)],
            Stroke::new(1.0, theme::LINE),
        );
    }
    let small = FontId::proportional(11.0);
    painter.text(
        area.left_top(),
        Align2::LEFT_TOP,
        format!("{hi:.decimals$}"),
        small.clone(),
        theme::DIM,
    );
    painter.text(
        area.left_bottom(),
        Align2::LEFT_BOTTOM,
        format!("{lo:.decimals$}"),
        small,
        theme::DIM,
    );
    let clip = painter.with_clip_rect(area);
    for s in series {
        let n = s.trace.len();
        if n < 2 {
            continue;
        }
        // the newest sample sits at the right edge; a short trace starts part-way in
        let step = area.width() / (TRACE_LEN - 1) as f32;
        let x0 = area.max.x - step * (n - 1) as f32;
        let points: Vec<Pos2> = s
            .trace
            .iter()
            .enumerate()
            .map(|(i, v)| Pos2::new(x0 + step * i as f32, y_of(v)))
            .collect();
        clip.line(points, Stroke::new(1.5, s.color));
    }
}
