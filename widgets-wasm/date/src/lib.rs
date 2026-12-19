//! Date widget — month and day filling the face.

mod date_fmt;
#[cfg_attr(
    not(any(target_arch = "wasm32", test)),
    expect(dead_code, reason = "drawn by the wasm-only render module")
)]
mod glyphs;
#[cfg_attr(
    not(any(target_arch = "wasm32", test)),
    expect(dead_code, reason = "drawn by the wasm-only render module")
)]
mod stretch;

#[cfg(target_arch = "wasm32")]
mod live;
#[cfg(target_arch = "wasm32")]
mod render;
