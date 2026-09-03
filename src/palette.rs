//! Project colors. HUD accent is sampled from the gameplay reference.

use bevy::prelude::Color;

/// HUD (`#8F653F`) from `Documents/references/gameplay-3d.png`.
pub const HUD: Color = Color::srgb_u8(0x8F, 0x65, 0x3F);

pub const BLACK: Color = Color::BLACK;
pub const TRANSPARENT: Color = Color::NONE;

pub const TITLE: Color = Color::srgb(0.96, 0.94, 0.90);
pub const TEXT: Color = Color::srgba(0.82, 0.80, 0.74, 0.82);
pub const TEXT_HOVER: Color = Color::srgb(0.98, 0.94, 0.86);
pub const HOVER_FILL: Color = Color::srgba(0.05, 0.04, 0.03, 0.35);

pub const OVERLAY: Color = Color::srgba(0.0, 0.0, 0.0, 0.62);
pub const OVERLAY_MID: Color = Color::srgba(0.0, 0.0, 0.0, 0.28);
pub const OVERLAY_FADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);
