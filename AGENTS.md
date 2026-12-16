# AGENTS.md

Guia para agentes que trabalham no RustSound. Leia antes de editar qualquer coisa.

## O que é o projeto

Player de música desktop nativo em Rust. Windows 10/11 são suportados; Linux é usado para desenvolvimento e testes. A música vem do YouTube (yt-dlp para resolver/baixar; InnerTube em Rust puro para busca). GUI em egui/eframe. Sem Electron, Chromium ou WebView. Licença Apache-2.0.

```text
rustsound-app       composição, threads, ciclo de vida, controlador
├── rustsound-ui    egui; só comandos/eventos, AudioControl e MediaSession
├── rustsound-audio adaptador rodio/cpal atrás de AudioControl
├── rustsound-youtube porta YouTubeGateway + yt-dlp + InnertubeSearch
├── rustsound-db    SQLite (uma conexão, uma thread), FTS5, migrações
├── rustsound-core  domínio puro: Track, VideoId, fila, comandos, eventos
└── rustsound-platform integração Windows (branch agent/win, a integrar)
```

## Comandos

```sh
. "$HOME/.cargo/env"
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p rustsound-app
```

`yt-dlp` não é versionado: use `scripts/fetch-ytdlp.sh` (Linux) ou `scripts/fetch-ytdlp.ps1` (Windows) e aponte `RUSTSOUND_YTDLP` para o binário. Testes ao vivo são `#[ignore]`.

No Linux são necessários: `libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libudev-dev`.

## Regras de trabalho

1. **Nunca** rode dois `cargo` no mesmo `target/` ao mesmo tempo em worktrees diferentes: use `CARGO_TARGET_DIR=/tmp/opencode/target-<agente>`.
2. Isolamento: cada agente trabalha no seu worktree (`/tmp/opencode/wt-<nome>`) e na sua branch `agent/<nome>`. Não edite a `main` de outro agente nem faça push sem instrução.
3. Não altere arquivos do usuário fora do escopo. Preserve o vault em `knowledge/vault/`.
4. Toda meta de performance é **meta**, nunca resultado. Só escreva "medido" com artefato reproduzível.
5. O callback de áudio não aloca, não bloqueia, não faz I/O e não loga.
6. A UI não acessa banco, áudio ou sistema diretamente: emite `Command` e consome `Event`.
7. Entrada não confiável (tags, JSON do YouTube, playlists, argumentos) é validada na fronteira.
8. Mudança de comportamento exige teste. Mudança de dependência exige justificativa (finalidade, licença, manutenção).
9. Antes de declarar concluído: `fmt`, `test`, `clippy` verdes, e mostre a saída.

## Documentação (Obsidian)

O vault oficial é `knowledge/vault/`. Use o MCP do Obsidian (`tools.obsidian.*`) quando disponível.

- **Toda rodada de agente gera uma nota** em `10 - Pesquisa/Revisões/` com frontmatter:
  ```yaml
  ---
  type: revisao-agente
  agente: "07 - Áudio"
  rodada: 1
  data: AAAA-MM-DD
  status: aberta | corrigida | re-review
  tags: [rustsound, revisao]
  ---
  ```
- Achados usam IDs estáveis (`A-01`, `BE-01`, `DB-01`, ...), severidade, `arquivo:linha`, evidência e correção.
- Ao corrigir, atualize o mesmo ID com `status: corrigido` e o commit. Não crie notas duplicadas para o mesmo assunto.
- Decisões técnicas vão para `09 - Decisões/ADRs/` seguindo `ADRs.md`.
- Comece pelo dashboard `00 - Dashboard/RustSound.md`.

## Convenções de código

- Edição 2024, `rust-version` do workspace, lints `clippy::all` + `pedantic` e `unsafe_code = deny` (exceto módulo Windows isolado e documentado).
- Erros de biblioteca com `thiserror`; `anyhow` só na borda do binário.
- Tipos de domínio com invariantes no construtor (`VideoId::parse`).
- Prefira tipos e enums a flags booleanas e `Option` mutuamente exclusivos.
- Comentários explicam *por quê*, não *o quê*.

## Estado atual

Primeiro release Windows publicado (`v1.0.0`), qualidade alpha. Rodada 1 de revisão com 10 agentes em andamento; port Android em planejamento. Nenhum número de performance foi medido.
