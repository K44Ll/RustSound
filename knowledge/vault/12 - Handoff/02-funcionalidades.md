---
type: handoff
tema: funcionalidades
subagente: documentador-02
data: 2026-12-16
status: concluido
tags: [rustsound, handoff, funcionalidades, matriz, youtube, mobile, acessibilidade]
---

# Handoff 02 — Matriz de funcionalidades

> [!info] Escopo e método
> Documento de handoff produzido por leitura do repositório em `/workspaces/RustSound`
> (HEAD `c35410d`, branch `main`) e dos relatórios de revisão do vault (Rodadas 1–5).
> Escrita permitida apenas neste arquivo: nenhum código foi alterado.
>
> Nesta rodada foi executado **apenas** `cargo test --workspace` (exit 0): **74 testes aprovados,
> 1 ignorado** (o teste ao vivo do YouTube). `cargo fmt` e `cargo clippy` não foram executados
> nesta rodada; o `ci.yml` do repositório os roda em `ubuntu-latest` e `windows-latest`.
> Nenhum build Android, emulador, dispositivo, teste ao vivo, teste de áudio real, sessão de
> leitor de tela ou benchmark foi executado para esta nota.

> [!warning] Documentação do vault pode estar desatualizada
> O código é a fonte de verdade. Várias notas do vault ainda descrevem um estado anterior
> ("implementação não iniciada", "sem Cargo.toml", "mobile sem resolução de stream").
> As divergências encontradas estão listadas na seção 5.

## 0. Resumo executivo

- **Desktop**: walking skeleton funcional. Busca YouTube (InnerTube, com fallback para `yt-dlp`),
  download para cache limitado, reprodução com `rodio`/`cpal`, transporte básico, fila de domínio,
  playlists simples, persistência de sessão e SQLite com FTS5. UI egui com temas claro/escuro
  seguindo o sistema.
- **Cobertura de testes**: boa no domínio, nos parsers offline e no banco; **ausente** no motor de
  áudio, no controlador do binário, na fila/transporte/playlist/sessão da UI, na navegação por
  teclado e em todo o playback mobile.
- **Integrações Windows**: SMTC, bandeja e instância única existem apenas na branch `agent/win`
  (commit `9bef8b1`), **fora da `main`**, e só têm testes puros executados em Linux. Não há
  evidência de execução em Windows.
- **Mobile**: casca Flutter + núcleo Rust via `flutter_rust_bridge` (busca, resolução de stream e
  formatação de duração), `just_audio` e `audio_service`. APK **debug-signed**, instalado apenas em
  emulador; reprodução real do YouTube **não comprovada** em dispositivo.
- **Nenhum número de performance foi medido.** Qualquer meta no vault é meta, não resultado.

---

## 1. Legenda

Estados usados na coluna **Estado**:

| Estado | Significado |
|---|---|
| **implementada e verificada** | Existe e há teste automatizado executado cobrindo o comportamento principal. |
| **implementada não testada** | Existe no código, mas não há teste (ou só teste de outra camada) para o comportamento. |
| **parcial** | Parte do fluxo existe; o restante está ausente ou não ligado à UI/produto. |
| **planejada** | Só existe em requisito, ADR, documentação ou branch não integrada. |
| **descontinuada** | Direção abandonada ou explicitamente descartada para o caminho atual. |
| **com problema conhecido** | Existe, mas há defeito de severidade relevante registrado em revisão. |

Plataformas: **D** = desktop (Linux para desenvolvimento; Windows 10/11 é o alvo),
**M** = Android, **C** = código compartilhado (domínio/núcleo).

Convenção de **O que foi realmente executado**: salvo indicação contrária, refere-se à suíte
`cargo test --workspace` executada nesta rodada (74 aprovados, 1 ignorado). "Nenhum teste" significa
que não há teste automatizado daquela funcionalidade no repositório. A suíte `flutter test`
(2 testes) não foi reexecutada nesta rodada; o resultado citado vem da nota de estado do vault.

---

## 2. Matriz

### 2.1 Fonte YouTube, busca e download

| Funcionalidade | Plataforma | Estado | Onde está no código | Testes existentes | O que foi realmente executado | Limitações | Próximos passos |
|---|---|---|---|---|---|---|---|
| Busca YouTube via InnerTube (`WEB`) | D, M (núcleo) | implementada não testada (ao vivo); parser verificado offline | `crates/rustsound-youtube/src/innertube.rs:81-102` (busca), `:284-326` (parser); desktop `crates/rustsound-app/src/main.rs:143-190`; mobile `mobile/rustsound-mobile/src/api.rs:44-50` | 3 unitários em `innertube.rs`; 11 em `tests/innertube.rs` com fixture `tests/fixtures/innertube_search.json` | Suíte do workspace: testes offline do parser e da construção do corpo passaram. Nenhum teste ao vivo. A nota mobile registra uma busca InnerTube real feita manualmente no host. | `clientVersion` é de janeiro de 2025; sem PO token; resposta vazia é ambígua (pode ser "sem resultados" ou mudança de esquema); sem cancelamento; no desktop roda na thread única do controlador e pode bloqueá-la (R3-S-01). | Teste de contrato ao vivo (`#[ignore]`), atualizar contexto/cliente, multi-cliente com fallback, medir latência. |
| Fallback de busca para `yt-dlp` | D | implementada não testada | `crates/rustsound-app/src/main.rs:157-176` | Nenhum teste do `Controller` nem da matriz de fallback (R5-BE-03). O parser do `yt-dlp` é testado separadamente. | Nada do binário foi testado automaticamente. | Resposta vazia legítima ainda dispara o fallback, que pode custar até 60 s (R5-BE-01); cookies não chegam ao InnerTube (R3-BE-03); erro de uma fonte pode mascarar a outra. | Extrair a escolha da fonte para função pura e testar as combinações InnerTube ok/vazio/erro × gateway ok/erro; timeout curto no fallback. |
| Descoberta do `yt-dlp` e cookies | D | parcial | `crates/rustsound-youtube/src/ytdlp.rs:147-198` (cookies), `:429-473` (`locate_ytdlp`); `crates/rustsound-app/src/main.rs:88-97` | `cookies_are_forwarded_to_ytdlp`; `locate_ytdlp` não tem teste direto | Suíte do workspace: o teste de cookies passou com `FakeRunner`. Nenhum processo real. | `RUSTSOUND_YTDLP` inválido é ignorado em silêncio (YT-13); binário do PATH não é canonicalizado nem tem dono/permissões checados (S-08); cookies não são documentados no README (só em `AGENT_ONBOARDING.md`). | Erro explícito para variável inválida, validar no startup, documentar as variáveis, checar o binário. |
| Busca via `yt-dlp` e parser JSON | D | implementada não testada (ao vivo) | `crates/rustsound-youtube/src/ytdlp.rs:232-249`, `:482-542` | 3 unitários (`parses_search_results_and_skips_invalid_entries`, `rejects_payload_without_entries`, `search_passes_the_query_as_one_argument`); `tests/live.rs` é `#[ignore]` | Suíte do workspace: os 3 testes com `FakeRunner` passaram. Nenhum processo `yt-dlp` real. | Sem teste de processo real no CI; `--flat-playlist` pode omitir duração; o parser não aplica o `limit` (YT-11); saída truncada em 1 MiB vira erro de JSON enganoso (R5-YT-02). | Teste ao vivo, aplicar limite no parser, sinalizar truncamento. |
| Resolução de URL de áudio via `yt-dlp` (`resolve_stream`) | D (interno) | implementada não testada; não usada pelo binário | `crates/rustsound-youtube/src/ytdlp.rs:251-286` | 5 testes (`resolve_rejects_opus_webm_streams`, `resolve_rejects_urls_without_mime`, `resolve_accepts_mp4_aac_streams`, `timeout_is_classified_as_network`, `failed_run_is_classified`) | Suíte do workspace: testes com `FakeRunner` passaram. Nenhum chamador em `main.rs` (o desktop usa `download_audio`). | Sem uso no produto desktop; sem teste ao vivo; URL expira e é amarrada ao cliente/IP. | Decidir se o desktop usa streaming em vez de baixar; caso contrário, documentar como API interna. |
| Resolução de URL de áudio via InnerTube player | M (núcleo), D (interno) | implementada não testada (ao vivo) | `crates/rustsound-youtube/src/innertube.rs:109-136`, `:185-237`; mobile `mobile/rustsound-mobile/src/api.rs:64-73` | 6 em `crates/rustsound-youtube/tests/player.rs`; nenhum teste ao vivo | Suíte do workspace: testes offline passaram. Nenhuma reprodução real no Android. | Contexto `ANDROID` com User-Agent de Chrome desktop (R5-YT-04); sem decifra de assinatura/`n`; sem PO token; URL expira; só MIME decodificável e hosts YouTube/googlevideo permitidos (após R5-YT-01/03 e R5-S-03). | Alinhar cliente e UA, teste ao vivo `#[ignore]`, tratar 403, avaliar PO token. |
| Download de áudio para cache e reuso | D | implementada não testada (ao vivo) | `crates/rustsound-youtube/src/ytdlp.rs:288-334`, `:382-405`; `crates/rustsound-app/src/main.rs:192-208` | 5 testes em `ytdlp.rs` (arquivo reportado, cache reusado, cache de outro vídeo ignorado, flags de endurecimento, Opus rejeitado) | Suíte do workspace: os 5 testes com `FakeRunner` passaram. Teste ao vivo ignorado. | Sem cancelamento; bloqueia o controlador (R3-S-01); rejeita Opus/WebM; cache por *stem* sem expiração; caminho de saída não é confinado ao cache (P2-05); corrida de cache entre processos (YT-06). | Cancelamento, confinar o caminho retornado, teste ao vivo, política de expiração. |
| Cache de áudio limitado (512 MiB) | D | implementada e verificada | `crates/rustsound-app/src/cache.rs:24-61`; chamada em `main.rs:192-195` | 6 unitários em `cache.rs` | Suíte do workspace: os 6 testes de evicção passaram. | Evicção ocorre antes do download, não depois (o cache pode ultrapassar o limite pelo tamanho do arquivo novo); pode remover o arquivo em reprodução (R2-FN-03); é FIFO por `mtime`, não LRU de acesso; sem trava entre instâncias. | Nunca remover o arquivo atual; evictar após o download; LRU real; lock entre instâncias. |
| Execução endurecida de processo (`ProcessRunner`) | D | implementada não testada (processo real) | `crates/rustsound-youtube/src/ytdlp.rs:55-132` | Apenas indiretos via `FakeRunner`; nenhum teste do `ProcessRunner` real | Nenhum teste com processo real. | Truncamento em 1 MiB é silencioso e `success` continua `true` (R5-YT-02); a árvore de processos não é morta no timeout (P2-08); netos podem manter os pipes abertos. | Teste com processo real que excede o cap; matar a árvore; reportar truncamento. |

### 2.2 Reprodução, fila, sessão, playlists e persistência (desktop)

| Funcionalidade | Plataforma | Estado | Onde está no código | Testes existentes | O que foi realmente executado | Limitações | Próximos passos |
|---|---|---|---|---|---|---|---|
| Motor de áudio local (`rodio`/`cpal`) | D | com problema conhecido | `crates/rustsound-audio/src/lib.rs:24-86` | Nenhum (`rustsound-audio` não tem `#[test]`) | Nenhum teste automatizado. A UI usa `FakeAudio`; o exemplo `examples/decode.rs` não é teste. | A-01 `Player::clear()` pode bloquear a UI; A-02 motor na thread da UI; A-05 dispositivo perdido não é tratado; A-11 decode dentro do callback do cpal; A-12 contraria a ADR-0002 (motor próprio); A-14 ordem de drop; A-16 perde `byte_len`; A-17 erro de decode vira `String`. | Thread de áudio dedicada com comandos (ADR-0002), backend simulado para testes, tratar perda de dispositivo, rampa de volume. |
| Transporte (play/pause, parar, próxima, volume) | D | parcial | `crates/rustsound-ui/src/lib.rs:352-409` | `tests/playback.rs` (3) cobrem `PlaybackReady` e falha, não os botões | Suíte do workspace: 3 testes de UI com `FakeAudio` passaram. Nenhuma reprodução real. | Sem seek, anterior, mute, shuffle ou repeat; sem barra de progresso; `AudioControl::position()` nunca é usado; "Parar" limpa `now_playing` e desabilita "Tocar" (F-28); o booleano `playing` pode divergir do motor (A-09). | Ampliar `AudioControl` (seek/duração), máquina de estados no motor, botões anterior/mute/repeat/shuffle. |
| Avanço automático ao fim da faixa | D | parcial; com problema conhecido | `crates/rustsound-ui/src/lib.rs:608-617` | Nenhum | Nenhum teste automatizado. | Polling de `is_finished()` a cada 200 ms em vez de evento (A-03); falha de decodificação é indistinguível de fim (A-04); faixa com erro interrompe a fila (F-08). | Eventos `TrackEnded`/`Error` do motor; pular faixa com erro e continuar. |
| Fila de reprodução (domínio) | C, D | parcial | `crates/rustsound-core/src/queue.rs:19-151`; uso em `crates/rustsound-ui/src/lib.rs:168-242`, `:352-409`, `:411-524` | 9 unitários no core (incluindo repeat, remoção, `play_next`, `clear_upcoming`) | Suíte do workspace: os 9 testes de domínio passaram. Nenhum teste de UI da fila. | Sem painel de fila; sem adicionar/remover/reordenar pela UI; `play_next`, `push_back`, `remove` e `clear_upcoming` não são usados; busca e playlist substituem a fila; shuffle não existe; repeat não tem controle (F-01/02/06). | Painel de fila, separar contexto de fila manual, expor repeat/shuffle. |
| Cursor da fila sincronizado com a faixa tocada | D | implementada não testada | `crates/rustsound-ui/src/lib.rs:458-468`, `:384-391`, `:509-523` | Nenhum teste de regressão | Nenhum teste. | Corrigido para clique, Enter e "Próxima" durante `preparing` (`3352141`, `a996633`); sem teste que impeça a regressão. | Teste kittest cobrindo clique/Enter/Próxima durante preparação. |
| Sessão: salvar ao sair e restaurar ao abrir | D | parcial | `crates/rustsound-ui/src/lib.rs:647-692`; `crates/rustsound-app/src/main.rs:211-244`, `:313-335`; `crates/rustsound-db/src/lib.rs:266-324`; `0002_session.sql` | 4 testes de banco (`session_roundtrips`, `session_is_replaced_not_appended`, `empty_session_roundtrips`, `upgrades_a_schema_v1_database`); nenhum teste de UI | Suíte do workspace: os 4 testes de banco passaram. Nenhum teste do fluxo sair/abrir na UI. | Não salva posição de reprodução (F-09); não retoma tocando; salva só ao sair e bloqueia até 2 s (UX-14); cursor por vídeo falha com duplicatas (R3-DB-01); leitura não atômica (R2-DB-01); banco ausente é tratado como sucesso. | Persistir posição, salvar periódico/assíncrono, transação única, cursor por índice. |
| Playlists (criar, adicionar atual, tocar) | D | parcial | UI `crates/rustsound-ui/src/lib.rs:271-350`; app `crates/rustsound-app/src/main.rs:246-299`; banco `crates/rustsound-db/src/lib.rs:167-212`, `:244-260` | 2 testes de banco (`playlists_keep_order_and_reject_duplicates`, `playlists_report_track_counts`); nenhum de UI | Suíte do workspace: os 2 testes de banco passaram. A UI de playlists não foi testada automaticamente. | Sem renomear/excluir/remover/reordenar; sem detalhe da playlist; nome duplicado vira mensagem de erro; só "Adicionar atual" e "Tocar playlist"; não existe no mobile (F-10). | CRUD completo, reordenação, detalhe, testes kittest. |
| Busca FTS local da biblioteca | D (interno) | implementada e verificada | `crates/rustsound-db/src/lib.rs:126-140`, `:376-387`; tabelas/triggers em `0001_init.sql` | `search_matches_prefix_and_diacritics`, `hostile_fts_input_is_neutralised` | Suíte do workspace: os testes FTS passaram. | Não é chamada pela UI; a busca visível vai ao YouTube. | Usar numa tela de biblioteca ou remover para não manter código morto. |
| Histórico de reprodução | D (interno) | parcial | `crates/rustsound-app/src/main.rs:200-205`; `crates/rustsound-db/src/lib.rs:146-161` | `history_requires_a_known_track` | Suíte do workspace: o teste passou. | Registrado após o download e antes de tocar de fato (R2-FN-04); sem tela; sem poda (DB-05). | Registrar no início real da reprodução; tela e poda. |
| Migrações e pragmas SQLite | D | implementada e verificada | `crates/rustsound-db/src/lib.rs:60-92`; `migrations/0001_init.sql`, `0002_session.sql` | `migrations_are_idempotent`, `upgrades_a_schema_v1_database` (pragmas exercitados indiretamente) | Suíte do workspace: os 2 testes passaram. | Sem teste de concorrência de migração entre processos (R2-DB-03); sem teste de backup/integridade. | Teste multiprocesso, verificação de integridade e backup. |
| Configurações (pastas, tema, dispositivo de saída, atalhos) | D | planejada | Ausente. A tabela `settings` existe em `0001_init.sql:36-39`, sem uso. | Nenhum | Nada. | RF-32/33/34 não implementados; tema não tem override manual. | Tela de configurações persistida em `settings`. |
| Biblioteca local de arquivos (pastas, varredura, tags, indexação incremental) | D | descontinuada (direção substituída) | Ausente no código. RF-01..08 e o Escopo do MVP antigo ainda listam. | Nenhum | Nada. | A direção atual é YouTube-first (ADR-0011; `AGENT_ONBOARDING.md` §Contexto). Os requisitos de produto antigos continuam no vault. | Atualizar requisitos/escopo ou reabrir a decisão explicitamente. |

### 2.3 UI, teclado, acessibilidade e temas (desktop)

| Funcionalidade | Plataforma | Estado | Onde está no código | Testes existentes | O que foi realmente executado | Limitações | Próximos passos |
|---|---|---|---|---|---|---|---|
| Campo de busca e envio (botão/Enter) | D | implementada e verificada (fluxo básico) | `crates/rustsound-ui/src/lib.rs:244-269` | `empty_state_shows_the_initial_message`, `search_button_sends_a_search_command_and_marks_the_ui_pending`, `enter_key_sends_a_search_command`, `search_results_are_listed` | Suíte do workspace: os 4 testes kittest de `tests/search.rs` passaram. | Enter é engolido quando o foco está no slider (R5-FE-02); setas da lista são desligadas com qualquer widget focado (R5-UX-02). | Consumir a tecla no widget que a atende; foco próprio da lista. |
| Lista de faixas (virtualizada, seleção, clique) | D | parcial | `crates/rustsound-ui/src/lib.rs:411-524` | `search_results_are_listed`; nenhum teste de clique/seleção | Suíte do workspace: o teste de renderização passou. | Ids agora são únicos por `(video_id, index)` (R5-FE-01 corrigido em `a996633`); a linha inteira é clicável (`9abc06b`); o offset do `ScrollArea` não é resetado ao trocar de lista (R4-FE-07); sem teste de clique. | Testes de clique e de teclado. |
| Navegação por teclado na lista (setas/Home/End/Enter) | D | parcial | `crates/rustsound-ui/src/lib.rs:422-469` | Nenhum teste específico (R3-FE-08 aberto) | Nenhum. | A guarda `no_widget_focus` desliga as setas quando outro widget tem foco; Enter não funciona com foco em widget não clicável; seleção não move o foco AccessKit nem é anunciada (R3-A11Y-03). | Foco explícito na lista, testes kittest de teclado. |
| Acessibilidade desktop (AccessKit/UIA) | D | parcial | Base em egui/eframe (AccessKit padrão); rótulos em `crates/rustsound-ui/src/lib.rs:249-257`, `:404-405`; helpers kittest em `tests/support/mod.rs` | Nenhum teste dedicado; os testes kittest consultam a árvore por rótulo | Os testes de UI consultam a árvore AccessKit. Nenhuma sessão NVDA/Narrator foi registrada. | Sem live regions/anúncios (A11Y-02); seleção não é anunciada; sidebar só redimensiona por arrasto de 3 px (R5-A11Y-02); sem teste de 200% de escala ou alto contraste. | Live region, foco na lista, testes manuais com leitores de tela. |
| Temas claro/escuro (paleta e espaçamento) | D | parcial | `crates/rustsound-ui/src/lib.rs:536-591` (espaçamento e paletas), `:597-606` (aplicação) | Nenhum snapshot | Nenhum teste visual. | Segue o tema do sistema (`ThemePreference::System` é o default do egui 0.38), sem alternância manual; tokens aplicados parcialmente (V-01); sem snapshot dos dois temas. | Toggle nas configurações, snapshots, alto contraste e "reduzir movimento". |
| Painel de playlists redimensionável | D | implementada não testada | `crates/rustsound-ui/src/lib.rs:271-350`, `:621-625` | Nenhum | Nenhum. | A única operação por ponteiro é arrastar a alça (raio de 8 px); sem alternativa por teclado/clique duplo (R5-A11Y-02); lista sem ids estáveis (R3-FE-05). | `show_collapsible`, alvo de 24 px, testes. |
| Now playing / capa / metadados | D | parcial | `crates/rustsound-ui/src/lib.rs:392-397` | `playback_ready_plays_the_file_and_shows_now_playing` | Suíte do workspace: o teste de UI passou. | Mostra só título/artista; `thumbnail_url` nunca é renderizada; sem tela Now Playing nem progresso (F-22). | Capa, duração, progresso e tela dedicada. |
| Atalhos globais e mapa de atalhos | D | planejada | Ausente; só Enter/setas locais | Nenhum | Nada. | RF-34; sem Ctrl+K/Ctrl+F/espaço/atalhos de mídia. | Mapa centralizado, tela de ajuda, `global-hotkey` na camada de plataforma. |

### 2.4 Integrações de plataforma (Windows/desktop)

> [!note] Branch, não `main`
> Os itens desta seção vêm da branch `agent/win` (commit `9bef8b1`, worktree `/tmp/opencode/wt-win`),
> que está **1 commit à frente e 58 atrás da `main`** e não foi integrada. O `AGENTS.md` a descreve
> como "a integrar".

| Funcionalidade | Plataforma | Estado | Onde está no código | Testes existentes | O que foi realmente executado | Limitações | Próximos passos |
|---|---|---|---|---|---|---|---|
| SMTC / teclas de mídia | D (Windows) | implementada não testada (branch) | `crates/rustsound-platform/src/media.rs` (branch); ligação em `crates/rustsound-app/src/main.rs` (branch) | 3 unitários de configuração/stub Linux em `media.rs` + `media_events_map_to_transport_commands` no app | Apenas testes puros em Linux. Nenhuma execução em Windows; a branch não está na `main`. | Sem validação real do SMTC; progresso não é publicado (`progress: None`); play/pause/toggle são colapsados em `PlayPause`; sem teste de integração. | Integrar na main, validar em Windows 10/11, publicar progresso e metadados. |
| Bandeja do sistema | D (Windows) | parcial (branch; feature `tray` desligada no app) | `crates/rustsound-platform/src/tray.rs` (branch). A feature `tray` não é habilitada por `rustsound-app`. | 3 unitários (dimensões do ícone, transparência, stub Linux) | Apenas testes puros em Linux. Nada em Windows. | Não integrada ao app; sem menu de transporte validado; ícone 16×16; sem teste real. | Habilitar a feature, menu completo, validar no Windows. |
| Instância única | D (Windows); M (`singleTop`) | parcial (branch) | `crates/rustsound-platform/src/instance.rs` (branch), `main.rs` (branch); `AndroidManifest.xml:13` tem `launchMode="singleTop"` | 4 unitários (nome do mutex, sanitização, argumentos encaminháveis) | Apenas testes puros em Linux. Nada em Windows. | Só detecta e encerra; **não encaminha argumentos** à instância existente (ADR-0007); sem teste real; fora da main. | IPC (named pipe) para "abrir com", validar no Windows. |
| Fechar para bandeja / restaurar janela | D | planejada (base na branch) | `crates/rustsound-platform/src/tray.rs` (branch) define `TrayCommand::ToggleWindow` e `Quit`; sem integração no app | Nenhum teste de integração | Nada. | Hoje fechar = sair; sem mini player. | Integrar bandeja e opção de configuração. |
| Instalador, assinatura, auto-update | D, M | planejada (desktop); parcial (mobile debug-signed) | `.github/workflows/release-windows.yml` gera ZIP portátil; `mobile/app/android/app/build.gradle.kts` usa a chave de debug no release | Nenhum | O workflow de release não foi executado nesta sessão. | Sem MSIX/MSI/instalador; sem assinatura; SmartScreen; APK debug-signed (R4-S-03); o workflow não gera APK (empacota só Windows + código mobile). | Definir instalador, assinatura, keystore de release e job Android. |

### 2.5 Mobile (Android)

| Funcionalidade | Plataforma | Estado | Onde está no código | Testes existentes | O que foi realmente executado | Limitações | Próximos passos |
|---|---|---|---|---|---|---|---|
| Núcleo Rust mobile / FFI (`search`, `resolveStream`, `formatDuration`) | M | parcial | `mobile/rustsound-mobile/src/api.rs:44-84`, `lib.rs`; bindings gerados em `mobile/app/lib/src/rust/` | 2 unitários (`format_duration`, `tracks_convert_across_the_boundary`) | Suíte do workspace: os 2 testes da crate mobile passaram no host. Segundo a nota de estado, a ponte Rust↔Flutter foi exercitada com uma falha do Rust visível na UI. | Sem controlador, fila ou SQLite no mobile; sem teste Dart da FFI; `resolve_stream` sem teste; sem PO token. | Testes de contrato FRB e controlador mobile com banco. |
| UI Flutter (busca, lista, transporte) | M | implementada não testada (com backend real) | `mobile/app/lib/main.dart:102-291` | 2 widget tests em `mobile/app/test/widget_test.dart`, ambos com `DemoBackend` | A nota registra `flutter test` com 2 aprovados (não reexecutado aqui). Nenhum teste com `RustBackend` ou áudio. | Sem fila, playlist ou tema claro; botões anterior/próxima são `onPressed: () {}`; sem progresso; `DemoBackend` permanece no código de produção. | Testes com backend fake injetado e golden; separar demo do caminho de produção. |
| Reprodução YouTube no Android (`just_audio`) | M | implementada não testada | `mobile/app/lib/main.dart:160-184`; `pubspec.yaml` (`just_audio ^0.10.6`) | Nenhum | Nenhum teste. A nota diz que só o tom WAV local de demonstração foi tocado. | Re-resolve o stream e reinicia a posição a cada retomada, sem guarda de concorrência (R5-S-01); sem validação em dispositivo; URL expira/403; sem cache. | Guardar a URL resolvida, uma resolução em voo, estado via `playingStream`, teste em aparelho. |
| `audio_service` / MediaSession / notificação | M | parcial | `mobile/app/lib/audio_handler.dart:1-52`; `MainActivity.kt`; `AndroidManifest.xml:37-51` | Nenhum | Nenhum teste. A árvore de acessibilidade do emulador não valida mídia. | `play`/`pause`/`seek`/`stop` existem; os botões skip são anunciados mas `skipToNext`/`skipToPrevious` não são implementados; `mediaItem` nunca é publicado (notificação sem metadados); `POST_NOTIFICATIONS` ausente no manifesto; sem validação. | Fila/`mediaItem`, handlers de skip, permissão, teste em aparelho. |
| Reprodução em background (foreground service) | M | implementada não testada | Manifesto (`FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `WAKE_LOCK`, serviço `AudioService`, receiver); configuração `ongoing: true` em `main.dart:69-76` | Nenhum | Nada. O emulador sem DNS não testou áudio de rede. | Não comprovada em dispositivo; Android 17 exige FGS correto; notificação sem metadados; foco de áudio/interrupções não tratados explicitamente. | Teste em aparelho real com tela apagada, fone/Bluetooth e chamada. |
| Acessibilidade mobile | M | parcial | Widgets Material padrão em `main.dart` | Nenhum teste de a11y | A árvore de acessibilidade foi conferida no emulador (nota de estado). Nenhuma sessão TalkBack. | `IconButton`s não têm `tooltip`/rótulo semântico explícito no código; sem teste TalkBack; UI não foi inspecionada visualmente (capturas em branco no emulador). | Rótulos semânticos, teste TalkBack, contraste. |
| Temas mobile | M | parcial | `mobile/app/lib/main.dart:108-127` | Nenhum | Nada. | Apenas tema escuro fixo (`Brightness.dark`); não segue o sistema; sem tema claro. | `ThemeMode.system` e tema claro. |
| APK / empacotamento mobile | M | implementada não testada (produto) | `mobile/app/android/`, `mobile/build-rust-android.sh`, `jniLibs` (não versionados), `pubspec.yaml` | Nenhum | A nota registra APK compilado e instalado no emulador; `AGENT_ONBOARDING` registra APK nas releases. Sem aparelho real. | Debug-signed; sem CI Android; o workflow de release não gera APK; rede não validada no emulador. | CI com Flutter/SDK, assinatura de release, teste em aparelho. |
| Fila, playlists, sessão e banco no mobile | M | planejada | Ausente: `api.rs` só expõe busca/resolução/duração; `main.dart` não tem fila | Nenhum | Nada. | O mobile não reusa `rustsound-db` nem a fila do core; sem persistência. | Controlador mobile com SQLite e fila, conforme [[01-arquitetura-e-modulos]]. |
| PO Token / BotGuard / WebView | D, M | planejada (não implementada) | Ausente; discussão em `mobile/docs/02-youtube-audio.md` | Nenhum | Nada. | Sem PO token a reprodução pode falhar; a decisão "sem WebView" conflita com a forma prática de gerar token no Android. | Decisão de produto, estratégia multi-cliente tokenless, medir taxa de sucesso. |
| `yt-dlp` no Android | M | descontinuada (não portada) | Ausente; justificativa em `mobile/README.md` e `mobile/docs/02-youtube-audio.md` | Nenhum | Nada. | Exigiria Python + ffmpeg + runtime JS e traria GPL; não é caminho de produto. | Manter `yt-dlp` só no desktop. |

---

## 3. Resumo por estado

| Estado | O que se aplica hoje |
|---|---|
| **implementada e verificada** | `VideoId`/`Track` e fila no domínio; migrações e FTS do SQLite; evicção de cache; fluxo básico de busca na UI (4 testes kittest). |
| **implementada não testada** | Busca e download reais via YouTube; `ProcessRunner`; painel de playlists; SMTC e bandeja (branch); reprodução e background no mobile; APK como produto. |
| **parcial** | Transporte, fila na UI, sessão, playlists, acessibilidade, temas, `audio_service` mobile, FFI mobile. |
| **planejada** | Tela de configurações, atalhos globais, fechar-para-bandeja, instalador/assinatura, fila/banco no mobile, PO token. |
| **descontinuada** | Biblioteca local de arquivos como núcleo do produto; `yt-dlp` no Android. |
| **com problema conhecido** | Motor de áudio (`rodio`) e avanço de faixa; itens A-01..A-17, R5-S-01, R3-S-01, R3-DB-01, V-01, A11Y-02 permanecem abertos. |

---

## 4. Lacunas de teste explícitas

Nada abaixo tem teste automatizado no repositório:

- **Motor de áudio** (`rustsound-audio`): zero testes; nenhum backend simulado.
- **Controlador do binário** (`rustsound-app`): a matriz de fallback da busca, a restauração de sessão e a correlação comando/evento não têm testes; só `cache.rs` tem.
- **UI**: playlists, sessão, fila, botões do transporte, clique na lista e navegação por teclado não têm testes; só busca, renderização de resultados e dois cenários de reprodução/falha.
- **Integração Windows** (branch): SMTC, bandeja e mutex só têm testes puros; nunca rodaram em Windows.
- **Mobile**: nenhum teste de playback, `audio_service`, background, acessibilidade ou da ponte FFI no lado Dart; os 2 widget tests usam `DemoBackend`.
- **Ao vivo**: `crates/rustsound-youtube/tests/live.rs` é `#[ignore]`; depende de rede + `yt-dlp`.
- **Manual**: nenhuma sessão NVDA/Narrator/TalkBack, nenhuma captura visual dos temas, nenhum teste em aparelho Android real.
- **Performance**: nenhum benchmark ou medição.

---

## 5. Contradições documentais encontradas

| Documento | Diz | O que o código/execução mostra |
|---|---|---|
| `00 - Dashboard/Dashboard.md:15` | "72 testes" | A execução desta rodada: **74 aprovados + 1 ignorado** (75 funções `#[test]`). `AGENTS.md` já diz 74. |
| `00 - Dashboard/Estado do Projeto.md:27` | "Implementação: não iniciada; sem Cargo.toml" | O workspace, os crates e releases `v1.0.0`–`v1.0.5` existem. Nota antiga do período de planejamento. |
| `mobile/README.md:3` | "Nenhum APK foi gerado" | Há `jniLibs` compilados, árvore de build Android e a nota de estado registra APK instalado no emulador e anexado a release. |
| `10 - Pesquisa/Port Android - Estado 2026-12-16.md:24-25` | Resolução de stream "não existe"; `audio_service` "não integrado" | O HEAD tem `resolve_stream` na FFI (`api.rs:64-73`, commits `f55e103`/`ad1394e`) e `audio_handler.dart` + serviço no manifesto (commit `9ee4152`). A nota não acompanhou os commits. |
| Notas de release antigas | "Playlists e temas ainda não aparecem na interface" | A UI atual tem painel de playlists e paletas clara/escura aplicadas (ainda sem toggle manual). |
| `mobile/README.md` vs. docs | "APK inexistente" / "43,1 MB de scaffold" / "61,3 MB na v1.0.3" | São momentos diferentes do port; nenhum número deve ser tomado como estado atual sem recompilar. |

---

## 6. Próximos passos priorizados

1. **Validar e integrar a branch `agent/win`** (SMTC, bandeja, instância única) em Windows 10/11; hoje é o maior recurso pronto porém invisível na `main`.
2. **Validar o APK em aparelho Android real**: rede, reprodução YouTube, background, notificação, fone/Bluetooth, TalkBack. Assinar com keystore de release antes de chamar de produto.
3. **Motor de áudio conforme ADR-0002**: thread dedicada, `seek`/posição, perda de dispositivo, backend simulado para testes; resolver A-01.
4. **Completar a UI**: seek, anterior, mute, repeat, shuffle, painel de fila, pular faixa com erro, retomada de sessão com posição.
5. **Correlacionar comandos/eventos e permitir cancelamento** no controlador (R3-S-01 e pendências de backend); evita resposta antiga sobrescrevendo a nova.
6. **Mobile**: fila, SQLite/sessão, handlers de skip, `mediaItem`, testes de contrato FFI e CI Android.
7. **Reconciliar a documentação** (seção 5) e rodar a Rodada 6 de revisores.

---

## Fontes internas consultadas

- Código: `crates/*/src`, `crates/*/tests`, `crates/*/migrations`, `mobile/rustsound-mobile/src`, `mobile/app/lib`, `mobile/app/test`, `mobile/app/android`.
- Configuração: `Cargo.toml`, `rust-toolchain.toml`, `.github/workflows/{ci,release-windows}.yml`, `mobile/build-rust-android.sh`, `mobile/flutter_rust_bridge.yaml`.
- Vault: [[Revisão Round 1]], [[Revisão Round 2]], [[Revisão Round 3]], [[Revisão Round 4 e 5]], relatórios das Rodadas 1–5 em `10 - Pesquisa/Revisões/`, [[Port Android - Estado 2026-12-16]], [[Acessibilidade]], [[Estratégia de Testes]], [[ADR-0011 - Fonte de música YouTube]].
- Handoffs irmãos: [[01-arquitetura-e-modulos]], [[03-audio-e-banco]], [[05-seguranca-performance-divida]].
