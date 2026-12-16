# RODADA 2 — Revisor 08 (`rustsound-youtube`)

Somente leitura. Escopo: `crates/rustsound-youtube/` (src, tests, Cargo.toml) e o uso no app.
Base: `aa73503` (fixes YT-01..05 em `a062bcf`). Testes: `cargo test -p rustsound-youtube` → 27 passed, 1 ignored.

## Verificação dos fixes YT-01..05

| id | status | observação |
|---|---|---|
| YT-01 | **corrigido** | `--no-part` removido; `.part` fica fora da allowlist de extensões; arquivo de 0 byte é descartado (`ytdlp.rs:301-324`). |
| YT-02 | **parcial** | Allowlist + checagem de tamanho feitas; TTL/limite continuam só no app; `opus`/`webm` seguem na allowlist de propósito (caem em `ensure_supported`, ver YT-16 aberto). |
| YT-03 | **parcial** | `mime` agora é preenchido e `audio/webm` é rejeitado, mas `mime` ausente escapa e Opus em Ogg não é barrado → R2-YT-03. |
| YT-04 | **parcial** | `stdin(Stdio::null())` e deadline implementados, mas a espera antes de drenar os pipes criou uma regressão → R2-YT-01/02. |
| YT-05 | **corrigido** | Corpo limitado a 8 MiB (`with_config().limit`), e o `ureq` 3.6 retorna erro ao exceder em vez de truncar (`body/limit.rs`). |

## Achados novos / regressões

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R2-YT-01 | Alta | `crates/rustsound-youtube/src/ytdlp.rs:55-83` | **Regressão do fix YT-04**: o processo é esperado até terminar antes de ler `stdout`/`stderr`. Se o yt-dlp escrever mais que o buffer do pipe (~64 KiB) ele bloqueia na escrita enquanto o pai espera o exit → deadlock até o timeout de 300 s e erro falso. Uma busca de 50 resultados (`--dump-single-json`) ou um erro verboso passam disso. Agravante: no timeout só o filho é morto; um neto (ffmpeg) que herda os pipes mantém `read_to_string` bloqueado **sem deadline**, anulando o timeout. Antes era `Command::output()`, que drena os dois pipes concorrentemente. | `try_wait()` em loop + `pipe.read_to_string(...)` depois; `let _ = child.kill(); let _ = child.wait();`. | Drenar `stdout`/`stderr` em threads leitoras (ou `wait-timeout` com leitura concorrente), matar o grupo/árvore de processos e aplicar o deadline também à leitura. Adicionar teste com saída maior que o buffer. |
| R2-YT-02 | Média | `crates/rustsound-youtube/src/ytdlp.rs:39`, `:63-70` | Um único `PROCESS_TIMEOUT` de 300 s cobre tanto metadados quanto o download completo do áudio. Um download legítimo (faixa longa, rede lenta) é morto no meio, deixa `.part` órfão e o erro é classificado como `Network` ("rede indisponível"), embora seja timeout local, sem variante própria nem indicação de retry. | `const PROCESS_TIMEOUT: Duration = Duration::from_secs(300);`; `return Err(YouTubeError::Network(format!("yt-dlp excedeu {} s", ...)))`. | Timeouts separados (curto para busca/resolve, por inatividade para download), variante `YouTubeError::Timeout`, limpar o `.part` ao abortar. |
| R2-YT-03 | Média | `crates/rustsound-youtube/src/ytdlp.rs:218-236`, `:327-338` | Guarda de Opus do YT-03 contornável: `mime_from_url` retorna `None` quando a URL não tem `mime=` e o `is_some_and` deixa passar; só `audio/webm` é barrado, então Opus em Ogg (`audio/ogg`) e o fallback `bestaudio` (seletor ainda permite webm) chegam ao player. O teste novo cobre apenas o caso com `mime=audio%2Fwebm`. | `mime.as_deref().is_some_and(\|mime\| mime.starts_with("audio/webm"))`; `"-f", "bestaudio[ext=m4a]/bestaudio"`. | Exigir `mime` conhecido e allowlist (`audio/mp4`), ou `[acodec!=opus]` com falha explícita se não houver m4a; testar URL sem `mime` e com `audio/ogg`. |
| R2-YT-04 | Média | `crates/rustsound-youtube/src/ytdlp.rs:74-83` | Outra regressão do fix: `read_to_string` falha com UTF-8 inválido e descarta status de saída e todo o texto; no Windows (alvo do release) stderr/caminhos do yt-dlp podem vir na codificação local. Antes `String::from_utf8_lossy` preservava tudo. | `pipe.read_to_string(&mut stdout).map_err(...)?;` | Ler bytes e decodificar com `from_utf8_lossy`, mantendo `status` e o restante da saída. |
| R2-YT-05 | Baixa | `crates/rustsound-youtube/src/ytdlp.rs:44-49` | No Windows o app é GUI, mas o spawn não define `CREATE_NO_WINDOW`: cada busca/download abre uma janela de console piscando. | `Command::new(program).args(args).stdin(...)` sem `creation_flags`. | `#[cfg(windows)] creation_flags(0x0800_0000)` (documentado) ou crate equivalente. |
| R2-YT-06 | Baixa | `crates/rustsound-youtube/src/innertube.rs:90-96` | Consequência do fix YT-05: corpo acima de 8 MiB é mapeado para `YouTubeError::Network`, mas é resposta inválida/hostil (não rede), o que induz o usuário a "checar a conexão"; o teste ao vivo do InnerTube continua inexistente. | `.map_err(\|err\| YouTubeError::Network(err.to_string()))?` | Mapear `BodyExceedsLimit` para `InvalidOutput` e cobrir o limite com teste offline (corpo grande via handler de teste, se houver). |

## Notas

- Sem injeção de shell nova: argumentos continuam vetoriais e `VideoId` restringe o id.
- Sem `unwrap`/`expect` novos em produção; `parse_duration` segue com aritmética checada.
- Concorrência e cache (YT-06, YT-16), `--ignore-config` (YT-07), URL/host de stream (YT-08), classificação de erros (YT-09), InnerTube real (YT-10), `RUSTSOUND_YTDLP` inválido (YT-13) e cookies (YT-15) continuam abertos da Rodada 1 e não foram repetidos aqui.
