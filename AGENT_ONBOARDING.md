# AGENT_ONBOARDING

Leia este arquivo inteiro antes de tocar no RustSound. Ele existe para que um agente novo entenda o projeto sem depender de nenhuma conversa anterior.

## 1. O que é o RustSound

Player de música desktop nativo, escrito em Rust, com GUI em egui/eframe. A música vem do **YouTube** (não de uma biblioteca local, nesta direção de produto). Plataforma inicial Windows 10/11; Linux serve para desenvolvimento e testes. Há um port Android em andamento (Flutter + núcleo Rust). Licença Apache-2.0.

## 2. Que problema resolve

Ouvir o próprio acervo/música do YouTube num app rápido, leve, sem conta Google, sem nuvem de biblioteca, sem Electron/Chromium/WebView, com interface própria e respeito aos arquivos do usuário.

## 3. Estado atual (2026-12-16) - seja cético

- Desktop: esqueleto funcional. Busca, lista, transporte, fila básica, playlists, sessão e persistência. **74 testes** no workspace na última execução completa; clippy limpo.
- Releases públicos: `v1.0.0` a `v1.0.5` (o último é **beta**), com build Windows, APK Android e código mobile.
- Mobile: APK Flutter com UI de busca/lista/transporte, `just_audio`, `audio_service` e o núcleo Rust empacotado (`.so` em 3 ABIs via `flutter_rust_bridge`). **Debug-signed**, **nunca validado em dispositivo real**. Reprodução do YouTube no Android **não comprovada**.
- Não há benchmarks medidos. Qualquer número de performance na documentação é meta, não resultado.

## 4. Organização do repositório

```text
crates/
  rustsound-core/      domínio puro: Track, VideoId, Queue, Command/Event, AudioControl
  rustsound-youtube/   porta YouTubeGateway; adaptador yt-dlp; InnertubeSearch (busca e player)
  rustsound-db/        SQLite (uma conexão, uma thread), FTS5, migrações
  rustsound-audio/     rodio/cpal atrás de AudioControl
  rustsound-ui/        egui: telas, transporte, playlists, testes egui_kittest
  rustsound-app/       binário RustSound: composição, Controller, canais, threads
mobile/
  rustsound-mobile/    núcleo Rust para Android (FFI via flutter_rust_bridge)
  app/                 app Flutter (Dart + Gradle), testes widget
knowledge/vault/       documentação Obsidian (produto, arquitetura, revisões, ADRs, handoff)
```

## 5. Como executar

```sh
. "$HOME/.cargo/env"
cargo run -p rustsound-app
```

O áudio do YouTube precisa de `yt-dlp`: `scripts/fetch-ytdlp.sh` (ou `.ps1` no Windows) e `RUSTSOUND_YTDLP=/caminho/yt-dlp`. Opcional: `RUSTSOUND_COOKIES` ou `RUSTSOUND_COOKIES_FROM_BROWSER` para o check anti-bot.

## 6. Como testar

```sh
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Mobile (com Flutter/Android SDK instalados):

```sh
cd mobile/app
flutter test
flutter build apk --release
```

Teste ao vivo do YouTube (rede + yt-dlp): `cargo test -p rustsound-youtube --test live -- --ignored`.

## 7. Decisões que não devem ser ignoradas

- **egui/eframe** é a GUI aprovada (`ADR-0001`). Slint foi a alternativa; iced está fora por falta de acessibilidade nativa.
- **YouTube é a fonte de música** (`ADR-0011`): a porta `YouTubeGateway` isola extração; yt-dlp é o adaptador de desktop. Não há yt-dlp no Android.
- **SQLite** é a fonte da verdade de biblioteca/playlists/sessão (`ADR-0003`), com uma conexão por thread de banco.
- **Sem Tokio no binário base** (`ADR-0004`): threads explícitas, canais limitados e ring buffer no áudio.
- A UI **não** acessa banco, áudio ou SO diretamente: emite `Command`, consome `Event`, e usa as portas `AudioControl`/`MediaSession`.
- O callback de áudio não aloca, não bloqueia, não loga e não faz I/O.
- Escala oficial de biblioteca: 100k faixas no p95; 1M só como stress.

## 8. Componentes mais delicados

1. `rustsound-youtube/src/ytdlp.rs`: processo externo, pipes, timeout, cache, formatos. Já teve deadlock de pipe e commit quebrado.
2. `rustsound-ui/src/lib.rs`: ~600 linhas com estado de teclado, seleção, repaint, playlists e sessão. Regressões de Enter/rolagem já aconteceram.
3. `rustsound-app/src/main.rs`: o `Controller` é a única thread que toca SQLite e YouTube; busca longa bloqueia comandos de reprodução.
4. Ponte Rust↔Flutter em `mobile/`: código gerado por `flutter_rust_bridge`; não edite `frb_generated.rs` à mão.
5. `rustsound-audio`: `Player::clear()` pode bloquear a thread da UI (A-01 aberto).

## 9. Problemas abertos (resumo)

Detalhe em `knowledge/vault/12 - Handoff/05-seguranca-performance-divida.md`.

- A-01: bloqueio de `clear()` no áudio.
- A11Y-02: anúncios/live regions via AccessKit.
- R3-S-01: busca serial no controlador.
- R3-DB-01: cursor de sessão com vídeo duplicado.
- V-01: tokens visuais aplicados só parcialmente.
- Mobile: debug-signed, sem validação em dispositivo, background não comprovado, `R5-S-01`.

## 10. Prioridades sugeridas

1. Validar o APK em dispositivo real (requer aparelho do usuário).
2. Resolver A-01 com um motor de áudio próprio ou thread dedicada.
3. Correlacionar comandos/eventos (evita respostas antigas sobrescrevendo as novas).
4. Fechar a11y da lista e do transporte.
5. Rodada 6 de revisores quando houver orçamento.

## 11. Arquivos para ler primeiro

`README.md` → `AGENTS.md` → `Cargo.toml` → `crates/rustsound-core/src/{lib,command,queue,control}.rs` → `crates/rustsound-app/src/main.rs` → `crates/rustsound-youtube/src/ytdlp.rs` → `crates/rustsound-ui/src/lib.rs` → `knowledge/vault/00 - Dashboard/Dashboard.md`.

## 12. Evite

- Rodar dois `cargo` no mesmo `target/` em paralelo.
- Chamar `unwrap`/`expect` em entrada não confiável ou no callback de áudio.
- Passar argumentos de processo por shell.
- Sobrescrever notas do vault sem ler (o vault tem conteúdo de fontes concorrentes).
- Declarar "medido" o que é meta.
- Publicar release dizendo que o mobile funciona sem teste em dispositivo.

## 13. Como validar qualquer alteração

1. `cargo fmt --all --check`
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. Para mobile: `flutter test` e `flutter build apk --release`.
5. Se tocar no áudio ou YouTube, rode o teste ao vivo com rede/yt-dlp.
6. Se tocar em caminho de plataforma, compile para `x86_64-pc-windows-msvc` quando a toolchain estiver disponível.
7. Mostre a saída dos comandos; sem evidência, não declare concluído.

## Primeiros 30 minutos do próximo agente

1. Rode `git log --oneline -10` e leia `AGENTS.md`.
2. Rode `cargo test --workspace` para ver o baseline real.
3. Leia `rustsound-core/src/command.rs` e `rustsound-app/src/main.rs`.
4. Abra `knowledge/vault/00 - Dashboard/Dashboard.md` e siga para `12 - Handoff/`.
5. Escolha uma tarefa do item 10 e valide com os gates do item 13 antes de commitar.

## Contexto que não pode ser perdido

- O produto é **YouTube-first** agora; a documentação antiga de "biblioteca local" descreve uma direção substituída.
- O release Android é alpha/beta: debug-signed, sem validação real, com reprodução YouTube não comprovada. Não o apresente como pronto.
- O emulador deste ambiente não resolve DNS; isso impediu testes de rede no Android, não é bug do app.
- O vault foi parcialmente escrito por processos concorrentes; ao editar notas, leia antes e preserve o conteúdo.
- Toda decisão técnica importante deve virar ADR em `knowledge/vault/09 - Decisões/ADRs/`.
