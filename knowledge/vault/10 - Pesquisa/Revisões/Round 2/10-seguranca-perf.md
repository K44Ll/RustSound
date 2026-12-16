# Revisão 10 (Rodada 2) — Segurança e Performance (somente leitura)

Escopo: `Cargo.toml`, `Cargo.lock` (520 pacotes), `crates/`, `scripts/`, `.github/workflows/`,
`rust-toolchain.toml`, `opencode.json`. Ambiente: cargo 1.100.1 / rustc 1.100.1 disponíveis.
Comandos baratos executados: `cargo tree -e features` (sem build), leitura do fonte do `ureq 3.6.0`
em `~/.cargo/registry` e medição da capacidade de pipe (`F_GETPIPE_SZ` = 65536 bytes). Nenhum build
completo foi rodado (revisão somente leitura). Os achados abertos da Rodada 1 não são repetidos.

## Fixes da Rodada 1 verificados

| id | status | evidência |
|---|---|---|
| S-02 | **corrigido** | `innertube.rs:32-33,89-95`: `with_config().limit(MAX_BODY_BYTES)` (8 MiB). O `ureq 3.6.0` aplica o limite ao corpo **já descomprimido** (`src/body/limit.rs`, teste `limit_applies_to_decompressed_size`), então o gzip padrão não permite bomba de descompressão. Excedente gera `BodyExceedsLimit` (erro), não truncamento silencioso. |
| S-05 | **parcialmente corrigido; regressão nova** | `ytdlp.rs:44-49` agora usa `Stdio::null()` para stdin; `ytdlp.rs:55-72` impõe `PROCESS_TIMEOUT` com `kill`+`wait`. Mas a leitura das saídas foi movida para **depois** do `wait` (`ytdlp.rs:74-83`), o que introduz o R2-S-01. O limite de tamanho de saída continua ausente. |

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R2-S-01 | **Alta** | `crates/rustsound-youtube/src/ytdlp.rs:44-83` | Deadlock de pipes: stdout/stderr são `piped`, mas o processo é esperado até terminar antes de drenar os pipes. Se o yt-dlp escrever mais que a capacidade do pipe, ele bloqueia na escrita, nunca termina e é morto só após 300 s. Pior: o timeout cobre apenas `try_wait`; `read_to_string` (`:76,81`) não tem prazo, então um neto que herde os pipes (ex.: ffmpeg) pode bloquear a thread controladora para sempre. | Loop `try_wait` em `:56-72`; leituras em `:74-83`; `PROCESS_TIMEOUT` só é checado no loop. Todos os testes usam `FakeRunner`, nenhum exercita `ProcessRunner`. Capacidade de pipe medida no Linux: 65536 bytes (finito e pequeno em qualquer plataforma); `--dump-single-json` de 25–50 entradas, cada uma com dezenas de campos, tende a excedê-la (estimativa, não medida). | Drenar stdout/stderr em threads dedicadas (ou `wait_with_output` em worker com `wait_timeout`), limitar cada saída com `Read::take(MAX_OUTPUT)` e, no timeout, matar o grupo de processos. |
| R2-S-02 | **Média** | `crates/rustsound-audio/src/lib.rs:45-53` | A decodificação e o I/O de arquivo rodam na thread de callback de áudio: `player.append(decoder)` entrega o `Decoder` (leitura de disco + Symphonia) ao mixer do rodio, avaliado no callback do cpal. Isso viola a regra 5 do AGENTS.md ("callback não aloca, não bloqueia, não faz I/O") e um disco lento ou um panic do decoder pode gerar underrun/abortar o stream. | `Decoder::try_from(BufReader::new(file))` em `:48` e `self.player.append(decoder)` em `:51`; não há produtor intermediário nem `catch_unwind`. | Decodificar em thread produtora para um ring buffer limitado (ou pré-carregar), com `catch_unwind` na decodificação; o callback apenas consome amostras. |
| R2-S-03 | **Baixa** | `crates/rustsound-db/src/lib.rs:331-333` (+ `crates/rustsound-app/src/main.rs:190`, `crates/rustsound-ui/src/lib.rs:190`) | Volume restaurado do SQLite não é validado quanto a NaN/infinito: `clamp` não filtra NaN (`f64::clamp`/`f32::clamp` devolvem NaN). Um `library.db` corrompido ou editado leva NaN ao slider da UI e a `set_volume` do rodio, furando a regra 7 (validar na fronteira). | `value.clamp(0.0, 1.5) as f32`; depois `volume.clamp(0.0, 1.0)` na UI e `volume.clamp(0.0, 1.5)` no áudio. Nenhum `is_finite()`. | Rejeitar não finitos na desserialização do banco, caindo em `DEFAULT_VOLUME`; testar com `f64::NAN`/`INFINITY`. |
| R2-S-04 | **Baixa** | `crates/rustsound-youtube/src/ytdlp.rs:301-324` (consumido em `:244-246`) | `cached_audio` inclui `.opus`/`.webm` entre as extensões aceitas e devolve o primeiro nome em ordem alfabética, mas `ensure_supported` rejeita esses formatos logo depois. Com `id.opus` e `id.wav` no cache, `.opus` é escolhido e a reprodução falha mesmo havendo `.wav` válido; com apenas `.webm` em cache o erro é inevitável em vez de re-baixar. Também não há limite superior de tamanho para o arquivo em cache. | Lista em `:314-318` inclui `"opus" | "webm"`; `ensure_supported` em `:282-295` rejeita ambos; `:320` só exige `len() > 0`. | Filtrar opus/webm antes de retornar (ou tentar o próximo candidato), ordenar por preferência de formato suportado e impor tamanho máximo ao cache. |
| R2-S-05 | **Baixa** | `rust-toolchain.toml:2`, `Cargo.toml:15`, `.github/workflows/ci.yml:35-38` | Build não reprodutível e MSRV não verificada: o toolchain é `stable` (local e CI) enquanto `rust-version = "1.89"` é declarado; um stable novo pode quebrar lints/build sem que a MSRV real seja testada. CI/release também não usam `--locked`, então o `Cargo.lock` versionado pode ser atualizado silenciosamente em vez de falhar. | `channel = "stable"`; `dtolnay/rust-toolchain@stable`; `cargo clippy`/`cargo test` sem `--locked`; nenhum job com `cargo +1.89 check`. | Fixar a versão do toolchain (ex.: `1.89.0` ou `1.92.0`) e adicionar um job de MSRV com `cargo check --locked`; usar `--locked` em CI e release. |
| R2-S-06 | **Baixa** | `.github/workflows/ci.yml:1-10`, `.github/workflows/release-windows.yml:8-9` | Menor privilégio ausente: o CI não declara `permissions`, herdando o padrão do repositório (potencialmente escrita), e no release `contents: write` vale para o workflow inteiro, incluindo o job que baixa e executa `yt-dlp.exe`. | `ci.yml` sem bloco `permissions`; `permissions: contents: write` no topo de `release-windows.yml`, antes do build (`:22`). | `permissions: contents: read` por padrão no CI; no release, mover `contents: write` para o job/step de publicação. |
| R2-S-07 | **Baixa** | `opencode.json:7,19,23,27` | Servidores MCP de desenvolvimento executam pacotes não fixados (`@latest`, `npx -y`, `uvx` sem versão): cada sessão pode rodar código novo de terceiros com acesso ao repositório e ao vault, sem lockfile nem hash. | `npx -y @bitbonsai/mcpvault@latest`; `npx -y @modelcontextprotocol/server-filesystem`; `uvx mcp-server-git`; `uvx mcp-server-fetch`. | Fixar versões exatas (ou commit/hash) e versionar um lockfile dos servidores MCP. |
| R2-S-08 | **Baixa** | `crates/rustsound-app/src/cache.rs:35-42,52-58` | `entry.metadata()` segue symlinks: um link no diretório de cache conta o tamanho do **alvo** no total, mas `remove_file` apaga só o link. O total fica inconsistente e a evicção pode apagar áudios reais enquanto o alvo do link permanece no disco. | `let metadata = entry.metadata()?; if !metadata.is_file() { continue; }` + `fs::remove_file(&path)`; nenhum uso de `symlink_metadata`/`file_type`. | Usar `entry.file_type()` (ou `symlink_metadata`) e ignorar symlinks e não-arquivos regulares. |

## Verificações novas que passaram

- S-02: o limite do `ureq` é pós-descompressão (fonte do crate consultada), não apenas do corpo bruto.
- `ProcessRunner` agora usa `Stdio::null()` para stdin e mata o processo no timeout; a regressão é só a ordem de drenagem (R2-S-01).
- Nenhum `unsafe` próprio (lint `unsafe_code = "deny"` no workspace) e nenhuma invocação de shell; argumentos continuam passando como vetor.
- `serde_json` limita recursão a 128 níveis por padrão, então o corpo de 8 MiB não vira uma pilha ilimitada no parser do InnerTube.
- `directories`/`eframe`/`rodio`/`rusqlite` no lock sem versões sabidamente vulneráveis evidentes por inspeção (auditoria real depende de `cargo-audit`/`cargo-deny`, ainda ausentes do CI — S-03).

## Observação de método

Licenças de terceiros e o grafo de features do `eframe` seguem pendentes de `cargo-deny` e
`cargo tree -e features` completo (S-13/P-04 da Rodada 1). O R2-S-01 foi confirmado por leitura do
código e pela capacidade de pipe medida; um teste automatizado com `ProcessRunner` real continua
faltando.
