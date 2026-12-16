---
type: revisao-agente
agente: "10 - Segurança e Performance"
rodada: 5
data: 2026-12-16
status: aberta
tags: [rustsound, revisao]
---
# Revisão 10 (Rodada 5) — Segurança e Performance (somente leitura)

Base pedida: `9ee4152`. A main avançou durante a revisão (`6893ad4`, `de198ab`, `0aca0ee`, `142d8ae`); os achados abaixo continuam presentes no HEAD `142d8ae`. Itens abertos de R1–R4 não são repetidos.

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R5-S-01 | **Baixa** | `mobile/app/lib/main.dart:160-184` | Cada retomada da reprodução volta a resolver o stream na rede e a chamar `setUrl`, reiniciando a posição e refazendo conexão/TLS; sem guarda de chamada em voo, toques rápidos disparam resoluções concorrentes e podem deixar o player em estado inconsistente (`PlayerInterruptedException`), e `_playing` só é atualizado depois de `await player.play()` (que só completa quando a reprodução para). | `final url = await widget.backend.resolveStream(_current!.id); ... await player.setUrl(url); await player.play();` em `_togglePlay`, sem flag/cancelamento; `_playing` é estado local, não vem de `player.playingStream`. | Guardar a fonte resolvida e só re-resolver quando ela expirar ou falhar; usar `play()`/`pause()` para retomar; uma única resolução em voo; derivar o ícone de `playingStream`. |
| R5-S-02 | **Baixa** | `mobile/rustsound-mobile/src/api.rs:35-40`, `:55-63` | `search` e `resolve_stream` criam um `InnertubeSearch` (e um `ureq::Agent`) novo a cada chamada FFI, sem reutilizar pool de conexões/TLS: cada busca ou toque em play no Android paga handshake e configuração completos. | `InnertubeSearch::new().search(...)` e `InnertubeSearch::new().resolve_audio_stream(...)`; no desktop o `Controller` mantém um único `InnertubeSearch` (`crates/rustsound-app/src/main.rs:119`). | Manter um `InnertubeSearch` compartilhado (`OnceLock`/`LazyLock` ou instância passada do Dart) e reutilizar o `Agent`. |
| R5-S-03 | **Baixa** | `crates/rustsound-youtube/src/innertube.rs:200-203` (HEAD; em `9ee4152`, `:178-181`) | O esquema da URL já é validado (R5-YT-03, `142d8ae`), mas o host não: qualquer `http(s)://` é aceito e entregue ao player nativo do mobile, então uma resposta hostil/quebrada do InnerTube pode apontar para um host arbitrário (ou forçar cleartext) em vez de googlevideo/youtube. | `if !(url.starts_with("https://") || url.starts_with("http://")) { ... }` sem allowlist de host; `mobile/rustsound-mobile/src/api.rs:55-63` devolve a URL crua ao Dart e `main.dart:176` a entrega ao `just_audio`. | Validar `https` + allowlist de hosts (`*.googlevideo.com`, `*.youtube.com`), rejeitar `http`, e cobrir com teste (`http://`, `https://evil.example`, `file:`). |

## Verificações que passaram

- `Cargo.lock` não mudou desde a Rodada 4: nenhuma dependência Rust nova, nenhuma fonte git/path externa, sem alteração de licenças no grafo.
- Dependências Dart novas (`audio_service`, `just_audio`, `flutter_cache_manager`, `sqflite`, `rxdart`, `http`): MIT/BSD/Apache-2.0 no cache local do pub, sem copyleft forte.
- `mobile/app/android/app/src/main/AndroidManifest.xml:1-6` declara `INTERNET`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK` e `WAKE_LOCK`, coerente com o README do `audio_service`; o serviço/receiver exportados seguem o template oficial.

## Observações de método

Nenhum build foi executado. A verificação de licenças usou o cache local do pub (as versões em cache podem diferir das do lock); a auditoria de assinatura/APK e de CI mobile continua nos itens abertos R4-S-03/R4-S-04.
