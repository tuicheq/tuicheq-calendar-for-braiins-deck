//! Date face layouts — fill the assigned viewport.

use bmc_wasm_sdk::*;

use crate::date_fmt;

/// Inset so glyphs clear the slot edge without reading as a card.
const EDGE_PAD: f32 = 12.0;
/// Small face: keep month / day bands on the same horizontal rails.
const SMALL_EDGE_PAD: f32 = 10.0;
/// Hairline gap between the two small-face bands (keeps halves readable).
const SMALL_BAND_GAP: f32 = 4.0;
/// Ordinal suffix as a fraction of the day-number size on the small face.
const SUFFIX_SIZE_RATIO: u32 = 42;

const FACE_COLOR: Color = WHITE;
const FACE_WEIGHT: FontWeight = FontWeight::BOLD;
/// Starting hint for ShrinkAndGrow; the box bounds decide the real size.
const FIT_HINT: u32 = 240;
const FIT_FLOOR: u16 = 28;

fn fill_text(box_w: f32, box_h: f32, content: &str, line_height: f32) -> Node {
    canvas(
        props!(width: box_w, height: box_h),
        [Draw::autofit_text_ranged(
            0.0,
            0.0,
            box_w,
            box_h,
            content,
            style!(
                size: FIT_HINT,
                weight: FACE_WEIGHT,
                color: FACE_COLOR,
                align: TextAlign::Center,
                valign: VerticalAlign::Center,
                line_height: line_height,
            ),
            AutoFit::ShrinkAndGrow,
            FIT_FLOOR,
            0,
        )],
    )
}

/// Medium / large / full: one line filling the whole face — `DECEMBER 12TH`.
pub(super) fn wide_face(ws: WidgetSize, month: u8, day: u8) -> Node {
    let label = date_fmt::wide_label(month, day);
    let pad = EDGE_PAD * ws.fit();
    #[expect(
        clippy::cast_precision_loss,
        reason = "widget dimensions stay well below the f32 mantissa limit"
    )]
    let box_w = (ws.width as f32 - 2.0 * pad).max(1.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "widget dimensions stay well below the f32 mantissa limit"
    )]
    let box_h = (ws.height as f32 - 2.0 * pad).max(1.0);

    center(
        props!(
            background: BLACK,
            inset_top: pad,
            inset_bottom: pad,
            inset_left: pad,
            inset_right: pad,
        ),
        [fill_text(box_w, box_h, &label, 1.0)],
    )
}

/// Small: equal upper / lower bands — `DEC` over a large day number with a
/// quieter lowercase ordinal (`18` + small `th`).
pub(super) fn small_face(ws: WidgetSize, month: u8, day: u8) -> Node {
    let (month_label, day_digits, day_suffix) = date_fmt::compact_parts(month, day);
    let pad = SMALL_EDGE_PAD * ws.fit();
    let gap = SMALL_BAND_GAP * ws.fit();

    #[expect(
        clippy::cast_precision_loss,
        reason = "widget dimensions stay well below the f32 mantissa limit"
    )]
    let inner_w = (ws.width as f32 - 2.0 * pad).max(1.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "widget dimensions stay well below the f32 mantissa limit"
    )]
    let inner_h = (ws.height as f32 - 2.0 * pad - gap).max(1.0);
    let band_h = (inner_h * 0.5).max(1.0);

    // Size against month vs day digits only — the suffix is secondary and
    // must not shrink the hero number.
    let shared_max = shared_band_max_px(&month_label, &day_digits, inner_w, band_h);

    col(
        props!(
            background: BLACK,
            inset_top: pad,
            inset_bottom: pad,
            inset_left: pad,
            inset_right: pad,
            gap: gap,
            cross_align: CrossAlign::Center,
            justify_content: Justify::Center,
        ),
        [
            band_text(inner_w, band_h, &month_label, shared_max),
            day_band(inner_w, band_h, &day_digits, day_suffix, shared_max),
        ],
    )
}

fn band_text(box_w: f32, box_h: f32, content: &str, max_size: u16) -> Node {
    canvas(
        props!(width: box_w, height: box_h),
        [Draw::autofit_text_ranged(
            0.0,
            0.0,
            box_w,
            box_h,
            content,
            style!(
                size: u32::from(max_size),
                weight: FACE_WEIGHT,
                color: FACE_COLOR,
                align: TextAlign::Center,
                valign: VerticalAlign::Center,
                line_height: 1.0,
            ),
            AutoFit::ShrinkAndGrow,
            FIT_FLOOR,
            max_size,
        )],
    )
}

/// Day number at the shared face size; ordinal suffix quieter on the same baseline.
fn day_band(box_w: f32, box_h: f32, digits: &str, suffix: &str, number_size: u16) -> Node {
    let number_px = u32::from(number_size);
    let suffix_px = (number_px * SUFFIX_SIZE_RATIO / 100).max(u32::from(FIT_FLOOR) / 2);

    center(
        props!(width: box_w, height: box_h),
        [paragraph(
            style!(
                size: number_px,
                weight: FACE_WEIGHT,
                color: FACE_COLOR,
                align: TextAlign::Center,
                line_height: 1.0,
            ),
            [
                span(digits, ()),
                span(suffix, style!(size: suffix_px)),
            ],
        )],
    )
}

/// Approximate a shared pixel ceiling from the tighter of the two labels.
///
/// Braiins Deck Sans is roughly 0.62em wide per capital glyph; height is the
/// band. Taking the min of width- and height-limited sizes keeps both lines
/// on the same optical size without measuring through the host.
fn shared_band_max_px(month: &str, day: &str, box_w: f32, box_h: f32) -> u16 {
    const AVG_ADVANCE: f32 = 0.62;
    let longest = month.chars().count().max(day.chars().count()).max(1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "label lengths are tiny (a few glyphs)"
    )]
    let by_width = box_w / (longest as f32 * AVG_ADVANCE);
    let by_height = box_h * 0.92;
    let px = by_width.min(by_height).floor().clamp(f32::from(FIT_FLOOR), 400.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped into u16 range above"
    )]
    {
        px as u16
    }
}

pub(super) fn face(ws: WidgetSize, month: u8, day: u8) -> Node {
    match ws.variant {
        SizeVariant::Small => small_face(ws, month, day),
        SizeVariant::Medium | SizeVariant::Large | SizeVariant::Full => wide_face(ws, month, day),
    }
}
