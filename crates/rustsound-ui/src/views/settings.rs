//! Settings surface and the dialogs that belong to it.
//!
//! Everything applies immediately - there is no "save" step to lose - so the
//! surface is a modal only to keep the player from moving under the pointer.

use egui::{self, Response};

use crate::{
    ThemeKind,
    a11y::{self, ContrastLevel},
    theme::{self, Palette},
};

/// Interface scale steps offered on the settings surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextScale {
    #[default]
    Base,
    Ampliada,
    Maxima,
}

impl TextScale {
    /// Every step, in display order.
    pub const ALL: [Self; 3] = [Self::Base, Self::Ampliada, Self::Maxima];

    /// egui zoom factor for this step.
    #[must_use]
    pub const fn factor(self) -> f32 {
        match self {
            Self::Base => 1.0,
            Self::Ampliada => 1.25,
            Self::Maxima => 1.5,
        }
    }

    /// pt-BR label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Base => "100%",
            Self::Ampliada => "125%",
            Self::Maxima => "150%",
        }
    }
}

/// Settings state that outlives a frame.
// The flags are independent transient conditions, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct Preferences {
    /// Whether the settings modal is open.
    pub open: bool,
    /// Reduced-motion preference, forwarded to egui's animation time.
    pub reduced_motion: bool,
    /// Interface scale, forwarded to egui's zoom factor.
    pub text_scale: TextScale,
    /// Whether the "restore defaults" confirmation is showing.
    pub confirm_reset: bool,
    focus_first: bool,
    focus_return: a11y::FocusReturn,
    applied_motion: Option<bool>,
    applied_scale: Option<TextScale>,
}

impl Preferences {
    /// Opens the surface and remembers where focus came from.
    pub fn open_dialog(&mut self, ctx: &egui::Context) {
        self.open = true;
        self.focus_first = true;
        self.focus_return = a11y::FocusReturn::capture(ctx);
    }

    /// Forwards motion and scale to egui when they changed.
    pub fn apply(&mut self, ctx: &egui::Context) {
        if self.applied_motion != Some(self.reduced_motion) {
            a11y::apply_reduced_motion(ctx, self.reduced_motion);
            self.applied_motion = Some(self.reduced_motion);
        }
        if self.applied_scale != Some(self.text_scale) {
            ctx.set_zoom_factor(self.text_scale.factor());
            self.applied_scale = Some(self.text_scale);
        }
    }

    /// Marks the style as stale after a theme rebuild resets animation time.
    pub fn invalidate_style(&mut self) {
        self.applied_motion = None;
    }
}

/// Draws the settings surface, or its confirmation, when open.
pub fn show(ctx: &egui::Context, preferences: &mut Preferences, theme: &mut ThemeKind) {
    if preferences.confirm_reset {
        confirmation(ctx, preferences, theme);
        return;
    }
    if !preferences.open {
        return;
    }
    let output = a11y::modal(ctx, egui::Id::new("settings_modal"), |ui| {
        body(ui, preferences, theme)
    });
    if output.closed || output.inner {
        preferences.open = false;
        preferences.focus_return.restore(ctx);
    }
}

fn body(ui: &mut egui::Ui, preferences: &mut Preferences, theme: &mut ThemeKind) -> bool {
    let mut close = false;
    ui.set_width(460.0);
    ui.horizontal(|ui| {
        ui.heading("Ajustes");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if a11y::icon_button(ui, "×", "Fechar ajustes").clicked() {
                close = true;
            }
        });
    });
    ui.label(egui::RichText::new("Aparência, movimento e escala da interface.").weak());
    ui.add_space(theme::space::M);

    theme_section(ui, preferences, theme);
    ui.add_space(theme::space::L);
    motion_section(ui, preferences);
    ui.add_space(theme::space::L);
    scale_section(ui, preferences);

    ui.add_space(theme::space::L);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("Restaurar padrões").clicked() {
            preferences.confirm_reset = true;
            // The confirmation replaces this surface for a frame: give the
            // safe button focus when it appears.
            preferences.focus_first = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if primary_button(ui, "Concluído").clicked() {
                close = true;
            }
        });
    });
    close
}

fn theme_section(ui: &mut egui::Ui, preferences: &mut Preferences, theme: &mut ThemeKind) {
    ui.label(egui::RichText::new("Tema").strong());
    ui.label(
        egui::RichText::new("Os quatro temas usam os mesmos tokens; muda só a paleta.")
            .small()
            .weak(),
    );
    for kind in ThemeKind::ALL {
        ui.horizontal(|ui| {
            let response = ui.radio_value(theme, kind, kind.label());
            // First focusable control of the dialog: the keyboard user lands
            // on the theme choice instead of the window behind the modal.
            if preferences.focus_first {
                response.request_focus();
                preferences.focus_first = false;
            }
            swatches(ui, kind.palette());
        });
    }
    ui.add_space(theme::space::S);
    theme_details(ui, *theme);
}

fn swatches(ui: &mut egui::Ui, palette: &Palette) {
    ui.horizontal(|ui| {
        for (name, color) in [
            ("Papel", palette.paper),
            ("Tinta", palette.ink),
            ("Acento", palette.signal),
            ("Verde", palette.moss),
            ("Invertido", palette.inverse),
        ] {
            swatch(ui, color, name);
        }
    });
}

fn swatch(ui: &mut egui::Ui, color: egui::Color32, name: &str) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(3), color);
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(3),
        egui::Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ),
        egui::StrokeKind::Inside,
    );
    let _tooltip = response.on_hover_text(name);
}

fn theme_details(ui: &mut egui::Ui, kind: ThemeKind) {
    let palette = kind.palette();
    let text = a11y::contrast_ratio(palette.ink, palette.paper);
    let secondary = a11y::contrast_ratio(palette.muted, palette.paper);
    let focus = a11y::contrast_ratio(palette.signal, palette.paper);
    let on_signal = a11y::contrast_ratio(palette.on_signal, palette.signal);

    ui.group(|ui| {
        egui::Grid::new("theme_details")
            .num_columns(2)
            .show(ui, |ui| {
                detail_row(ui, "Texto principal", text);
                detail_row(ui, "Texto secundário", secondary);
                non_text_row(ui, "Anel de foco", focus);
                detail_row(ui, "Texto sobre o acento", on_signal);
            });
        if a11y::text_contrast(on_signal) != ContrastLevel::Aa {
            ui.add_space(theme::space::XS);
            ui.label(
                egui::RichText::new(
                    "⚠ Texto sobre o acento: use só texto grande ou ícones neste tema.",
                )
                .small()
                .color(ui.visuals().warn_fg_color),
            );
        }
    });
}

fn detail_row(ui: &mut egui::Ui, label: &str, ratio: f32) {
    let level = a11y::text_contrast(ratio);
    let text = format!("{}:1 · {}", a11y::format_ratio(ratio), level.label_pt_br());
    row(ui, label, &text, level == ContrastLevel::Aa);
}

fn non_text_row(ui: &mut egui::Ui, label: &str, ratio: f32) {
    let ok = a11y::non_text_contrast(ratio);
    let text = format!(
        "{}:1 · {}",
        a11y::format_ratio(ratio),
        if ok { "OK (3:1)" } else { "Abaixo de 3:1" }
    );
    row(ui, label, &text, ok);
}

fn row(ui: &mut egui::Ui, label: &str, value: &str, ok: bool) {
    ui.label(label);
    let rich = if ok {
        egui::RichText::new(value)
    } else {
        egui::RichText::new(format!("⚠ {value}")).color(ui.visuals().warn_fg_color)
    };
    ui.label(rich);
    ui.end_row();
}

fn motion_section(ui: &mut egui::Ui, preferences: &mut Preferences) {
    ui.label(egui::RichText::new("Movimento").strong());
    ui.checkbox(&mut preferences.reduced_motion, "Reduzir movimento");
    ui.label(
        egui::RichText::new("Desliga as animações de abertura, hover e painéis.")
            .small()
            .weak(),
    );
}

fn scale_section(ui: &mut egui::Ui, preferences: &mut Preferences) {
    ui.label(egui::RichText::new("Escala da interface").strong());
    ui.horizontal(|ui| {
        for scale in TextScale::ALL {
            // Radio, not a tinted label: the dot is a shape, so the choice
            // survives colour blindness and greyscale.
            ui.radio_value(&mut preferences.text_scale, scale, scale.label());
        }
    });
    ui.label(
        egui::RichText::new("Também responde a Ctrl +, Ctrl - e Ctrl 0.")
            .small()
            .weak(),
    );
}

fn confirmation(ctx: &egui::Context, preferences: &mut Preferences, theme: &mut ThemeKind) {
    let output = a11y::modal(ctx, egui::Id::new("reset_confirm"), |ui| {
        ui.set_width(380.0);
        ui.heading("Restaurar padrões?");
        ui.add_space(theme::space::S);
        ui.label(
            "O tema volta para Escuro, o movimento reduzido é desligado e a escala volta para 100%.",
        );
        ui.add_space(theme::space::M);
        let mut choice = None;
        ui.horizontal(|ui| {
            let cancel = ui.button("Cancelar");
            if preferences.focus_first {
                cancel.request_focus();
                preferences.focus_first = false;
            }
            if cancel.clicked() {
                choice = Some(false);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary_button(ui, "Restaurar").clicked() {
                    choice = Some(true);
                }
            });
        });
        choice
    });

    if output.inner == Some(true) {
        *theme = ThemeKind::default();
        preferences.reduced_motion = false;
        preferences.text_scale = TextScale::default();
        preferences.confirm_reset = false;
        preferences.focus_first = true;
        preferences.invalidate_style();
    } else if output.closed || output.inner == Some(false) {
        preferences.confirm_reset = false;
        preferences.focus_first = true;
    }
}

/// Draws a dismissible error line; returns true when the user dismissed it.
///
/// A banner, not a modal: a failed search must not steal focus or block audio
/// that is already playing. The icon and the word "Erro" carry the meaning,
/// because warning and error share the single clay hue.
#[must_use]
pub fn error_banner(ui: &mut egui::Ui, message: &str) -> bool {
    let mut dismissed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new("⚠ Erro:")
                .strong()
                .color(ui.visuals().error_fg_color),
        );
        ui.label(message);
        if ui.button("Dispensar").clicked() {
            dismissed = true;
        }
    });
    dismissed
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> Response {
    let fill = ui.visuals().selection.bg_fill;
    ui.add(egui::Button::new(label).fill(fill))
}
