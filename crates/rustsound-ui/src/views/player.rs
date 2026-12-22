//! Playback surface: the persistent transport bar at the bottom of the window.
//!
//! The bar reflects the transport state the app already owns (`now_playing`,
//! `playing`, `preparing`, `volume`) and keeps the exact same actions as before:
//! it only changes how they look and how they are reached. Nothing here talks to
//! a service, the database or the audio device beyond the `AudioControl` handle
//! the app already holds.

use std::time::Duration;

use eframe::egui;
use rustsound_core::Track;

use crate::{
    RustSoundApp,
    theme::{Palette, radius, space, type_scale},
};

/// Square side of the generated cover, in points.
const COVER: f32 = 48.0;

/// Room reserved for one clock label (seven mono characters, `h:mm:ss`).
const TIME_WIDTH: f32 = 56.0;

/// Room reserved for the volume group so the progress bar can never push it
/// out of the window at the 960 px minimum width.
const VOLUME_WIDTH: f32 = 180.0;

/// Draws the bottom transport bar.
///
/// Two rows keep every group readable at the minimum window width: the
/// now-playing header on top, then controls, progress and volume.
pub(crate) fn transport(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let palette = *app.theme.palette();
    // A hairline is the only separator the editorial direction allows between
    // the content and the persistent player.
    ui.separator();
    ui.add_space(space::S);
    ui.horizontal(|ui| now_playing(ui, app, &palette));
    ui.add_space(space::XS);
    ui.horizontal(|ui| progress_row(ui, app, &palette));
    ui.add_space(space::S);
}

/// Cover, title and state of the current track.
fn now_playing(ui: &mut egui::Ui, app: &RustSoundApp, palette: &Palette) {
    cover(ui, app.now_playing.as_ref(), palette);
    ui.add_space(space::M);
    ui.vertical(|ui| {
        let Some(track) = &app.now_playing else {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Nada tocando")
                        .size(type_scale::TITLE)
                        .color(palette.ink),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Escolha uma faixa para começar.")
                        .size(type_scale::SMALL)
                        .color(palette.muted),
                )
                .truncate(),
            );
            return;
        };
        // One label with both fields: the integration tests query it by exact
        // label, and a reader announces the track as a single item.
        ui.add(
            egui::Label::new(
                egui::RichText::new(format!("{} — {}", track.title, track.artist))
                    .size(type_scale::TITLE)
                    .color(palette.ink),
            )
            .truncate(),
        );
        state_line(ui, app, track, palette);
    });
}

/// Playback state as words, never colour alone.
fn state_line(ui: &mut egui::Ui, app: &RustSoundApp, track: &Track, palette: &Palette) {
    if app.preparing {
        ui.spinner();
        ui.label(
            egui::RichText::new("Preparando…")
                .size(type_scale::SMALL)
                .color(palette.muted),
        );
        return;
    }
    let (state, color) = if app.playing {
        // `signal_deep` is the text-safe accent in all four themes; plain
        // `signal` misses AA for small text in the light theme.
        ("Tocando", palette.signal_deep)
    } else {
        ("Pausado", palette.muted)
    };
    let mut line = state.to_owned();
    if let Some(album) = &track.album {
        line.push_str(" · ");
        line.push_str(album);
    }
    ui.add(
        egui::Label::new(
            egui::RichText::new(line)
                .size(type_scale::SMALL)
                .color(color),
        )
        .truncate(),
    );
}

/// Generated sleeve: the track's initial over an inverted square, with a
/// deterministic accent rule so every track keeps a stable identity.
fn cover(ui: &mut egui::Ui, track: Option<&Track>, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(COVER, COVER), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(radius::CARD),
        palette.inverse,
    );
    let (glyph, hash) = match track {
        Some(track) => {
            let first = track.title.chars().find(|c| c.is_alphanumeric());
            let glyph = first.map_or_else(|| "♪".to_owned(), |c| c.to_uppercase().to_string());
            (glyph, fingerprint(track.video_id.as_str()))
        }
        None => ("♪".to_owned(), 0),
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(20.0),
        palette.on_inverse,
    );
    // Only `inverse`/`on_inverse` is AA in all four themes, so the hash varies
    // the rule width instead of inventing a hue that could fail contrast.
    let scale = match hash % 4 {
        0 => 0.35,
        1 => 0.5,
        2 => 0.65,
        _ => 0.8,
    };
    let width = rect.width() * scale;
    let rule = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - 3.0),
        egui::vec2(width, 3.0),
    );
    painter.rect_filled(rule, egui::CornerRadius::same(0), palette.signal);
}

/// FNV-1a over the video id: stable across runs and cheap per frame.
#[allow(clippy::missing_const_for_fn)] // u64::from is not const
fn fingerprint(id: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in id.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Transport buttons, progress and volume.
fn progress_row(ui: &mut egui::Ui, app: &mut RustSoundApp, palette: &Palette) {
    controls(ui, app);
    ui.add_space(space::L);

    let position = app.audio.position();
    let duration = app
        .now_playing
        .as_ref()
        .and_then(|track| track.duration_secs);
    let reserved = VOLUME_WIDTH + TIME_WIDTH * 2.0 + space::S * 3.0;
    let width = (ui.available_width() - reserved).max(48.0);

    ui.label(
        egui::RichText::new(format!("{:>7}", clock(position.as_secs())))
            .monospace()
            .size(type_scale::MONO)
            .color(palette.muted),
    );
    ui.add_space(space::S);
    progress(ui, width, fraction(position, duration), palette);
    ui.add_space(space::S);
    let total = duration.map_or_else(|| "--:--".to_owned(), clock);
    ui.label(
        egui::RichText::new(format!("{total:<7}"))
            .monospace()
            .size(type_scale::MONO)
            .color(palette.muted),
    );
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        volume(ui, app, palette);
    });
}

/// Play/pause, stop and next, with the same effects as the old text row.
fn controls(ui: &mut egui::Ui, app: &mut RustSoundApp) {
    let play_label = if app.playing {
        "⏸ Pausar"
    } else {
        "▶ Tocar"
    };
    let play = ui.add_enabled(app.now_playing.is_some(), egui::Button::new(play_label));
    if play
        .on_disabled_hover_text("Nenhuma faixa carregada")
        .clicked()
    {
        if app.playing {
            app.audio.pause();
            app.playing = false;
        } else if !app.audio.is_finished() {
            app.audio.resume();
            app.playing = true;
        } else if let Some(track) = app.now_playing.clone() {
            // Nothing is loaded (fresh start or restored session): prepare the
            // selected track instead of resuming silence.
            app.play(track);
        }
    }
    let stop = ui.button("⏹ Parar").on_hover_text("Parar a reprodução");
    if stop.clicked() {
        app.audio.stop();
        app.playing = false;
        app.preparing = false;
        app.now_playing = None;
    }
    // Kept visible but disabled while a track is being prepared: hiding it made
    // the row jump every time a load started.
    let next = ui.add_enabled(
        !app.preparing && !app.queue.is_empty(),
        egui::Button::new("⏭ Próxima"),
    );
    let next = next.on_disabled_hover_text(if app.preparing {
        "Aguarde a faixa atual carregar"
    } else {
        "A fila está vazia"
    });
    if next.clicked()
        && let Some(track) = app.queue.advance().cloned()
    {
        app.play(track);
    }
}

/// Thin progress meter: a hairline track with an accent fill.
///
/// Read-only on purpose: `AudioControl` exposes the position but has no seek,
/// so a draggable slider would promise something the engine cannot do. The
/// clocks beside it expose the value as text for screen readers.
fn progress(ui: &mut egui::Ui, width: f32, fraction: f32, palette: &Palette) {
    let height = 4.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(2), palette.line);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let mut fill = rect;
        fill.set_width(rect.width() * fraction);
        painter.rect_filled(fill, egui::CornerRadius::same(2), palette.signal);
    }
    response.on_hover_text(format!("{:.0}% da faixa", fraction * 100.0));
}

/// Volume slider with its accessible name and a mono readout.
fn volume(ui: &mut egui::Ui, app: &mut RustSoundApp, palette: &Palette) {
    // Added right to left: readout, slider, label end up as "Volume ── 80%".
    // A short slider keeps the whole group inside the 150% zoom budget.
    ui.spacing_mut().slider_width = 80.0;
    ui.label(
        egui::RichText::new(format!("{:>3.0}%", app.volume * 100.0))
            .monospace()
            .size(type_scale::MICRO)
            .color(palette.muted),
    );
    let slider = ui.add(egui::Slider::new(&mut app.volume, 0.0..=1.0).show_value(false));
    if slider.changed() {
        app.audio.set_volume(app.volume);
    }
    let label = ui.label(
        egui::RichText::new("Volume")
            .size(type_scale::MICRO)
            .color(palette.muted),
    );
    slider.labelled_by(label.id);
}

/// Fraction played, guarding against unknown or zero durations.
#[allow(clippy::cast_precision_loss)] // whole seconds are exact enough for a meter
fn fraction(position: Duration, duration: Option<u64>) -> f32 {
    let Some(duration) = duration.filter(|secs| *secs > 0) else {
        return 0.0;
    };
    (position.as_secs_f32() / duration as f32).clamp(0.0, 1.0)
}

/// `m:ss`, or `h:mm:ss` past an hour.
fn clock(total: u64) -> String {
    let (hours, minutes, seconds) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_switches_to_hours_past_an_hour() {
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(3661), "1:01:01");
    }

    #[test]
    fn fraction_guards_unknown_zero_and_overflowing_durations() {
        assert!(fraction(Duration::from_secs(30), None).abs() < f32::EPSILON);
        assert!(fraction(Duration::from_secs(30), Some(0)).abs() < f32::EPSILON);
        assert!((fraction(Duration::from_secs(30), Some(60)) - 0.5).abs() < f32::EPSILON);
        assert!((fraction(Duration::from_secs(90), Some(60)) - 1.0).abs() < f32::EPSILON);
    }
}
