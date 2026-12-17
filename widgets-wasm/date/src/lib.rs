//! Date widget — month and day filling the face.

mod date_fmt;

#[cfg(target_arch = "wasm32")]
mod live;
#[cfg(target_arch = "wasm32")]
mod render;
