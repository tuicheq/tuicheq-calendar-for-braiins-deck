//! Date face layouts — fill the assigned viewport.

use bmc_wasm_sdk::*;

use crate::{date_fmt, glyphs, stretch};

/// Inset so glyphs clear the slot edge without reading as a card.
const EDGE_PAD: f32 = 12.0;
/// Small face: just enough inset that the widened outlines clear the tile edge.
const SMALL_EDGE_PAD: f32 = 6.0;
/// Space between the month and day rows' ink on the small face.
const SMALL_ROW_GAP: f32 = 12.0;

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

/// Small: `DEC` over `18th`, each row's outlines widened to span the tile.
pub(super) fn small_face(ws: WidgetSize, month: u8, day: u8) -> Node {
    let (month_label, day_digits, day_suffix) = date_fmt::compact_parts(month, day);
    let pad = SMALL_EDGE_PAD * ws.fit();
    #[expect(
        clippy::cast_precision_loss,
        reason = "widget dimensions stay well below the f32 mantissa limit"
    )]
    let (width, height) = (ws.width as f32, ws.height as f32);
    let area = stretch::Area {
        x: pad,
        y: pad,
        w: (width - 2.0 * pad).max(1.0),
        h: (height - 2.0 * pad).max(1.0),
    };
    let Some(placed) = stretch::small_face(
        area,
        SMALL_ROW_GAP * ws.fit(),
        &month_label,
        &day_digits,
        day_suffix,
    ) else {
        return wide_face(ws, month, day);
    };
    let draws: Vec<Draw> = placed
        .iter()
        .map(|p| {
            Draw::svg(p.x, p.y, p.w, p.h, &glyphs::OUTLINES[p.glyph], FACE_COLOR).with_anti_alias()
        })
        .collect();
    col(
        props!(background: BLACK),
        [canvas(props!(width: width, height: height), draws)],
    )
}

pub(super) fn face(ws: WidgetSize, month: u8, day: u8) -> Node {
    match ws.variant {
        SizeVariant::Small => small_face(ws, month, day),
        SizeVariant::Medium | SizeVariant::Large | SizeVariant::Full => wide_face(ws, month, day),
    }
}
