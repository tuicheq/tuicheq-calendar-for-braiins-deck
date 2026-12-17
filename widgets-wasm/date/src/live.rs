//! Host entry points: one face, refreshed across midnight and timezone changes.

use bmc_wasm_sdk::{
    Building, HostClock as _, SystemTime, Tz, Widget, center, props, render_ui, request_frame,
    request_frame_after, style, system, text, widget, widget_size, FontWeight, WHITE, BLACK,
};

use crate::render;

struct DateWidget;

impl DateWidget {
    fn today_parts() -> (u8, u8) {
        let now = SystemTime::now();
        let local = system::current()
            .timezone()
            .map(Tz::from_runtime)
            .and_then(|tz| now.local(&tz))
            .unwrap_or_else(|| now.utc());
        (local.month, local.day)
    }
}

#[widget]
impl Widget for DateWidget {
    fn init(_: &Building<Self>) -> Self {
        Self
    }

    fn render(&mut self, _delta_ms: u32) {
        let ws = widget_size();
        let (month, day) = Self::today_parts();
        let root = if month == 0 || day == 0 {
            center(
                props!(background: BLACK),
                [text(
                    "--",
                    style!(size: 64, weight: FontWeight::BOLD, color: WHITE),
                )],
            )
        } else {
            render::face(ws, month, day)
        };
        let _ = render_ui(ws.width, ws.height, root);
        // Date only changes at midnight; a one-minute tick is enough and
        // also recovers after NTP / timezone corrections without waiting
        // for a long precomputed sleep.
        request_frame_after(60_000);
    }

    fn on_system_update(&mut self) {
        request_frame();
    }
}
