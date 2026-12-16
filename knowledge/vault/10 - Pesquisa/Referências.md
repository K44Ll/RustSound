---
type: pesquisa
status: viva
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - fontes
---
# Referências

Fontes efetivamente consultadas nesta sessão (2026-12-16), agrupadas por uso. Fontes marcadas como terciárias não substituem documentação oficial.

## Versões, licenças e atividade
- API do crates.io - https://crates.io/api/v1/crates/<crate> (consultada em 2026-12-16 para eframe/egui 0.38.1, slint 1.19.1, iced 0.14.0, gpui 0.3.0, dioxus, freya, xilem, rodio 0.23.0, cpal 0.18.2, symphonia 0.6.1, lofty 0.26.0, rubato 5.1.1, fundsp, kira 0.12.6, rusqlite 0.44.0, sqlx 0.9.1, redb 5.0.1, sled 0.34.7, serde, toml, walkdir, notify 9.0.0, rayon, tray-icon 0.28.0, global-hotkey 0.11.0, souvlaki 0.9.3, single-instance 0.3.3, windows 0.101.0, accesskit 0.25.2, rtrb 0.4.1).

## Documentação oficial de bibliotecas
- egui/eframe README e changelogs - https://github.com/emilk/egui
- egui_accessibility FAQ (docs.rs/crate/egui) - AccessKit em Windows/macOS, experimental no web
- Slint CHANGELOG - https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
- Slint 1.19 release - https://slint.dev/blog/slint-1.19-released
- Slint backends e renderers - https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers
- Slint winit backend (AccessKit) - https://docs.slint.dev/latest/docs/rust/i_slint_backend_winit
- Slint issue #15340 (Switch não focável via UIA) - https://github.com/slint-ui/slint/issues/15340
- iced releases/README - https://github.com/iced-rs/iced
- GPUI README - https://github.com/zed-industries/gpui
- Symphonia README v0.6.1 (matriz de formatos/codecs) - https://github.com/pdeljanov/Symphonia/blob/v0.6.1/README.md
- rodio README - https://github.com/RustAudio/rodio
- rodio API Player - https://docs.rs/rodio/0.23.0/rodio/struct.Player.html
- rodio fonte do stream (callback puxa amostras) - https://github.com/RustAudio/rodio/blob/v0.23.0/src/stream.rs
- cpal README (WASAPI, Windows 10) - https://github.com/RustAudio/cpal
- Rubato README - https://github.com/HEnquist/rubato
- lofty README - https://github.com/Serial-ATA/lofty-rs
- rusqlite README (bundled) - https://github.com/rusqlite/rusqlite
- notify README (CC0, plataformas) - https://github.com/notify-rs/notify
- AccessKit README - https://github.com/AccessKit/accesskit / https://accesskit.dev
- souvlaki README - https://github.com/Sinono3/souvlaki
- tray-icon README - https://github.com/tauri-apps/tray-icon
- global-hotkey README - https://github.com/tauri-apps/global-hotkey

## Licenças específicas
- Slint Royalty-free 2.0 - https://github.com/slint-ui/slint/blob/v1.19.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md

## Windows / plataforma
- SystemMediaTransportControls (Microsoft Learn) - https://learn.microsoft.com/en-us/uwp/api/windows.media.systemmediatransportcontrols
- Manual control of the SMTC - https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/system-media-transport-controls

## Normas a consultar na implementação
- WCAG 2.2 - https://www.w3.org/TR/WCAG22/
- UI Automation (Microsoft Learn) - documentação de acessibilidade do Windows.

## Fontes terciárias (usar com cautela)
- Relatórios da comunidade sobre o estado de acessibilidade de GUIs Rust (ex.: GoldStrikeArch/rust-gui-desktop-ecosystem-state; Cairn eval 0004) - corroboram fatos, mas devem ser re-verificados na versão usada.

## Regra
Toda afirmação de manutenção/licença/capacidade em notas do vault deve apontar para uma destas fontes ou ser marcada como hipótese.
