//! RustObs's own color card ("Mint Night") — deliberately not OBS's default
//! dark gray. Everything the UI paints comes from here so the whole theme is
//! a single module to re-skin.

use gpui::{Hsla, hsla};

/// Deep graphite-blue window background.
pub const BG_WINDOW: Hsla = hsla(0.64, 0.22, 0.085, 1.0);
/// Panel card background.
pub const BG_PANEL: Hsla = hsla(0.63, 0.16, 0.125, 1.0);
/// List row background (resting).
pub const BG_ROW: Hsla = hsla(0.62, 0.12, 0.165, 1.0);
/// Active/selected row — mint-tinted.
pub const BG_ROW_ACTIVE: Hsla = hsla(0.49, 0.34, 0.185, 1.0);
/// Preview canvas.
pub const BG_PREVIEW: Hsla = hsla(0.66, 0.30, 0.04, 1.0);
/// Status bar.
pub const BG_STATUS: Hsla = hsla(0.64, 0.18, 0.10, 1.0);
/// Meter track.
pub const BG_TRACK: Hsla = hsla(0.62, 0.10, 0.20, 1.0);

/// Primary accent — mint (buttons, selection, focus rings).
pub const ACCENT: Hsla = hsla(0.46, 0.72, 0.58, 1.0);
/// Text on top of ACCENT.
pub const ACCENT_TEXT: Hsla = hsla(0.60, 0.45, 0.10, 1.0);
/// Secondary accent — amber (recording, warnings).
pub const AMBER: Hsla = hsla(0.09, 0.95, 0.58, 1.0);
/// Danger — "stop" red-pink.
pub const DANGER: Hsla = hsla(0.98, 0.72, 0.60, 1.0);

/// Primary text.
pub const TEXT: Hsla = hsla(0.60, 0.18, 0.90, 1.0);
/// Dimmed text.
pub const TEXT_DIM: Hsla = hsla(0.60, 0.08, 0.55, 1.0);
/// Hairline borders.
pub const BORDER: Hsla = hsla(0.62, 0.12, 0.26, 1.0);

/// Meter fill (normal).
pub const METER: Hsla = hsla(0.46, 0.70, 0.55, 1.0);
/// Meter fill (hot, >80%).
pub const METER_HOT: Hsla = hsla(0.09, 0.90, 0.55, 1.0);

/// Fully transparent (used for inactive menu-bar label backgrounds).
pub const TRANSPARENT: Hsla = hsla(0.0, 0.0, 0.0, 0.0);
