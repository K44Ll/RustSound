---
type: estado
status: alpha
updated: 2026-12-16
tags: [rustsound, mobile, android, estado]
---
# Port Android - Estado em 2026-12-16

## O que foi construído
- Toolchain: Flutter 3.50.3, Android SDK 36, NDK 28.2, emulador API 35 (x86_64).
- `mobile/rustsound-mobile`: crate Rust reutilizando `rustsound-core` e `rustsound-youtube`, expondo `search` e `format_duration` via `flutter_rust_bridge`.
- `mobile/app`: UI Flutter de busca/lista/transporte, com `just_audio`.
- `.so` cross-compiladas para arm64-v8a, armeabi-v7a e x86_64 (`mobile/build-rust-android.sh`).
- APK de 61,3 MB anexado ao release `v1.0.3`.

## O que foi verificado
- `cargo test -p rustsound-mobile` → 2 aprovados.
- `flutter test` → 2 aprovados.
- APK instala no emulador, a atividade fica em foco e a árvore de acessibilidade mostra a UI.
- A ponte Rust↔Flutter foi exercitada: uma falha retornada pelo Rust aparece na UI.
- A busca InnerTube no host retorna resultados reais.

## O que NÃO funciona ou não foi validado
- **Resolução de stream do YouTube no Android**: não existe adaptador InnerTube de player no núcleo mobile; `yt-dlp` não roda no Android.
- **Áudio em background**: `audio_service`/MediaSessionService não integrado.
- **Reprodução YouTube**: o `just_audio` toca apenas um tom WAV local de demonstração.
- **Validação em dispositivo**: o emulador deste ambiente não resolve DNS; nenhum teste em aparelho real.
- **Assinatura**: APK assinado com chave de debug (R4-S-03); não distribuir como produto.
- A UI não foi inspecionada visualmente (capturas saíram em branco no emulador por software), apenas pela árvore de acessibilidade.

## Próximo passo técnico
Implementar `InnertubePlayer` atrás de `YouTubeGateway` (endpoint `youtubei/v1/player`, tratar assinatura/n-param e PO token), integrar `audio_service`, testar em dispositivo real com IP residencial e só então publicar um APK assinado.

## Links
- [[Port Android - Planejamento]]
- [[ADR-0011 - Fonte de música YouTube]]
- Release: https://github.com/K44Ll/RustSound/releases/tag/v1.0.3
