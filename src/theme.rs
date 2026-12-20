//! Design tokens shared by every screen.

#![allow(dead_code)]

use egui::Color32;

/// Height of the custom header row, in points.
pub const HEADER_HEIGHT: f32 = 43.5;

/// Horizontal space reserved for the macOS traffic lights.
pub const TRAFFIC_LIGHTS_INSET: f32 = 68.0;

pub const BG: Color32 = Color32::from_rgb(28, 28, 30);
pub const PANEL: Color32 = Color32::from_rgb(36, 36, 38);
pub const HOVER: Color32 = Color32::from_rgb(46, 46, 48);
pub const BORDER: Color32 = Color32::from_rgb(54, 54, 56);
pub const TEXT: Color32 = Color32::from_rgb(235, 235, 238);
pub const MUTED: Color32 = Color32::from_rgb(150, 150, 155);
pub const SELECTED: Color32 = Color32::from_rgb(10, 132, 255);
pub const ACCENT: Color32 = Color32::from_rgb(10, 132, 255);
