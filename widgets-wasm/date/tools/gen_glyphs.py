#!/usr/bin/env python3
"""Generate the small face's glyph outlines from Braiins Deck Sans Bold.

    python3 tools/gen_glyphs.py ../../assets/fonts/BraiinsDeckSans-Bold.otf

Writes one SVG per character under assets/glyphs/ and src/glyphs.rs with
each glyph's advance and ink extent, so the small face can widen the
outlines across the tile without the host's text shaper.

Every SVG spans its glyph's advance horizontally and one frame vertically:
capitals and digits share FIGURE_TOP..FIGURE_BOTTOM, lowercase letters
LOWER_TOP..LOWER_BOTTOM, so glyphs of a group line up on one baseline.
Outlines wind counter-clockwise on screen and holes clockwise, as
`include_svg!` asks.
"""

import sys
from pathlib import Path

from fontTools.pens.basePen import BasePen
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.reverseContourPen import ReverseContourPen
from fontTools.ttLib import TTFont

MONTHS = "JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC"
UPPER = sorted(set(MONTHS.replace(" ", "")))
DIGITS = list("0123456789")
LOWER = sorted(set("stndrh"))

ROOT = Path(__file__).resolve().parent.parent


def file_name(ch):
    if ch.isdigit():
        return f"digit-{ch}.svg"
    return f"{'upper' if ch.isupper() else 'lower'}-{ch.lower()}.svg"


def contours(recording):
    out, cur = [], []
    for op, args in recording.value:
        cur.append((op, args))
        if op in ("closePath", "endPath"):
            out.append(cur)
            cur = []
    if cur:
        out.append(cur)
    return out


def flatten(contour):
    """Points along a contour, curves sampled, in font units (y up)."""
    pts, last = [], None
    for op, args in contour:
        if op == "moveTo":
            last = args[0]
            pts.append(last)
        elif op == "lineTo":
            last = args[0]
            pts.append(last)
        elif op == "curveTo":
            (c1, c2, end), p0 = args, last
            for i in range(1, 9):
                t = i / 8
                u = 1 - t
                pts.append(
                    tuple(
                        u**3 * p0[k] + 3 * u * u * t * c1[k] + 3 * u * t * t * c2[k] + t**3 * end[k]
                        for k in (0, 1)
                    )
                )
            last = end
        elif op == "qCurveTo":
            for p in args:
                pts.append(p)
            last = args[-1]
    return pts


def area(pts):
    """Shoelace area in font units: positive runs counter-clockwise with y up."""
    return 0.5 * sum(
        pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1]
        for i in range(len(pts))
    )


def inside(pt, poly):
    x, y = pt
    hit = False
    for i in range(len(poly)):
        (x0, y0), (x1, y1) = poly[i], poly[(i + 1) % len(poly)]
        if (y0 > y) != (y1 > y) and x < x0 + (y - y0) * (x1 - x0) / (y1 - y0):
            hit = not hit
    return hit


class SvgPathPen(BasePen):
    """SVG path data with y flipped so the frame's top is y = 0."""

    def __init__(self, top):
        super().__init__(None)
        self.top = top
        self.parts = []

    def _p(self, pt):
        x, y = pt
        return f"{round(x, 2):g} {round(self.top - y, 2):g}"

    def _moveTo(self, pt):
        self.parts.append(f"M{self._p(pt)}")

    def _lineTo(self, pt):
        self.parts.append(f"L{self._p(pt)}")

    def _curveToOne(self, p1, p2, p3):
        self.parts.append(f"C{self._p(p1)} {self._p(p2)} {self._p(p3)}")

    def _closePath(self):
        self.parts.append("Z")

    def d(self):
        return "".join(self.parts)


def outline(glyph_set, name, top):
    rec = RecordingPen()
    glyph_set[name].draw(rec)
    cs = contours(rec)
    polys = [flatten(c) for c in cs]
    pen = SvgPathPen(top)
    for i, c in enumerate(cs):
        depth = sum(1 for j, p in enumerate(polys) if j != i and inside(polys[i][0], p))
        # Drawing a glyph upright on screen keeps its visual turning direction,
        # so an outline counter-clockwise on screen is counter-clockwise here.
        want_ccw_font = depth % 2 == 0
        replay = RecordingPen()
        replay.value = c
        if (area(polys[i]) > 0) != want_ccw_font:
            replay.replay(ReverseContourPen(pen))
        else:
            replay.replay(pen)
    return pen.d()


def main():
    font = TTFont(sys.argv[1])
    cmap, glyph_set, hmtx = font.getBestCmap(), font.getGlyphSet(), font["hmtx"]

    def bounds(ch):
        pen = BoundsPen(glyph_set)
        glyph_set[cmap[ord(ch)]].draw(pen)
        return pen.bounds

    figure = UPPER + DIGITS
    figure_top = max(bounds(c)[3] for c in figure)
    figure_bottom = min(bounds(c)[1] for c in figure)
    lower_top = max(bounds(c)[3] for c in LOWER)
    lower_bottom = min(bounds(c)[1] for c in LOWER)

    out_dir = ROOT / "assets" / "glyphs"
    out_dir.mkdir(parents=True, exist_ok=True)
    entries = []
    for ch in figure + LOWER:
        lower = ch in LOWER
        top, bottom = (lower_top, lower_bottom) if lower else (figure_top, figure_bottom)
        name = cmap[ord(ch)]
        advance = hmtx[name][0]
        x_min, _, x_max, _ = bounds(ch)
        d = outline(glyph_set, name, top)
        (out_dir / file_name(ch)).write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {advance} {top - bottom}">\n'
            f'  <path fill="#ffffff" d="{d}"/>\n'
            "</svg>\n"
        )
        entries.append((ch, advance, x_min, x_max, lower))

    rows = "\n".join(
        f"    Glyph {{ ch: '{ch}', advance: {adv:.1f}, ink_left: {lo:.1f}, ink_right: {hi:.1f}, lower: {str(lw).lower()} }},"
        for ch, adv, lo, hi, lw in entries
    )
    svgs = "\n".join(f'    include_svg!("assets/glyphs/{file_name(ch)}"),' for ch, *_ in entries)
    (ROOT / "src" / "glyphs.rs").write_text(
        f"""// AUTO-GENERATED by `tools/gen_glyphs.py` from Braiins Deck Sans Bold.
// Do not edit by hand; re-run the script instead.

//! Braiins Deck Sans Bold outlines for the small face, in font units (1000 per em, y up).

/// One character's outline metrics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {{
    pub ch: char,
    pub advance: f32,
    pub ink_left: f32,
    pub ink_right: f32,
    /// Framed by [`LOWER_TOP`]..[`LOWER_BOTTOM`] rather than the figure frame.
    pub lower: bool,
}}

/// Top and bottom of the frame capitals and digits are drawn in.
pub const FIGURE_TOP: f32 = {figure_top:.1f};
pub const FIGURE_BOTTOM: f32 = {figure_bottom:.1f};
/// Top and bottom of the frame lowercase letters are drawn in.
pub const LOWER_TOP: f32 = {lower_top:.1f};
pub const LOWER_BOTTOM: f32 = {lower_bottom:.1f};

pub const GLYPHS: [Glyph; {len(entries)}] = [
{rows}
];

/// Outlines in [`GLYPHS`] order.
#[cfg(target_arch = "wasm32")]
pub const OUTLINES: [bmc_wasm_sdk::Svg; {len(entries)}] = [
{svgs.replace('include_svg!', 'bmc_wasm_sdk::include_svg!')}
];
"""
    )


if __name__ == "__main__":
    main()
