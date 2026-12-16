# Revisão 10 — Segurança e Performance (somente leitura)

Escopo: `Cargo.toml`, `Cargo.lock`, crates em `crates/`, `scripts/`, `.github/workflows/`,
`knowledge/vault/08 - Segurança/`.
Ambiente: `cargo` não está instalado nesta máquina de revisão, então `cargo metadata`/`cargo tree`
não puderam rodar; a análise de dependências foi feita diretamente sobre `Cargo.lock` (520 pacotes).

## Resumo
Nenhum achado **Alto**: o código próprio não tem `unsafe` (lint `unsafe_code = "deny"` no workspace),
todo SQL é parametrizado (FTS sanitizado em `fts_query`), não há shell (`Command` recebe `Vec<String>`),
`VideoId` valida `[A-Za-z0-9_-]{11}` na entrada e na restauração, e `trusted_schema = OFF` está ligado.
Os riscos concentram-se em superfície de decodificação, limites de memória, cadeia de suprimentos e
trabalho sem limite em canais/processos.

## Achados

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| S-01 | Média | `Cargo.toml:29` | `rodio` com `symphonia-all` habilita todos os decodificadores sobre arquivos baixados (entrada não confiável), muito além dos formatos suportados. | `Cargo.lock` inclui `symphonia-codec-adpcm`, `symphonia-codec-alac`, `symphonia-format-caf`, `symphonia-format-mkv`, `symphonia-format-ogg` etc. | Habilitar só `symphonia-mp3`, `symphonia-aac`, `symphonia-flac`, `symphonia-vorbis`, `symphonia-wav` (features do rodio). |
| S-02 | Média | `crates/rustsound-youtube/src/innertube.rs:88` | Corpo da resposta HTTP lido inteiro sem limite de tamanho; `ureq` habilita gzip, então uma resposta grande (ou bomba de descompressão) esgota a memória do processo. | `response.into_body().read_to_string()`; `Cargo.lock` mostra `ureq` com `flate2`. | Ler com `Read::take(MAX_BODY)` (ex.: 8 MiB), rejeitar acima do limite e desabilitar compressão se não for usada. |
| S-03 | Média | `.github/workflows/ci.yml` (todo) | Não há `cargo-audit` nem `cargo-deny` em CI, contrariando a regra do vault; vulnerabilidades RUSTSEC e política de licenças não são verificadas em 520 crates. | CI só roda fmt/clippy/test; não existe `deny.toml` nem `audit.toml` no repositório. | Adicionar `cargo-deny` (advisories + licenses + bans + sources) e `cargo-audit` como jobs. |
| S-04 | Média | `.github/workflows/release-windows.yml:29`, `scripts/fetch-ytdlp.sh:9`, `scripts/fetch-ytdlp.ps1:8` | `yt-dlp` é baixado de `releases/latest/download` sem checksum/assinatura e depois executado e distribuído no ZIP; ações do GitHub usam tags móveis (`@v4`, `@stable`). | URLs `latest/download`; `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `softprops/action-gh-release@v2`. | Fixar versão do yt-dlp, verificar SHA-256 publicado, fixar actions por commit SHA. |
| S-05 | Média | `crates/rustsound-youtube/src/ytdlp.rs:37-43` | `Command::output()` não tem timeout/`kill`, herda stdin e acumula todo stdout/stderr em memória; um yt-dlp travado bloqueia a thread controladora para sempre (`--socket-timeout` não limita o tempo total). | `Command::new(program).args(args).output()`; nenhum `wait_timeout`/`Stdio::null()` no crate. | `.stdin(Stdio::null())`, timeout com kill (`wait_timeout` ou crate `wait-timeout`), limite de saída. |
| S-06 | Média | `crates/rustsound-app/src/main.rs:38-39` | Canais `mpsc::channel` ilimitados para comandos e eventos; como o controlador processa um comando por vez, cada clique enfileira um download inteiro e a memória/fila cresce sem limite. | `let (command_tx, command_rx) = mpsc::channel();` e `let (event_tx, event_rx) = mpsc::channel();` | `mpsc::sync_channel(n)` (ex.: 8) ou coalescer/descartar comandos antigos no envio. |
| S-07 | Baixa | `crates/rustsound-youtube/src/ytdlp.rs:214-227` | Caminho informado por yt-dlp é confiado e não é canonicalizado nem confinado ao `cache_dir` antes de ser aberto pelo decodificador. | `PathBuf::from(line)` + `path.is_file()`; depois `Event::PlaybackReady { path }` → `play_file`. | `canonicalize()` e exigir `starts_with(cache_dir)` antes de retornar. |
| S-08 | Baixa | `crates/rustsound-youtube/src/ytdlp.rs:274-318` | `locate_ytdlp` confia em `RUSTSOUND_YTDLP`/`PATH` sem canonicalizar nem checar dono/permissões do binário (no Windows, sequestro por diretório gravável). | `path.is_file()` para cada candidato do `PATH`. | Canonicalizar e, no Windows, verificar ACL/proprietário; evitar diretórios graváveis pelo usuário. |
| S-09 | Baixa | `crates/rustsound-audio/src/lib.rs:45-53` | Arquivo não confiável é sondado/decodificado sem `catch_unwind` e sem limite de tamanho, e a sondagem roda na thread da UI (`drain_events` → `play_file`). | `Decoder::try_from(BufReader::new(file))` chamado de `rustsound-ui/src/lib.rs:155`; regra do vault exige `catch_unwind` para parsers. | Sondar na thread controladora, envolver a decodificação em `catch_unwind`, impor tamanho máximo. |
| S-10 | Baixa | `crates/rustsound-app/src/main.rs:30,45` | `expect` no início do processo (diretórios de projeto, spawn da thread) causa panic em vez de erro tratado. | `ProjectDirs::from(...).expect("project dirs")`, `.expect("spawn controller")`. | Retornar erro/`Box<dyn Error>` ou degradar com mensagem ao usuário. |
| S-11 | Baixa | `crates/rustsound-app/src/main.rs:149`, `crates/rustsound-app/src/cache.rs:24-60` | A evicção roda antes do download e pode apagar o arquivo que está tocando (ou o recém-baixado); no Linux o arquivo é desvinculado silenciosamente. | `evict_cache(&self.cache_dir, CACHE_LIMIT_BYTES)` sem excluir a faixa atual. | Receber o caminho ativo e nunca removê-lo; evictar após o download. |
| S-12 | Baixa | `crates/rustsound-db/src/lib.rs:60-68` | Banco aberto de caminho não canonicalizado, sem `SQLITE_DBCONFIG_DEFENSIVE`, sem `integrity_check`; um `library.db` substituído/symlinkado é aceito. | `Connection::open(path)` só com WAL/foreign_keys/trusted_schema/busy_timeout. | Canonicalizar, rodar `PRAGMA integrity_check` na abertura e habilitar modo defensivo. |
| S-13 | Baixa | `Cargo.toml:29-34` | Sem declaração/NOTICE das licenças de terceiros; há crates MPL-2.0 no grafo (copyleft fraco, exige disponibilização da fonte dos arquivos cobertos e aviso). | `symphonia*` e `webpki-roots` estão no lock; não existe `NOTICE`/`THIRD_PARTY` no repositório. | Gerar avisos de licença (`cargo-deny`/`cargo-about`) e incluir `NOTICE` no release. |
| P-01 | Baixa | `crates/rustsound-app/src/main.rs:135-140` | `upsert_track` por faixa, sem transação, gera N commits/fsync por pesquisa (25–50 por busca). | loop de `db.upsert_track(track)` dentro de `search`. | Uma transação única (`upsert_tracks(&tracks)`) ou `prepare_cached` + `BEGIN/COMMIT`. |
| P-02 | Baixa | `crates/rustsound-ui/src/lib.rs:152,178,192` | `tracks.clone()` duplica o vetor inteiro ao mesmo tempo em `queue` e `tracks`. | `self.queue.set_items(tracks.clone()); self.tracks = tracks;` | Inserir na fila e manter a lista por referência, ou compartilhar `Rc<[Track]>`. |
| P-03 | Baixa | `crates/rustsound-ui/src/lib.rs:421-451` | `on_exit` bloqueia até 2 s esperando `SessionSaved`, mas o controlador pode estar ocupado com um download longo; a sessão é perdida silenciosamente. | `recv_timeout(remaining)` com `deadline = now + 2s`; controlador processa comandos em série. | Priorizar `SaveSession` no controlador (fila separada) ou persistir a sessão periodicamente. |
| P-04 | Baixa | `Cargo.toml:31` | `eframe = "0.38"` com features padrão resolve renderizadores/deps pesadas para o que o app usa. | `Cargo.lock` contém `egui_glow`, `egui-wgpu`, `wgpu`, `glow` e `image`. | Verificar com `cargo tree -e features` e desabilitar `default-features`, habilitando só o renderizador usado. |

## Verificações que passaram
- Sem `unsafe` no código próprio; lint `unsafe_code = "deny"` aplicado a todos os crates.
- SQL parametrizado em todas as queries; `fts_query` neutraliza a sintaxe FTS5; `trusted_schema = OFF`.
- Sem invocação de shell: argumentos vão como vetor (`ytdlp.rs`), com teste cobrindo `; rm -rf /`.
- `VideoId` valida o formato na criação, no banco (`row_to_track`, `load_session`) e via serde.
- Nenhum padrão O(n²) encontrado no caminho quente; a lista da UI usa `show_rows` (virtualizada) e a busca usa índice FTS.
- Logs (`tracing`) não registram conteúdo de áudio, cookies ou tokens; erros contêm apenas mensagens.

## Observação de método
Achados de licença (S-13) e de features (P-04) foram inferidos do `Cargo.lock` porque `cargo metadata`
não pôde ser executado neste ambiente; devem ser confirmados com `cargo deny check` e `cargo tree -e features`.
