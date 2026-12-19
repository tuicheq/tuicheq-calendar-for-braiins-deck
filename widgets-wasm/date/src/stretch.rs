//! The small face: `DEC` over `18th`, each row's outlines widened until its ink spans the tile.
//!
//! Pure arithmetic on the font's metrics, so it is tested without a renderer.
//! Each row fills half the height and the full width. Within a row every glyph
//! is widened by the same factor, so the smaller ordinal suffix reads as the
//! same face as the number it follows.

use crate::glyphs::{FIGURE_BOTTOM, FIGURE_TOP, GLYPHS, Glyph, LOWER_BOTTOM, LOWER_TOP};

/// The ordinal suffix's size against the day number's.
pub const SUFFIX_SCALE: f32 = 0.42;

/// One glyph's box on the tile, in px. The outline fills the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// Index into [`GLYPHS`].
    pub glyph: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The tile's inner box, after its edge padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Where each glyph of `month` over `digits` + `suffix` goes,
/// with `gap` px between the rows. `None` when a character has no outline.
#[must_use]
pub fn small_face(
    area: Area,
    gap: f32,
    month: &str,
    digits: &str,
    suffix: &str,
) -> Option<Vec<Placed>> {
    let row_h = ((area.h - gap) / 2.0).max(1.0);
    let top = Area { h: row_h, ..area };
    let bottom = Area {
        y: area.y + row_h + gap,
        h: row_h,
        ..area
    };
    let mut placed = row(top, &[(month, 1.0)])?;
    placed.extend(row(bottom, &[(digits, 1.0), (suffix, SUFFIX_SCALE)])?);
    Some(placed)
}

/// Lay `runs` (text, size against the row's) on one baseline,
/// the row's ink spanning `area`'s width and its figures `area`'s height.
fn row(area: Area, runs: &[(&str, f32)]) -> Option<Vec<Placed>> {
    let mut glyphs = Vec::new();
    for &(text, scale) in runs {
        for ch in text.chars() {
            glyphs.push((glyph_index(ch)?, scale));
        }
    }
    let (&(first, first_scale), &(last, last_scale)) = (glyphs.first()?, glyphs.last()?);

    // Pen positions in font units, each glyph at its run's scale.
    let mut pens = Vec::with_capacity(glyphs.len());
    let mut pen = 0.0;
    for &(index, scale) in &glyphs {
        pens.push(pen);
        pen += GLYPHS[index].advance * scale;
    }
    let ink_start = GLYPHS[first].ink_left * first_scale;
    let ink_end = pens.last().copied().unwrap_or_default() + GLYPHS[last].ink_right * last_scale;

    let sx = area.w / (ink_end - ink_start).max(1.0);
    let sy = area.h / (FIGURE_TOP - FIGURE_BOTTOM);
    let baseline = area.y + FIGURE_TOP * sy;

    Some(
        glyphs
            .iter()
            .zip(&pens)
            .map(|(&(index, scale), &pen)| {
                let Glyph { advance, lower, .. } = GLYPHS[index];
                let (frame_top, frame_bottom) = if lower {
                    (LOWER_TOP, LOWER_BOTTOM)
                } else {
                    (FIGURE_TOP, FIGURE_BOTTOM)
                };
                Placed {
                    glyph: index,
                    x: area.x + (pen - ink_start) * sx,
                    y: baseline - frame_top * scale * sy,
                    w: advance * scale * sx,
                    h: (frame_top - frame_bottom) * scale * sy,
                }
            })
            .collect(),
    )
}

fn glyph_index(ch: char) -> Option<usize> {
    GLYPHS.iter().position(|g| g.ch == ch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date_fmt::compact_parts;

    const TILE: Area = Area {
        x: 6.0,
        y: 6.0,
        w: 305.0,
        h: 226.0,
    };
    const GAP: f32 = 10.0;

    fn face(month: u8, day: u8) -> Vec<Placed> {
        let (m, d, s) = compact_parts(month, day);
        small_face(TILE, GAP, &m, &d, s).expect("every month and day has outlines")
    }

    /// Left and right edge of a placed glyph's ink.
    fn ink(p: &Placed) -> (f32, f32) {
        let g = GLYPHS[p.glyph];
        let sx = p.w / g.advance;
        (p.x + g.ink_left * sx, p.x + g.ink_right * sx)
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn every_date_of_the_year_has_outlines() {
        for month in 1..=12 {
            for day in 1..=31 {
                let (m, d, s) = compact_parts(month, day);
                assert!(
                    small_face(TILE, GAP, &m, &d, s).is_some(),
                    "{m} {d}{s} has a character without an outline"
                );
            }
        }
    }

    #[test]
    fn both_rows_span_the_width() {
        for (month, day) in [(12, 18), (9, 1), (5, 22), (11, 11), (2, 3)] {
            let placed = face(month, day);
            let month_len = compact_parts(month, day).0.chars().count();
            for row in [&placed[..month_len], &placed[month_len..]] {
                let left = ink(&row[0]).0;
                let right = ink(row.last().expect("a row has glyphs")).1;
                assert!(close(left, TILE.x), "{month}/{day} starts at {left}");
                assert!(
                    close(right, TILE.x + TILE.w),
                    "{month}/{day} ends at {right}"
                );
            }
        }
    }

    #[test]
    fn rows_split_the_height_and_stay_inside() {
        let placed = face(12, 18);
        let (month_row, day_row) = placed.split_at(3);
        let row_h = (TILE.h - GAP) / 2.0;
        assert!(
            month_row
                .iter()
                .all(|p| close(p.y, TILE.y) && close(p.h, row_h))
        );
        assert!(close(day_row[0].y, TILE.y + row_h + GAP));
        assert!(close(day_row[0].y + day_row[0].h, TILE.y + TILE.h));
        assert!(
            placed
                .iter()
                .all(|p| p.y >= TILE.y - 0.01 && p.y + p.h <= TILE.y + TILE.h + 0.01)
        );
    }

    #[test]
    fn suffix_is_smaller_on_the_numbers_baseline() {
        let placed = face(12, 18);
        let digit = placed[3];
        let suffix = placed[5];
        let baseline = |p: &Placed| {
            let g = GLYPHS[p.glyph];
            let (top, bottom) = if g.lower {
                (LOWER_TOP, LOWER_BOTTOM)
            } else {
                (FIGURE_TOP, FIGURE_BOTTOM)
            };
            p.y + p.h * top / (top - bottom)
        };
        assert!(close(baseline(&digit), baseline(&suffix)));
        let em = |p: &Placed| {
            let g = GLYPHS[p.glyph];
            let span = if g.lower {
                LOWER_TOP - LOWER_BOTTOM
            } else {
                FIGURE_TOP - FIGURE_BOTTOM
            };
            p.h / span
        };
        assert!(close(em(&suffix) / em(&digit), SUFFIX_SCALE));
        // Widened alike, so the suffix keeps the number's proportions.
        let stretch = |p: &Placed| p.w / GLYPHS[p.glyph].advance / em(p);
        assert!(close(stretch(&suffix), stretch(&digit)));
    }

    #[test]
    fn glyphs_do_not_overlap_within_a_row() {
        for (month, day) in [(12, 18), (5, 22), (9, 1)] {
            let placed = face(month, day);
            for pair in placed[..3].windows(2).chain(placed[3..].windows(2)) {
                assert!(
                    ink(&pair[0]).1 <= ink(&pair[1]).0,
                    "{month}/{day}: {pair:?}"
                );
            }
        }
    }

    #[test]
    fn unknown_characters_fall_back() {
        assert!(small_face(TILE, GAP, "", "18", "th").is_none());
        assert!(small_face(TILE, GAP, "DEC", "18", "xx").is_none());
    }
}
