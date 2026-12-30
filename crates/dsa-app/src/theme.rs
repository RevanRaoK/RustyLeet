//! Full Dota 2 theme tokens (spec §6.1) and WCAG contrast helpers.

use std::sync::Arc;

use gpui_kit::{BoxShadow, FontFeatures, Rgba, px};
use serde::{Deserialize, Serialize};

pub const FONT_DISPLAY: &str = "Bricolage Grotesque";
pub const FONT_SANS: &str = "IBM Plex Sans";
pub const FONT_MONO: &str = "JetBrains Mono";
#[cfg(test)]
pub const MIN_FONT_PX: f32 = 12.0;

/// Shared OpenType features: disable contextual ligatures and enable tabular digits.
pub fn font_features() -> FontFeatures {
    FontFeatures(Arc::new(vec![
        (String::from("calt"), 0),
        (String::from("liga"), 0),
        (String::from("clig"), 0),
        (String::from("tnum"), 1),
    ]))
}

/// 2px focus ring in the accent text token (≥3:1 on both themes).
pub fn focus_ring(color: Rgba) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), color.into()).spread_radius(px(2.))]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeTokens {
    pub bg: u32,
    pub bg_rail: u32,
    pub surface: u32,
    pub surface_2: u32,
    pub surface_code: u32,
    pub line: u32,
    pub control_border: u32,
    pub ink: u32,
    pub ink_secondary: u32,
    pub ink_muted: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub warn: u32,
    pub success: u32,
    pub danger: u32,
    pub heatmap: [u32; 5],
}

impl ThemeMode {
    pub fn tokens(self) -> ThemeTokens {
        match self {
            ThemeMode::Dark => ThemeTokens {
                bg: 0x181818,
                bg_rail: 0x121212,
                surface: 0x232323,
                surface_2: 0x2D2D2D,
                surface_code: 0x101010,
                line: 0x353535,
                control_border: 0x7D7D7D,
                ink: 0xF4F1EC,
                ink_secondary: 0xBEB9B2,
                ink_muted: 0x9E9992,
                accent: 0xBF2E1A,
                accent_text: 0xF0715E,
                warn: 0xE7A34B,
                success: 0x34D399,
                danger: 0xFCA5A5,
                heatmap: [0x2B2B2B, 0x4F1912, 0x852619, 0xBF2E1A, 0xE7A34B],
            },
            ThemeMode::Light => ThemeTokens {
                bg: 0xF6F4F1,
                bg_rail: 0xEDEAE5,
                surface: 0xFFFFFF,
                surface_2: 0xEFECE7,
                surface_code: 0xFAF9F7,
                line: 0xDAD4CC,
                control_border: 0x736B62,
                ink: 0x1A1A1A,
                ink_secondary: 0x4B4640,
                ink_muted: 0x615A52,
                accent: 0xB42B18,
                accent_text: 0x992313,
                warn: 0x8F5405,
                success: 0x15803D,
                danger: 0x991B1B,
                heatmap: [0xE9E3DC, 0xF4C3BC, 0xDF7E70, 0xBF2E1A, 0x7F1D10],
            },
        }
    }
}

/// Split an `0xRRGGBB` token into its 8-bit channels.
pub fn rgb(hex: u32) -> (u8, u8, u8) {
    (
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

#[cfg(test)]
fn channel_luminance(channel: u8) -> f32 {
    let value = f32::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
fn relative_luminance(hex: u32) -> f32 {
    let (r, g, b) = rgb(hex);
    0.2126 * channel_luminance(r) + 0.7152 * channel_luminance(g) + 0.0722 * channel_luminance(b)
}

/// WCAG 2.1 contrast ratio between two `0xRRGGBB` colors.
#[cfg(test)]
pub fn contrast_ratio(a: u32, b: u32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Alpha-composite `tint` over an opaque `base` into an opaque `0xRRGGBB`.
pub fn flatten_alpha(tint: u32, base: u32, alpha: f32) -> u32 {
    let alpha = alpha.clamp(0.0, 1.0);
    let (tr, tg, tb) = rgb(tint);
    let (br, bg, bb) = rgb(base);
    let mix = |front: u8, back: u8| -> u32 {
        (f32::from(front) * alpha + f32::from(back) * (1.0 - alpha)).round() as u32
    };
    (mix(tr, br) << 16) | (mix(tg, bg) << 8) | mix(tb, bb)
}

/// Contrast of `text` over a semitransparent `tint` composited on `base`.
#[cfg(test)]
pub fn contrast_ratio_alpha(text: u32, tint: u32, alpha: f32, base: u32) -> f32 {
    contrast_ratio(text, flatten_alpha(tint, base, alpha))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark_tokens() -> ThemeTokens {
        ThemeTokens {
            bg: 0x181818,
            bg_rail: 0x121212,
            surface: 0x232323,
            surface_2: 0x2D2D2D,
            surface_code: 0x101010,
            line: 0x353535,
            control_border: 0x7D7D7D,
            ink: 0xF4F1EC,
            ink_secondary: 0xBEB9B2,
            ink_muted: 0x9E9992,
            accent: 0xBF2E1A,
            accent_text: 0xF0715E,
            warn: 0xE7A34B,
            success: 0x34D399,
            danger: 0xFCA5A5,
            heatmap: [0x2B2B2B, 0x4F1912, 0x852619, 0xBF2E1A, 0xE7A34B],
        }
    }

    fn light_tokens() -> ThemeTokens {
        ThemeTokens {
            bg: 0xF6F4F1,
            bg_rail: 0xEDEAE5,
            surface: 0xFFFFFF,
            surface_2: 0xEFECE7,
            surface_code: 0xFAF9F7,
            line: 0xDAD4CC,
            control_border: 0x736B62,
            ink: 0x1A1A1A,
            ink_secondary: 0x4B4640,
            ink_muted: 0x615A52,
            accent: 0xB42B18,
            accent_text: 0x992313,
            warn: 0x8F5405,
            success: 0x15803D,
            danger: 0x991B1B,
            heatmap: [0xE9E3DC, 0xF4C3BC, 0xDF7E70, 0xBF2E1A, 0x7F1D10],
        }
    }

    #[test]
    fn theme_mode_defaults_dark_and_serializes_lowercase() {
        assert_eq!(ThemeMode::default(), ThemeMode::Dark);
        assert_eq!(serde_json::to_string(&ThemeMode::Dark).unwrap(), "\"dark\"");
        assert_eq!(
            serde_json::to_string(&ThemeMode::Light).unwrap(),
            "\"light\""
        );
        let dark: ThemeMode = serde_json::from_str("\"dark\"").unwrap();
        assert_eq!(dark, ThemeMode::Dark);
        let light: ThemeMode = serde_json::from_str("\"light\"").unwrap();
        assert_eq!(light, ThemeMode::Light);
    }

    #[test]
    fn tokens_match_spec_hex_values() {
        assert_eq!(ThemeMode::Dark.tokens(), dark_tokens());
        assert_eq!(ThemeMode::Light.tokens(), light_tokens());
    }

    #[test]
    fn typography_constants_match_spec() {
        assert_eq!(FONT_DISPLAY, "Bricolage Grotesque");
        assert_eq!(FONT_SANS, "IBM Plex Sans");
        assert_eq!(FONT_MONO, "JetBrains Mono");
        assert_eq!(MIN_FONT_PX, 12.0);
    }

    #[test]
    fn rgb_splits_hex_channels() {
        assert_eq!(rgb(0x181818), (0x18, 0x18, 0x18));
        assert_eq!(rgb(0xF0715E), (0xF0, 0x71, 0x5E));
        assert_eq!(rgb(0xFFFFFF), (0xFF, 0xFF, 0xFF));
    }

    #[test]
    fn contrast_ratio_bounds_and_known_pair() {
        assert!((contrast_ratio(0xFFFFFF, 0x000000) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(0x123456, 0x123456) - 1.0).abs() < 0.001);
        assert!(
            (contrast_ratio(0xFFFFFF, 0x000000) - contrast_ratio(0x000000, 0xFFFFFF)).abs() < 0.001
        );
    }

    fn assert_contrast(tokens: &ThemeTokens) {
        let ratio = |fg: u32, bg: u32| contrast_ratio(fg, bg);
        assert!(
            ratio(tokens.ink, tokens.bg) >= 7.0,
            "ink/bg = {}",
            ratio(tokens.ink, tokens.bg)
        );
        for (name, fg) in [
            ("ink_secondary", tokens.ink_secondary),
            ("ink_muted", tokens.ink_muted),
            ("accent_text", tokens.accent_text),
            ("warn", tokens.warn),
            ("success", tokens.success),
            ("danger", tokens.danger),
        ] {
            let r = ratio(fg, tokens.bg);
            assert!(r >= 4.5, "{name}/bg = {r}");
        }
        let accent_ink = ratio(0xFFFFFF, tokens.accent);
        assert!(accent_ink >= 4.5, "white/accent = {accent_ink}");
        let border = ratio(tokens.control_border, tokens.surface);
        assert!(border >= 3.0, "control_border/surface = {border}");
    }

    #[test]
    fn dark_theme_passes_contrast_thresholds() {
        assert_contrast(&ThemeMode::Dark.tokens());
    }

    #[test]
    fn light_theme_passes_contrast_thresholds() {
        assert_contrast(&ThemeMode::Light.tokens());
    }

    #[test]
    fn font_features_disable_ligatures_and_enable_tabular_numbers() {
        let features = font_features();
        let list = features.tag_value_list();
        for (tag, value) in [("calt", 0), ("liga", 0), ("clig", 0), ("tnum", 1)] {
            assert!(
                list.iter()
                    .any(|(name, actual)| name == tag && *actual == value),
                "missing feature {tag}={value} in {list:?}"
            );
        }
    }

    #[test]
    fn flatten_alpha_and_composite_contrast_helpers() {
        assert_eq!(flatten_alpha(0xFFFFFF, 0x000000, 0.5), 0x808080);
        assert_eq!(flatten_alpha(0x000000, 0xFFFFFF, 0.0), 0xFFFFFF);
        assert_eq!(flatten_alpha(0x123456, 0xABCDEF, 1.0), 0x123456);

        // The old Light-mode soft tint failed AA; an opaque surface chip clears it.
        let light = ThemeMode::Light.tokens();
        let soft = contrast_ratio_alpha(light.success, light.success, 0.12, light.surface_2);
        assert!(soft < 4.5, "expected soft tint regression, got {soft}");
        assert!(contrast_ratio(light.success, light.surface) >= 4.5);
    }

    #[test]
    fn changed_badges_pass_contrast_over_all_parent_backgrounds() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let t = mode.tokens();
            let parents = [
                ("bg", t.bg),
                ("bg_rail", t.bg_rail),
                ("surface", t.surface),
                ("surface_2", t.surface_2),
            ];
            for (parent_name, parent) in parents {
                for (name, fg) in [
                    ("ink", t.ink),
                    ("ink_secondary", t.ink_secondary),
                    ("ink_muted", t.ink_muted),
                ] {
                    let ratio = contrast_ratio(fg, parent);
                    assert!(
                        ratio >= 4.5,
                        "{mode:?} {name}/{parent_name} = {ratio} < 4.5"
                    );
                }
                for (name, fg) in [
                    ("difficulty-easy", t.success),
                    ("difficulty-medium", t.warn),
                    ("difficulty-hard", t.danger),
                    ("premium-badge", t.warn),
                    ("resolved-badge", t.success),
                    ("sidebar-adv", t.warn),
                    ("lesson-adv", t.warn),
                    ("run-pass", t.success),
                    ("run-fail", t.danger),
                    ("error-banner", t.danger),
                ] {
                    // All tinted pills/badges render on an opaque surface chip.
                    let effective_bg = flatten_alpha(t.surface, parent, 1.0);
                    let ratio = contrast_ratio(fg, effective_bg);
                    assert!(
                        ratio >= 4.5,
                        "{mode:?} {name} over {parent_name} = {ratio} < 4.5"
                    );
                }
            }
            for (name, fg, tint, alpha, base) in [
                ("sidebar-active", t.accent_text, t.accent, 0.20, t.bg_rail),
                (
                    "sidebar-active-hover",
                    t.accent_text,
                    t.accent,
                    0.25,
                    t.bg_rail,
                ),
                ("active-code-ink", t.ink, t.accent, 0.18, t.surface_code),
                (
                    "active-code-lineno",
                    t.accent_text,
                    t.accent,
                    0.18,
                    t.surface_code,
                ),
            ] {
                let ratio = contrast_ratio_alpha(fg, tint, alpha, base);
                assert!(
                    ratio >= 4.5,
                    "{mode:?} {name} composite contrast = {ratio} < 4.5"
                );
            }
        }
    }
}
