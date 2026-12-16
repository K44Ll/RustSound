# RustSound Mobile (Android)

Port Android. O APK release é gerado localmente (Flutter 3.50.3 + Android SDK 36 + NDK 28.2) e já foi anexado aos releases beta como **debug-signed**, sem validação em dispositivo real. O que existe aqui é a arquitetura decidida, os riscos, o caminho de build e o código do app.

## Decisão de arquitetura (2026-12-16)

**Caminho recomendado: B — casca Flutter + núcleo Rust via `flutter_rust_bridge`.**

| Opção | Veredito |
|---|---|
| **A. Rust + egui nativo (eframe/winit + NDK)** | Viável (eframe suporta Android desde 0.30), mas imaturo em UX mobile: AccessKit desativado no NativeActivity, bugs de teclado, sem safe area. Alternativa estratégica, sujeita a spike em dispositivo. |
| **B. Flutter UI + núcleo Rust (FFI)** | **Recomendado.** UI mobile madura e acessível; reutiliza o domínio, a porta YouTube e o parser InnerTube do desktop. |
| **C. Flutter puro** | Rejeitado para o produto: perde o núcleo Rust e duplica regras de domínio. |

## Reuso do código atual

- Reutilizável: `rustsound-core` (`Track`, `VideoId`, fila, comandos), porta `YouTubeGateway`, `YouTubeError`, parser de busca InnerTube.
- Específico de desktop: `YtDlpGateway` (não roda no Android), `RodioAudio`, a guarda de Opus.
- O `main.rs` atual panicaria no Android: `ProjectDirs` retorna `None` e há `.expect("project dirs")`. O port precisa de caminhos por plataforma.

## Extração e reprodução no Android

- Extração: `innertube-rs` em Rust (jovem, assíncrono, sem PO Token documentado) atrás da porta existente. yt-dlp exige runtime JS/EJS e não é caminho de produto no mobile.
- PO Token/BotGuard: o bloqueio do YouTube em IP de datacenter não é resolvido por token; no Android real, apps como o Metrolist geram token via WebView oculta.
- Reprodução: Media3/ExoPlayer + `MediaSessionService` em Kotlin, não `rodio` (que não entrega MediaSession, notificação, foco de áudio nem foreground service). Android moderno silencia áudio em background sem FGS.

## Estrutura

```text
mobile/
├── README.md
├── docs/
│   ├── 01-arquitetura.md      (pesquisa completa: opções A/B/C, build, riscos)
│   └── 02-youtube-audio.md    (extração, PO tokens, Media3, legal)
└── .gitignore
```

## Toolchain necessária (bloqueada aqui)

- Flutter stable + Dart
- Android SDK (platform 34+), NDK, `cargo-ndk` e targets `aarch64-linux-android` / `armv7-linux-androideabi`
- `flutter_rust_bridge_codegen`
- JDK (presente: Java 25)

## Próximos passos

1. Instalar Flutter + Android SDK em uma máquina/CI com toolchain.
2. Criar o projeto Flutter em `mobile/app` e o crate `mobile/rustsound-mobile`.
3. Expor `search` e o player via `flutter_rust_bridge`.
4. Integrar Media3 e `MediaSessionService`.
5. Testar em dispositivo real com IP residencial (o YouTube bloqueia datacenter).
6. Só então incluir o APK no release.

## Legal

Os Termos do YouTube restringem acesso/download fora do autorizado e proíbem contornar proteções. Revisão jurídica antes de release público continua necessária.
