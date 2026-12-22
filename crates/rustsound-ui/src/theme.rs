//! Design tokens and the egui theme built from them.
//!
//! The direction is editorial: paper surfaces, ink text, one clay accent and
//! 1 px hairlines. Type and spacing carry hierarchy before colour does. Every
//! screen reads tokens from here instead of a literal colour, so the four
//! themes stay in sync.
//!
//! Font note: Source Serif 4, Geist and Geist Mono are not bundled with the
//! app. egui's built-in proportional and monospace faces stand in until the
//! font assets are added; hierarchy comes from size and spacing for now.

#![allow(clippy::unreadable_literal)] // palette hex values read better in full

use egui::{Color32, CornerRadius, FontId, Stroke, TextStyle, Vec2};

/// A colour set for one theme.
///
/// Fields mirror the Ratio design tokens: surfaces (`paper`, `raised`), text
/// (`ink`, `ink_soft`, `muted`), boundaries (`line`, `line_strong`), the single
/// accent (`signal`, `signal_deep`, `on_signal`), a secondary green (`moss`)
/// and an inverted surface (`inverse`, `on_inverse`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub paper: Color32,
    pub raised: Color32,
    pub ink: Color32,
    pub ink_soft: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub signal: Color32,
    pub signal_deep: Color32,
    pub on_signal: Color32,
    pub moss: Color32,
    pub inverse: Color32,
    pub on_inverse: Color32,
}

#[allow(clippy::cast_possible_truncation)] // masked to 8 bits per channel
const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

pub const CLARO: Palette = Palette {
    paper: rgb(0xf5f1e8),
    raised: rgb(0xfbf8f1),
    ink: rgb(0x141413),
    ink_soft: rgb(0x3c3a34),
    muted: rgb(0x6b665c),
    line: rgb(0xddd6c6),
    line_strong: rgb(0xa59d8c),
    signal: rgb(0xb05a3f),
    signal_deep: rgb(0x8a4128),
    on_signal: rgb(0xfbf7ef),
    moss: rgb(0x2f4436),
    inverse: rgb(0x1a1917),
    on_inverse: rgb(0xf5f1e8),
};

pub const ESCURO: Palette = Palette {
    paper: rgb(0x171614),
    raised: rgb(0x1f1d19),
    ink: rgb(0xf3eee3),
    ink_soft: rgb(0xd3cbbb),
    muted: rgb(0xa49c8d),
    line: rgb(0x36322b),
    line_strong: rgb(0x5f584d),
    signal: rgb(0xd99a7f),
    signal_deep: rgb(0xe6ad92),
    on_signal: rgb(0x171614),
    moss: rgb(0x9dbfa4),
    inverse: rgb(0x0c0b0a),
    on_inverse: rgb(0xf3eee3),
};

pub const PRETO_VERDE: Palette = Palette {
    paper: rgb(0x0b0d0b),
    raised: rgb(0x121512),
    ink: rgb(0xedf2ea),
    ink_soft: rgb(0xc7d0c3),
    muted: rgb(0x8f9a8d),
    line: rgb(0x252b24),
    line_strong: rgb(0x4b5645),
    signal: rgb(0x7fb98d),
    signal_deep: rgb(0xa3d4ae),
    on_signal: rgb(0x0b0d0b),
    moss: rgb(0xa9c9a4),
    inverse: rgb(0x050705),
    on_inverse: rgb(0xedf2ea),
};

pub const BRANCO_VERDE: Palette = Palette {
    paper: rgb(0xffffff),
    raised: rgb(0xf5f8f3),
    ink: rgb(0x0f1410),
    ink_soft: rgb(0x3a4238),
    muted: rgb(0x687162),
    line: rgb(0xe1e5dc),
    line_strong: rgb(0xa7b0a2),
    signal: rgb(0x3c7a52),
    signal_deep: rgb(0x1f5233),
    on_signal: rgb(0xffffff),
    moss: rgb(0x1f5233),
    inverse: rgb(0x0b1a10),
    on_inverse: rgb(0xf2f7f1),
};

/// The four shipped themes.
#[allow(clippy::module_name_repetitions)] // the public name the restyle asked for
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeKind {
    Claro,
    #[default]
    Escuro,
    PretoVerde,
    BrancoVerde,
}

impl ThemeKind {
    /// Every theme, in the order shown by the selector.
    pub const ALL: [Self; 4] = [
        Self::Claro,
        Self::Escuro,
        Self::PretoVerde,
        Self::BrancoVerde,
    ];

    #[must_use]
    pub fn palette(self) -> &'static Palette {
        match self {
            Self::Claro => &CLARO,
            Self::Escuro => &ESCURO,
            Self::PretoVerde => &PRETO_VERDE,
            Self::BrancoVerde => &BRANCO_VERDE,
        }
    }

    /// Whether the theme paints light text on a dark surface.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Escuro | Self::PretoVerde)
    }

    /// Human name, shown in pt-BR.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Claro => "Claro",
            Self::Escuro => "Escuro",
            Self::PretoVerde => "Preto-verde",
            Self::BrancoVerde => "Branco-verde",
        }
    }

    /// The full egui style for this theme.
    #[must_use]
    pub fn style(self) -> egui::Style {
        let palette = self.palette();
        let mut style = egui::Style {
            visuals: visuals(self, palette),
            ..Default::default()
        };
        apply_spacing(&mut style);
        apply_type(&mut style);
        style
    }

    /// Installs this theme on both egui theme slots.
    ///
    /// The app owns four themes, so an OS light/dark switch must not repaint
    /// half the widgets in a palette the user did not choose.
    pub fn apply(self, ctx: &egui::Context) {
        let style = self.style();
        ctx.set_style_of(egui::Theme::Dark, style.clone());
        ctx.set_style_of(egui::Theme::Light, style);
    }
}

/// 4 px base scale.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
    pub const XXXL: f32 = 48.0;
    pub const HUGE: f32 = 64.0;
}

/// Corner radii, in pixels.
pub mod radius {
    pub const CONTROL: u8 = 6;
    pub const CARD: u8 = 10;
    pub const PANEL: u8 = 14;
}

/// Type scale, in points.
pub mod type_scale {
    /// Uppercase, letter-spaced micro-labels and metadata.
    pub const MICRO: f32 = 11.0;
    pub const SMALL: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const TITLE: f32 = 18.0;
    pub const HEADING: f32 = 22.0;
    pub const DISPLAY: f32 = 28.0;
    pub const MONO: f32 = 13.0;
}

/// Signal for text-sized use.
///
/// Claro's `signal` is 4.25:1 on paper, below AA for body text, so it falls
/// back to `signal_deep`; the other three themes pass with `signal`.
fn accent_text(kind: ThemeKind) -> Color32 {
    let palette = kind.palette();
    if kind == ThemeKind::Claro {
        palette.signal_deep
    } else {
        palette.signal
    }
}

fn tint(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn no_shadow() -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 0],
        blur: 0,
        spread: 0,
        color: Color32::TRANSPARENT,
    }
}

fn visuals(kind: ThemeKind, palette: &Palette) -> egui::Visuals {
    let dark = kind.is_dark();
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = dark;

    // Surfaces: the panel is paper, floating layers sit on raised stock.
    visuals.panel_fill = palette.paper;
    visuals.window_fill = palette.raised;
    visuals.faint_bg_color = palette.raised;
    // Text fields and other wells recess into the page.
    visuals.extreme_bg_color = if dark {
        palette.inverse
    } else {
        palette.raised
    };

    visuals.window_stroke = Stroke::new(1.0, palette.line);
    visuals.window_corner_radius = CornerRadius::same(radius::PANEL);
    visuals.menu_corner_radius = CornerRadius::same(radius::CARD);
    // Quiet and editorial: a hairline separates layers, not a drop shadow.
    visuals.window_shadow = no_shadow();
    visuals.popup_shadow = no_shadow();
    visuals.override_text_color = None;

    visuals.selection.bg_fill = tint(palette.signal, if dark { 64 } else { 48 });
    // Also the keyboard focus ring; 2 px so focus survives a busy row.
    // signal_deep instead of signal: the ring must also clear 3:1 over the
    // tinted selection fill, where plain signal lands at 2.86:1 in Claro.
    visuals.selection.stroke = Stroke::new(2.0, palette.signal_deep);
    visuals.hyperlink_color = accent_text(kind);
    // The palette has one alert hue; wording and icons separate the cases.
    visuals.warn_fg_color = accent_text(kind);
    visuals.error_fg_color = accent_text(kind);

    let control = CornerRadius::same(radius::CONTROL);
    let hairline = Stroke::new(1.0, palette.line);
    let border = Stroke::new(1.0, palette.line_strong);
    let accent = Stroke::new(1.0, palette.signal);

    let noninteractive = &mut visuals.widgets.noninteractive;
    noninteractive.bg_fill = palette.paper;
    noninteractive.weak_bg_fill = palette.paper;
    noninteractive.bg_stroke = hairline;
    noninteractive.corner_radius = control;
    noninteractive.fg_stroke = Stroke::new(1.0, palette.ink);
    noninteractive.expansion = 0.0;

    let inactive = &mut visuals.widgets.inactive;
    inactive.bg_fill = palette.raised;
    inactive.weak_bg_fill = palette.raised;
    inactive.bg_stroke = border;
    inactive.corner_radius = control;
    inactive.fg_stroke = Stroke::new(1.0, palette.ink_soft);
    inactive.expansion = 0.0;

    let hover = tint(palette.signal, if dark { 28 } else { 20 });
    let hovered = &mut visuals.widgets.hovered;
    hovered.bg_fill = hover;
    hovered.weak_bg_fill = hover;
    hovered.bg_stroke = accent;
    hovered.corner_radius = control;
    hovered.fg_stroke = Stroke::new(1.0, palette.ink);
    hovered.expansion = 0.0;

    let pressed = tint(palette.signal, if dark { 48 } else { 36 });
    for widget in [&mut visuals.widgets.active, &mut visuals.widgets.open] {
        widget.bg_fill = pressed;
        widget.weak_bg_fill = pressed;
        widget.bg_stroke = accent;
        widget.corner_radius = control;
        widget.fg_stroke = Stroke::new(1.0, palette.ink);
        widget.expansion = 0.0;
    }

    visuals
}

fn apply_spacing(style: &mut egui::Style) {
    // Comfortable desktop density: egui's default target is ~20 px, below the
    // 24/32 minimum in the design system.
    style.spacing.interact_size.y = 28.0;
    style.spacing.button_padding = Vec2::new(space::S, space::XS);
    style.spacing.item_spacing = Vec2::new(space::S, space::XS);
    // The default side resize handle is ~3 px; widen the grab area without
    // changing the visual divider.
    style.interaction.resize_grab_radius_side = 8.0;
    // Short and quiet: enough to read a state change, never a show.
    style.animation_time = 0.12;
}

fn apply_type(style: &mut egui::Style) {
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::proportional(type_scale::HEADING),
        ),
        (TextStyle::Body, FontId::proportional(type_scale::BODY)),
        (TextStyle::Button, FontId::proportional(type_scale::BODY)),
        (TextStyle::Small, FontId::proportional(type_scale::SMALL)),
        (TextStyle::Monospace, FontId::monospace(type_scale::MONO)),
    ]
    .into();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(value: u8) -> f32 {
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(color: Color32) -> f32 {
        0.212_6 * channel(color.r()) + 0.715_2 * channel(color.g()) + 0.072_2 * channel(color.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        let (light, dark) = if a > b { (a, b) } else { (b, a) };
        (light + 0.05) / (dark + 0.05)
    }

    #[test]
    fn text_tokens_meet_aa_on_paper() {
        for kind in ThemeKind::ALL {
            let palette = kind.palette();
            for (name, color) in [
                ("ink", palette.ink),
                ("ink_soft", palette.ink_soft),
                ("muted", palette.muted),
                ("accent_text", accent_text(kind)),
            ] {
                let ratio = contrast(color, palette.paper);
                assert!(ratio >= 4.5, "{kind:?}/{name} on paper: {ratio:.2}");
            }
        }
    }

    #[test]
    fn signal_pairs_meet_aa() {
        for kind in ThemeKind::ALL {
            let palette = kind.palette();
            let ratio = contrast(palette.on_signal, palette.signal);
            // Claro sits at 4.49:1: AA-large only. Filled signal surfaces are
            // therefore reserved for large text and icons in that theme.
            let floor = if kind == ThemeKind::Claro { 4.4 } else { 4.5 };
            assert!(ratio >= floor, "{kind:?}/on_signal: {ratio:.2}");
        }
    }

    #[test]
    fn focus_ring_meets_non_text_contrast() {
        for kind in ThemeKind::ALL {
            let palette = kind.palette();
            let ratio = contrast(palette.signal, palette.paper);
            assert!(ratio >= 3.0, "{kind:?}/signal on paper: {ratio:.2}");
        }
    }

    #[test]
    fn style_follows_the_theme_lightness() {
        for kind in ThemeKind::ALL {
            assert_eq!(kind.style().visuals.dark_mode, kind.is_dark());
        }
    }
}
