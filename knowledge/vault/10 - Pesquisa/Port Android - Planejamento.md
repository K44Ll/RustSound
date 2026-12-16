---
type: moc
status: planejamento
updated: 2026-12-16
tags: [rustsound, mobile, android]
---
# Port Android - Planejamento

## Decisão
Casca **Flutter** para UI mobile + **núcleo Rust** via `flutter_rust_bridge`, reutilizando `rustsound-core`, a porta `YouTubeGateway` e o parser InnerTube. Alternativa estratégica: egui nativo no Android (viável, mas imaturo em UX mobile).

## O que já existe no repositório
- `mobile/README.md` — decisão, reuso, estrutura.
- `mobile/docs/01-arquitetura.md` — comparação A/B/C, build, riscos (Agente Mobile 01).
- `mobile/docs/02-youtube-audio.md` — extração, PO tokens, Media3, legal (Agente Mobile 02).

## Bloqueios
- Sem Flutter SDK, Android SDK/NDK neste ambiente: **não há APK**.
- O `main.rs` atual panicaria no Android (`ProjectDirs` retorna `None`); o port precisa de caminhos por plataforma.
- YouTube em IP de datacenter é bloqueado; teste real exige dispositivo/IP residencial.

## Próximos passos
1. Provisionar toolchain (Flutter + Android SDK + NDK + cargo-ndk).
2. Criar `mobile/app` (Flutter) e `mobile/rustsound-mobile` (crate Rust).
3. Expor busca e player; integrar Media3 + `MediaSessionService`.
4. Testar em dispositivo; então incluir o APK no release.

## Riscos
- Extração do YouTube no mobile (PO token/BotGuard).
- Áudio em background exige foreground service.
- Termos de Serviço do YouTube: revisão jurídica antes de release público.

## Links
- [[Dashboard]]
- [[Revisão Round 1]]
