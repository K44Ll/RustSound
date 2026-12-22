//! Accessibility helpers shared by every screen.
//!
//! Contrast uses the same WCAG relative-luminance maths as the theme tests, so
//! a palette edit that breaks AA fails in one place. Focus helpers exist
//! because egui keeps keyboard focus in memory: a dialog that closes must hand
//! focus back to the control that opened it, or the keyboard user is lost.

use egui::{Color32, Id, Response, Role, Ui, WidgetInfo};

/// WCAG relative luminance of a colour.
#[must_use]
pub fn relative_luminance(color: Color32) -> f32 {
    fn channel(value: u8) -> f32 {
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.212_6 * channel(color.r()) + 0.715_2 * channel(color.g()) + 0.072_2 * channel(color.b())
}

/// WCAG contrast ratio between two opaque colours, from 1.0 to 21.0.
#[must_use]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}

/// Flattens a translucent colour onto an opaque background.
///
/// Selected and hovered surfaces are alpha tints, so their real contrast is
/// only known after compositing them over the panel behind them.
#[must_use]
pub fn composite_over(foreground: Color32, background: Color32) -> Color32 {
    let alpha = f32::from(foreground.a()) / 255.0;
    let mix = |fg: u8, bg: u8| {
        let value = (f32::from(fg) * alpha + f32::from(bg) * (1.0 - alpha)).round();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let value = value.clamp(0.0, 255.0) as u8;
        value
    };
    Color32::from_rgb(
        mix(foreground.r(), background.r()),
        mix(foreground.g(), background.g()),
        mix(foreground.b(), background.b()),
    )
}

/// How a contrast ratio reads against WCAG 2.2 AA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContrastLevel {
    /// 4.5:1 or better: every text size.
    Aa,
    /// 3:1 or better: large text and non-text graphics only.
    AaLarge,
    /// Below 3:1.
    Fail,
}

/// Classifies a text contrast ratio.
#[must_use]
pub fn text_contrast(ratio: f32) -> ContrastLevel {
    if ratio >= 4.5 {
        ContrastLevel::Aa
    } else if ratio >= 3.0 {
        ContrastLevel::AaLarge
    } else {
        ContrastLevel::Fail
    }
}

/// Whether a ratio meets the 3:1 minimum for UI components and graphics.
#[must_use]
pub fn non_text_contrast(ratio: f32) -> bool {
    ratio >= 3.0
}

impl ContrastLevel {
    /// Short pt-BR label for the settings surface.
    #[must_use]
    pub const fn label_pt_br(self) -> &'static str {
        match self {
            Self::Aa => "AA",
            Self::AaLarge => "AA (texto grande)",
            Self::Fail => "Abaixo de AA",
        }
    }
}

/// Formats a ratio with the pt-BR decimal comma.
#[must_use]
pub fn format_ratio(ratio: f32) -> String {
    format!("{ratio:.2}").replace('.', ",")
}

/// An icon-only button that still has an accessible name and a tooltip.
///
/// The text is not drawn, so the glyph stays compact, but AccessKit and the
/// hover hint receive the real action name.
#[must_use]
pub fn icon_button(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let response = ui.button(icon);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_text(name)
}

/// Gives a custom-painted or composite widget the name a screen reader reads.
///
/// egui only derives a name from widgets it draws itself; a row made from
/// `Ui::interact` is anonymous without this.
pub fn name_widget(response: &Response, name: &str) {
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
}

/// The widget that had focus before a dialog opened, so it can get it back.
#[derive(Clone, Copy, Debug, Default)]
pub struct FocusReturn {
    previous: Option<Id>,
}

impl FocusReturn {
    /// Remembers the currently focused widget.
    #[must_use]
    pub fn capture(ctx: &egui::Context) -> Self {
        Self {
            previous: ctx.memory(|memory| memory.focused()),
        }
    }

    /// Hands focus back to the remembered widget, once.
    pub fn restore(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.previous.take() {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }
}

/// What a modal returned: the content's value and whether it asked to close.
#[derive(Clone, Copy, Debug)]
pub struct DialogOutput<R> {
    pub inner: R,
    pub closed: bool,
}

/// Draws a modal and reports Escape, backdrop clicks and the content's value.
///
/// `egui::Modal` owns the input capture while it is open; the caller owns the
/// open flag and the focus restore, which this helper deliberately leaves out
/// so a dialog can be reopened without losing the original focus target.
#[must_use]
pub fn modal<R>(
    ctx: &egui::Context,
    id: Id,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> DialogOutput<R> {
    let response = egui::Modal::new(id).show(ctx, add_contents);
    // Read the flag before moving `inner` out of the response.
    let closed = response.should_close();
    DialogOutput {
        inner: response.inner,
        closed,
    }
}

/// Turns egui's transitions off (or back on) for "reduce motion".
///
/// egui does not read the OS setting, so the app has to forward it. The 0.12 s
/// default mirrors `theme.rs`'s `animation_time`.
pub fn apply_reduced_motion(ctx: &egui::Context, reduce: bool) {
    ctx.all_styles_mut(|style| {
        style.animation_time = if reduce { 0.0 } else { 0.12 };
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemeKind;

    #[test]
    fn contrast_levels_follow_wcag_thresholds() {
        assert_eq!(text_contrast(4.5), ContrastLevel::Aa);
        assert_eq!(text_contrast(4.49), ContrastLevel::AaLarge);
        assert_eq!(text_contrast(3.0), ContrastLevel::AaLarge);
        assert_eq!(text_contrast(2.99), ContrastLevel::Fail);
        assert!(non_text_contrast(3.0));
        assert!(!non_text_contrast(2.99));
    }

    #[test]
    fn text_tokens_meet_aa_on_paper_and_raised() {
        for kind in ThemeKind::ALL {
            let style = kind.style();
            let palette = kind.palette();
            for (name, foreground) in [
                ("ink", palette.ink),
                ("ink_soft", palette.ink_soft),
                ("muted", palette.muted),
                ("link", style.visuals.hyperlink_color),
            ] {
                for (surface_name, surface) in
                    [("paper", palette.paper), ("raised", palette.raised)]
                {
                    let ratio = contrast_ratio(foreground, surface);
                    assert!(
                        ratio >= 4.5,
                        "{kind:?}/{name} on {surface_name}: {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn focus_ring_meets_non_text_contrast() {
        for kind in ThemeKind::ALL {
            let visuals = kind.style().visuals;
            let ring = visuals.selection.stroke.color;
            let palette = kind.palette();
            let selection = composite_over(visuals.selection.bg_fill, palette.paper);
            for (name, surface) in [
                ("paper", palette.paper),
                ("raised", palette.raised),
                ("selection", selection),
            ] {
                let ratio = contrast_ratio(ring, surface);
                assert!(
                    non_text_contrast(ratio),
                    "{kind:?}/focus ring on {name}: {ratio:.2}"
                );
            }
        }
    }

    #[test]
    fn selection_keeps_ink_readable() {
        for kind in ThemeKind::ALL {
            let visuals = kind.style().visuals;
            let palette = kind.palette();
            let selection = composite_over(visuals.selection.bg_fill, palette.paper);
            let ratio = contrast_ratio(palette.ink, selection);
            assert!(ratio >= 4.5, "{kind:?}/ink on selection: {ratio:.2}");
        }
    }

    #[test]
    fn accent_surfaces_are_large_text_only_in_claro() {
        for kind in ThemeKind::ALL {
            let palette = kind.palette();
            let ratio = contrast_ratio(palette.on_signal, palette.signal);
            // Claro is 4.49:1 today (A11Y-02). Any other theme below 4.5 is new.
            let floor = if kind == ThemeKind::Claro { 4.4 } else { 4.5 };
            assert!(ratio >= floor, "{kind:?}/on_signal: {ratio:.2}");
        }
    }

    #[test]
    fn resting_border_gap_is_tracked() {
        // A11Y-01: line_strong is below the 3:1 non-text minimum on every
        // surface and theme. When a palette fix lands this fails on purpose,
        // so the finding is closed instead of silently forgotten.
        for kind in ThemeKind::ALL {
            let palette = kind.palette();
            for surface in [palette.paper, palette.raised] {
                let ratio = contrast_ratio(palette.line_strong, surface);
                assert!(
                    ratio < 3.0,
                    "{kind:?}: line_strong now reaches {ratio:.2}:1 - close A11Y-01 and delete this test"
                );
            }
        }
    }
}
