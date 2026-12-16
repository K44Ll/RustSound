---
type: handoff
agente: "05 - Documentador"
rodada: 1
data: 2026-12-16
status: aberta
tags: [rustsound, handoff, seguranca, performance, divida-tecnica]
---
# Handoff 05 - Segurança, Performance e Dívida Técnica

> [!info] Escopo e método
> Documento de handoff produzido por leitura do repositório em `HEAD c35410d` (branch `main`) e dos relatórios de revisão no vault (Rodadas 1–5 em `10 - Pesquisa/Revisões/`). **Nenhum build, teste ou benchmark foi executado para esta nota.** Cada item traz evidência `arquivo:linha` verificada no código atual ou cita o ID da revisão de origem. Itens já corrigidos no HEAD não entram no inventário; correções parciais estão marcadas como tal.

> [!warning] Regra de números de performance
> **Não existe nenhum benchmark medido do RustSound.** [[Benchmarks]] está vazio (`status: vazio`) e todas as metas são propostas. Qualquer número neste documento é **meta**, nunca resultado.

## 1. Estado em uma frase

O desktop é um workspace de 7 crates com 75 funções `#[test]` em Rust, busca InnerTube + `yt-dlp`, SQLite com FTS5 e UI egui; o mobile Android é uma casca Flutter + núcleo Rust via `flutter_rust_bridge`, com APK publicado historicamente assinado com chave de debug e **sem validação em dispositivo real**. A base de segurança é razoável (sem `unsafe` próprio, SQL parametrizado, `VideoId` validado, sem segredos versionados), mas faltam os controles de cadeia de suprimentos, integridade de binários externos, limites de recursos nos canais e o motor de áudio previsto na ADR-0002.

---

# 2. SEGURANÇA E CONFIABILIDADE

## 2.1 Fronteiras e superfícies (o que o código realmente faz)

| Superfície | Implementação atual | Evidência |
|---|---|---|
| Entrada de vídeo | `VideoId` só aceita 11 chars `[A-Za-z0-9_-]`, validado na criação, no serde e na restauração do banco | `crates/rustsound-core/src/model.rs:21-32`, `crates/rustsound-db/src/lib.rs:327-329` |
| Processo externo | `Command` com `Vec<String>`, `stdin` nulo, sem shell; `CREATE_NO_WINDOW` no Windows | `crates/rustsound-youtube/src/ytdlp.rs:62-74` |
| Saída do processo | pipes drenados em threads, cap de 1 MiB por pipe, deadline de 10 s para coleta | `crates/rustsound-youtube/src/ytdlp.rs:84-125` |
| Rede (InnerTube) | endpoint HTTPS fixo, corpo limitado a 8 MiB, timeout global de 20 s, UA de navegador | `crates/rustsound-youtube/src/innertube.rs:24-41`, `:87-101` |
| URL de mídia | exige `http(s)` e host `youtube.com`/`googlevideo.com` (allowlist) | `crates/rustsound-youtube/src/innertube.rs:143-157` |
| SQL | todas as queries parametrizadas; FTS construído por `fts_query` com termos citados | `crates/rustsound-db/src/lib.rs:98-140`, `:376-387` |
| SQLite | WAL, `foreign_keys=ON`, `trusted_schema=OFF`, `busy_timeout=5s`, migração em transação `IMMEDIATE` | `crates/rustsound-db/src/lib.rs:60-92` |
| Decodificação | `symphonia-all` via `rodio` (todos os codecs habilitados) | `Cargo.toml:30`; `Cargo.lock` contém `symphonia-codec-*`, `symphonia-format-*` |
| Segredos | nenhum token/chave/cookie/keystore versionado; `GITHUB_TOKEN` só por env no `opencode.json` | `git ls-files` (nenhum `.jks`, `.env`, cookie); `opencode.json:14` |

## 2.2 Processos externos e argumentos

- **Pontos fortes:** sem shell, argumentos vetoriais (teste cobre `lo-fi; rm -rf /` como um único argumento em `crates/rustsound-youtube/src/ytdlp.rs:613-624`), timeout por operação (60 s busca/resolução, 900 s download, `:51-53`), kill do filho no timeout (`:109-118`).
- **Riscos remanescentes:**
  - `P2-05` Caminho informado pelo `yt-dlp` não é canonicalizado nem confinado ao diretório de cache (`ytdlp.rs:320-333`).
  - `P2-06` `locate_ytdlp` confia em `RUSTSOUND_YTDLP`/`PATH` sem checar dono/permissões (`ytdlp.rs:429-473`).
  - `P2-07` Saída truncada em 1 MiB é silenciosa (`success=true`, JSON parcial) (`ytdlp.rs:84-99`, `:124-129`).
  - `P2-08` No timeout o processo é morto, mas a árvore de netos não; leitores ficam destacados de propósito (`ytdlp.rs:109-118`).
  - O binário do `yt-dlp` é baixado de `releases/latest/download` sem checksum e depois executado e empacotado (`scripts/fetch-ytdlp.sh:9`, `scripts/fetch-ytdlp.ps1:8`, `.github/workflows/release-windows.yml:29`).

## 2.3 Rede

- InnerTube usa apenas HTTPS para hosts fixos; a URL de mídia devolvida é validada por host, mas **aceita `http`** (`innertube.rs:147-149`). No Android, cleartext é bloqueado por padrão em `targetSdk` moderno, então a política deveria rejeitar `http` de vez (o relatório R5-S-03 já recomendava isso). Ver `P2-11`.
- Cookies opcionais são passados ao `yt-dlp` por caminho de arquivo/browser, nunca logados (`ytdlp.rs:190-198`, `crates/rustsound-app/src/main.rs:88-97`).
- `ureq` tem gzip habilitado; o limite de 8 MiB é aplicado **após** a descompressão (verificado na fonte do `ureq 3.6.0` pela revisão da Rodada 2) (`innertube.rs:94-100`).
- Sem pinning de certificado, sem proxy explícito, sem telemetria. Coerente com [[ADR-0009 - Privacidade e rede]] na intenção, mas a rede já é necessária para tocar faixas não cacheadas (o próprio ADR-0011 reconhece a redefinição de "local-first").

## 2.4 Dependências e licenças

| Fato verificado | Evidência |
|---|---|
| `Cargo.lock` versionado, 555 pacotes, nenhuma fonte `git`/`path` externa | `Cargo.lock` |
| Nenhum `deny.toml`/`audit.toml`; CI só roda fmt/clippy/test | `.github/workflows/ci.yml:12-38` |
| `symphonia` (MPL-2.0) e `webpki-roots` no grafo; **não existe NOTICE/THIRD-PARTY** | `Cargo.lock`; `ls NOTICE* THIRD*` → nenhum |
| Ações do GitHub em tags móveis (`checkout@v4`, `rust-toolchain@stable`, `action-gh-release@v2`) | `.github/workflows/ci.yml:20-24`, `.github/workflows/release-windows.yml:15-19`, `:38` |
| Dependências Dart sem uso (`material_ui`, `cupertino_icons`) | `mobile/app/pubspec.yaml:33`, `:37`; nenhum import em `mobile/app/lib` |
| MCPs do ambiente executam pacotes não fixados (`@latest`, `npx -y`, `uvx`) | `opencode.json:7`, `:19`, `:23`, `:27` |

Não houve auditoria RUSTSEC real nem `cargo-deny`; a afirmação "sem licença incompatível" das revisões veio de inspeção do lock/registro local, não de ferramenta (`10 - Pesquisa/Revisões/Round 3/10-seguranca-perf.md:49-51`). Ver `P1-05` e `P2-13`.

## 2.5 Armazenamento e integridade de dados

- Banco em `ProjectDirs::data_local_dir()/library.db`, cache em `cache_dir()/audio` (`crates/rustsound-app/src/main.rs:29-45`). Sem ACL explícita, sem backup, sem `integrity_check` (`crates/rustsound-db/src/lib.rs:47-68`).
- Sessão não é lida atomicamente (duas consultas sem transação: `db/lib.rs:296-324`); o cursor é restaurado por `video_id` e volta à primeira ocorrência quando a mesma faixa se repete (`main.rs:330-334`).
- Histórico cresce sem poda (nenhum `DELETE FROM history` no código; tabela em `crates/rustsound-db/migrations/0001_init.sql:28-34`).
- Cache de áudio tem limite de 512 MiB, mas evicção por mtime (não LRU), segue symlinks e **roda antes do download sem excluir a faixa em reprodução** (`crates/rustsound-app/src/cache.rs:24-60`, `main.rs:193-199`).
- Falha ao abrir o banco degrada para `None` e a UI continua como se tudo tivesse sido salvo (`main.rs:101-107`, `:211-244`): `save_session` devolve sucesso e `SessionSaved` mesmo sem persistência.

## 2.6 Credenciais

Nenhuma credencial foi encontrada no repositório: sem keystore, cookie, `.env`, token ou senha versionados; `local.properties` e `bin/` são ignorados. Nada a expor. O `GITHUB_TOKEN` do `opencode.json` vem de variável de ambiente e não deve ser colado em notas nem em logs.

## 2.7 Android: permissões, assinatura, release

- Permissões no manifesto principal: `INTERNET`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `WAKE_LOCK` (`mobile/app/android/app/src/main/AndroidManifest.xml:2-5`). **Falta `POST_NOTIFICATIONS`** (Android 13+), exigido para a notificação do `audio_service` segundo a própria doc de pesquisa (`mobile/docs/02-youtube-audio.md`, §3.3/§3.4). Ver `P2-12`.
- `AudioService` e `MediaButtonReceiver` são `exported="true"` conforme template do plugin (revisão R5-S).
- **APK de release assinado com a chave de debug** (`mobile/app/android/app/build.gradle.kts:32-38`), confirmado por `apksigner` na revisão R4-S-03. Não é distribuível.
- Gradle 9.5.0 `-all.zip` sem `distributionSha256Sum`; heap de 8 GiB/4 GiB metaspace (`mobile/app/android/gradle/wrapper/gradle-wrapper.properties:5`, `mobile/app/android/gradle.properties:1`).
- Nenhum CI cobre `mobile/` (analyze/test/build); os `.so` (13,8 MB) não são mais rastreados e o `.gitignore` foi corrigido (`mobile/.gitignore:19`; `git ls-files mobile` não lista `.so`), mas não há checksum/proveniência ligando o `.so` ao fonte (`mobile/build-rust-android.sh`).
- Versão divergente: tags até `v1.0.5`, mas `Cargo.toml:14` e `mobile/app/pubspec.yaml:19` dizem `1.0.0`/`1.0.0+1`. Ver `P2-17`.

## 2.8 Tratamento de falhas

Pontos bons: cada comando responde com um evento; `Failed` não interrompe áudio em reprodução (`crates/rustsound-ui/src/lib.rs:234-239`); erros de linha corrompida no banco só pulam `FromSqlConversionFailure` e propagam o resto (`crates/rustsound-db/src/lib.rs:341-353`); volume restaurado é limitado a `0.0..=1.5` (mas `clamp` não filtra NaN, `db/lib.rs:333-335`).

Lacunas: `expect` no início do processo (`main.rs:29-31`, `:49`); contador `pending` da UI é decrementado por **qualquer** evento, não só pela resposta do comando (`ui/lib.rs:168-170`); `on_exit` espera no máximo 2 s e perde a sessão se o controlador estiver ocupado (`ui/lib.rs:647-692`); se a fila está vazia e nada toca, mudanças de volume não são salvas (`ui/lib.rs:648-651`).

---

# 3. PERFORMANCE

## 3.1 Nenhum número medido

[[Benchmarks]] registra: *"Nenhum benchmark foi executado. Qualquer número fora daqui é meta ou estimativa."* O perfil de release existe (`Cargo.toml:37-40`: `lto = "thin"`, `codegen-units = 1`, `strip = "debuginfo"`), mas não há baseline, medição de inicialização, RSS, CPU, frame time, underruns ou soak.

## 3.2 Metas planejadas (apenas metas - fonte: [[Metas e Métricas]])

| Métrica | Esperada (meta) | Mínima (meta) |
|---|---|---|
| Inicialização fria até interativa | ≤ 1,5 s | ≤ 3,0 s |
| Inicialização quente | ≤ 0,8 s | ≤ 1,5 s |
| CPU ociosa (60 s) | < 0,1% | < 0,5% |
| RAM ociosa (1000 faixas) | ≤ 80 MB | ≤ 150 MB |
| RAM em reprodução | ≤ 120 MB | ≤ 200 MB |
| CPU em reprodução | ≤ 2% de um núcleo | ≤ 5% |
| Latência entrada → frame (p95) | ≤ 50 ms | ≤ 100 ms |
| Frame p95 rolando 100k linhas | ≤ 16,7 ms | ≤ 33 ms |
| Busca em 100k faixas (p95) | ≤ 100 ms | ≤ 250 ms |
| Varredura 10k faixas (SSD) | ≤ 60 s | ≤ 5 min |
| Varredura incremental (100 novas) | ≤ 5 s | ≤ 15 s |
| Crescimento de RSS após soak 24 h | ≤ 5 MB | ≤ 20 MB |
| Underruns durante scan | 0 | 0 |

Máquinas de referência também são proposta (mínima: 4 núcleos/8 GB/SSD SATA/Win10; esperada: 6–8 núcleos/16 GB/NVMe/Win11) - não há medição em nenhuma delas. Cenários planejados de benchmark: 10 (inicialização, idle, reprodução por codec, underruns, 100k linhas, busca 1k/10k/100k, scan, incremental, soak 24 h, microbenchmarks) em [[Benchmarks]].

## 3.3 Modelo de threads atual

| Thread / contexto | Dono do quê | Evidência |
|---|---|---|
| Thread principal (UI egui/eframe) | frame loop, `AudioControl` (`RodioAudio`), drenagem de eventos | `crates/rustsound-ui/src/lib.rs:593-640`; `crates/rustsound-app/src/main.rs:67-71` |
| Thread `controller` | SQLite, `YtDlpGateway`, `InnertubeSearch`; processa **um comando por vez** | `main.rs:46-49`, `:117-121` |
| Canais `mpsc` sem limite | comandos UI→controlador e eventos controlador→UI | `main.rs:42-43` |
| Thread de áudio (rodio/cpal) | callback de saída; consome o `Decoder` | `crates/rustsound-audio/src/lib.rs:36`, `:45-58` |
| Subprocesso `yt-dlp` | 1 filho + 2 threads leitoras de pipe por execução; sem grupo de processos | `ytdlp.rs:84-99` |
| Mobile: UI Flutter | `main.dart`; `just_audio`/`audio_service` no Android | `mobile/app/lib/main.dart:67-78` |
| Mobile: pool do FRB | `search`/`resolve_stream` síncronos no Rust, expostos como `Future` | `mobile/rustsound-mobile/src/api.rs:44-73` |

O modelo é simples e previsível, mas concentra tudo no controlador: busca, download, banco e sessão competem pela mesma thread (ver `P1-01`).

## 3.4 Caches e buffers

| Cache | Política | Estado |
|---|---|---|
| Áudio em disco | 512 MiB, evicção por mtime, sem exclusão da faixa ativa | `crates/rustsound-app/src/cache.rs:12-60` |
| Conexões InnerTube | um `Agent`/`InnertubeSearch` por processo | desktop `main.rs:80`, `:110`; mobile `api.rs:13-16` (corrigido em `8b60472`, R5-S-02) |
| SQLite | WAL, page cache do SQLite/SO | `db/lib.rs:62-65` |
| Fila/resultados na UI | `Vec<Track>` clonado em `tracks` e `queue` | `ui/lib.rs:174-177`, `:205-207`, `:221` |
| Capas | não há cache de imagens no MVP | - |

[[Gerenciamento de Memória]] propõe caches com limite e filas *bounded*; hoje os canais não são bounded.

## 3.5 Gargalos identificados por análise (sem medição)

1. **Busca serial no controlador** - pior caso 20 s (InnerTube) + 60 s (yt-dlp) = 80 s, durante o qual preparo de reprodução, sessão e banco esperam na fila (R3-S-01, `P1-01`).
2. **Canais ilimitados** - cliques rápidos enfileiram buscas/downloads inteiros; memória cresce sem limite (S-06, `P1-02`).
3. **`Player::clear()` na thread da UI** - o próprio código documenta que `clear()` espera a thread de áudio (`audio/lib.rs:50-53`, `:69-72`; A-01).
4. **Decodificação/I-O no callback de áudio** - contraria o orçamento "callback sem alocação/lock" e a decisão da [[ADR-0002 - Motor de áudio]] de construir motor próprio sobre cpal+Symphonia+Rubato; o código ainda usa rodio (R2-S-02, `P1-04`).
5. **`symphonia-all`** habilita codecs que o app nem aceita (ADPCM, ALAC, CAF, MKV...), aumentando binário e superfície de decodificação (`Cargo.toml:30`; S-01).
6. **`eframe` com features padrão** arrasta `wgpu` **e** `glow` **e** `image` para o lock (`Cargo.lock`), embora o app use um renderer só (P-04).
7. **`upsert_track` por faixa, sem transação** - N commits/fsync por busca (P-01).
8. **`tracks.clone()`** duplica o vetor em `queue` e `tracks` (P-02).
9. **`on_exit` bloqueia até 2 s** esperando `SessionSaved` (P-03).
10. **Restauração N+1** - uma consulta `track(video_id)` por item da fila salva (R2-DB-06; `main.rs:322-329`).
11. **Repaint a 200 ms enquanto tocando/ocupado** - intencional, mas é um custo contínuo que as metas de CPU ociosa terão de medir (`ui/lib.rs:608-611`).
12. **Mobile re-resolve o stream a cada retomada** e refaz `setUrl` (R5-S-01; `main.dart:160-184`).

---

# 4. DÍVIDA TÉCNICA PRIORIZADA

> Critério: **P0** = perda/corrupção ou comprometimento no caminho padrão, ou release impossível; **P1** = Alta/Média com impacto real e mitigação ausente; **P2** = Média/Baixa com mitigação parcial ou impacto limitado; **P3** = qualidade, micro-performance e documentação.
> **Nenhum item foi classificado como P0 com evidência no HEAD.** Isso não é ausência de risco: é ausência de prova de perda de dados/exploração no caminho padrão. O APK debug-signed vira P0 se for publicado como atualização.

## P0
Nenhum verificado.

## P1

| ID | Prioridade | Item | Evidência | Origem |
|---|---|---|---|---|
| P1-01 | P1 | Busca serial no controlador (até 80 s) bloqueia reprodução/sessão/banco; resposta vazia do InnerTube ainda dispara o fallback de 60 s, apesar do comentário em sentido contrário | `crates/rustsound-app/src/main.rs:117-120`, `:143-176`; `innertube.rs:35`; `ytdlp.rs:51` | R3-S-01; R5-BE-01 (parcialmente tratado em `0aca0ee`) |
| P1-02 | P1 | Canais `mpsc` ilimitados para comandos e eventos | `crates/rustsound-app/src/main.rs:42-43` | S-06 |
| P1-03 | P1 | `Player::clear()` pode bloquear a thread da UI | `crates/rustsound-audio/src/lib.rs:50-53`, `:69-72`; `ui/lib.rs:179`, `:364-383` | A-01 (aberto nas Rodadas 1–5) |
| P1-04 | P1 | Decodificação + I/O de disco no callback de áudio via `rodio`; a ADR-0002 (proposta) decide motor próprio sobre cpal+Symphonia+Rubato. Sem `catch_unwind` na decodificação | `crates/rustsound-audio/src/lib.rs:45-58`; [[ADR-0002 - Motor de áudio]] | R2-S-02; regra 5 do AGENTS.md |
| P1-05 | P1 | Sem `cargo-audit`/`cargo-deny` no CI; nenhum `deny.toml`; 555 pacotes sem verificação RUSTSEC/licenças | `.github/workflows/ci.yml:12-38` | S-03 |
| P1-06 | P1 | `yt-dlp` baixado sem checksum/assinatura e executado; ações do GitHub em tags móveis | `scripts/fetch-ytdlp.sh:9`; `scripts/fetch-ytdlp.ps1:8`; `.github/workflows/release-windows.yml:29`, `:15-19`, `:38` | S-04 |
| P1-07 | P1 | APK de release assinado com chave de debug (universal e conhecida) | `mobile/app/android/app/build.gradle.kts:32-38` | R4-S-03 |
| P1-08 | P1 | Mobile sem validação em dispositivo real (emulador sem DNS); reprodução de áudio do YouTube não comprovada - o fallback do app toca um tom WAV local quando não há URL | [[Port Android - Estado 2026-12-16]]; `mobile/app/lib/main.dart:168-178`; [[Revisão Round 4 e 5]] (bloqueios externos) | R5 / Mobile |

## P2

| ID | Prioridade | Item | Evidência | Origem |
|---|---|---|---|---|
| P2-01 | P2 | Cursor de sessão por `video_id` volta à primeira ocorrência de faixa repetida | `crates/rustsound-app/src/main.rs:330-334`; `db/migrations/0002_session.sql:10-14` | R3-DB-01 |
| P2-02 | P2 | Leitura de sessão não atômica (duas queries sem transação) | `crates/rustsound-db/src/lib.rs:296-324` | R2-DB-01 |
| P2-03 | P2 | Sem `integrity_check`, sem modo defensivo, sem backup/restauração do banco | `db/lib.rs:47-68` | S-12; DB-03 |
| P2-04 | P2 | Histórico sem poda | `db/migrations/0001_init.sql:28-34`; nenhum DELETE no código | DB-05 |
| P2-05 | P2 | Caminho do áudio informado pelo `yt-dlp` não é canonicalizado/confinado ao cache | `ytdlp.rs:320-333` | S-07 |
| P2-06 | P2 | `locate_ytdlp` confia em `PATH`/`RUSTSOUND_YTDLP` sem checar dono/permissões | `ytdlp.rs:429-473` | S-08 |
| P2-07 | P2 | Truncamento silencioso da saída do `yt-dlp` em 1 MiB (sucesso com JSON parcial; erro mal classificado) | `ytdlp.rs:84-99`, `:124-129` | R5-YT-02 |
| P2-08 | P2 | Timeout mata só o filho, não a árvore; leitores ficam vivos até o pipe fechar | `ytdlp.rs:109-118` | R4-S-05 (residual) |
| P2-09 | P2 | Evicção do cache segue symlinks, pode apagar a faixa em reprodução e roda antes do download | `crates/rustsound-app/src/cache.rs:35-42`; `main.rs:193-199` | R2-S-08; S-11 |
| P2-10 | P2 | Sem CI mobile; Gradle sem SHA-256; heap de 8 GiB; `.so` sem checksum/proveniência | `.github/workflows/ci.yml`; `gradle-wrapper.properties:5`; `gradle.properties:1`; `mobile/build-rust-android.sh` | R4-S-04; R4-S-02 (rastreamento corrigido) |
| P2-11 | P2 | Validação de URL de mídia aceita `http` (Android bloqueia cleartext por padrão) | `innertube.rs:143-157` | R5-S-03 (parcial) |
| P2-12 | P2 | Manifesto Android sem `POST_NOTIFICATIONS` (Android 13+) | `mobile/app/android/app/src/main/AndroidManifest.xml:1-5`; `mobile/docs/02-youtube-audio.md` §3.3 | Análise do port |
| P2-13 | P2 | Sem NOTICE/avisos de licença de terceiros (há MPL-2.0 no grafo) | `Cargo.lock`; nenhum `NOTICE` | S-13 |
| P2-14 | P2 | `material_ui` e `cupertino_icons` sem uso | `mobile/app/pubspec.yaml:33`, `:37` | R4-S-06 |
| P2-15 | P2 | MCPs executam pacotes não fixados a cada sessão | `opencode.json:7`, `:19`, `:23`, `:27` | R2-S-07 |
| P2-16 | P2 | `ci.yml` sem `permissions`; no release, `contents: write` vale também para o job que baixa/executa `yt-dlp.exe` | `.github/workflows/ci.yml`; `release-windows.yml:8-9` | R2-S-06 |
| P2-17 | P2 | Sem `--locked`/job de MSRV; toolchain `stable` enquanto `rust-version = "1.89"`; versões 1.0.0 vs tags v1.0.5 | `rust-toolchain.toml:2`; `Cargo.toml:14-16`; `ci.yml:21`; `mobile/app/pubspec.yaml:19` | R2-S-05; verificação local |
| P2-18 | P2 | Mobile: retomada re-resolve o stream e reinicia a posição; `_playing` só é atualizado após `await player.play()` (que só completa quando a reprodução para); sem guarda de resolução em voo | `mobile/app/lib/main.dart:160-184` | R5-S-01 |
| P2-19 | P2 | `resolve_audio_stream` usa contexto de cliente ANDROID mas envia UA Chrome desktop, sem headers de cliente; pode falhar ao vivo mascarado como `Network`/`InvalidOutput` | `innertube.rs:109-136`, `:40-41` | R5-YT-04 |
| P2-20 | P2 | `cached_audio` aceita `.opus`/`.webm` e pode escolher um arquivo que `ensure_supported` rejeita logo depois, mesmo havendo formato válido | `ytdlp.rs:382-405`, `:340-353` | R2-S-04 |
| P2-21 | P2 | Volume restaurado do SQLite não rejeita `NaN`/infinito (clamp não filtra NaN) | `db/lib.rs:333-335`; `ui/lib.rs:219` | R2-S-03 |
| P2-22 | P2 | Acessibilidade: anúncios/live regions via AccessKit ausentes; Enter é engolido quando o foco está em widget sem `Sense::click`; setas da lista ainda reagem com foco alheio (slider/playlist) | `ui/lib.rs:424-428`, `:455-468` | A11Y-02; R5-FE-02; R4-A11Y-01 |
| P2-23 | P2 | Tokens visuais parcialmente aplicados | `ui/lib.rs:555-591` | V-01 |
| P2-24 | P2 | Busca substitui a fila e não existe visão dedicada de fila | `ui/lib.rs:172-178`, `:201-213` | UX-01..04 (Rodada 1) |
| P2-25 | P2 | Falha do banco vira sucesso aparente (sessão não salva, UI confirma) | `main.rs:211-244` | Rodada 5 (backend, item em aberto) |
| P2-26 | P2 | Release Windows não assinado (SmartScreen); sem instalador/updater | `.github/workflows/release-windows.yml:44-62` | R11 / Limitações |
| P2-27 | P2 | Lista de playlists sem `push_id` e offset de rolagem antigo após troca de lista | `ui/lib.rs:298-319`, `:471-481` | R3-FE-05; R4-FE-07 |

## P3

| ID | Prioridade | Item | Evidência | Origem |
|---|---|---|---|---|
| P3-01 | P3 | `expect` na inicialização (`ProjectDirs`, spawn do controlador) | `main.rs:29-31`, `:49` | S-10 |
| P3-02 | P3 | `upsert_track` por faixa, sem transação | `main.rs:179-185` | P-01 |
| P3-03 | P3 | `tracks.clone()` para a fila | `ui/lib.rs:174-177`, `:205-207` | P-02 |
| P3-04 | P3 | `on_exit` bloqueia até 2 s; volume sem reprodução não é salvo | `ui/lib.rs:647-692` | P-03 |
| P3-05 | P3 | `eframe` com features padrão (wgpu + glow + image no lock) | `Cargo.toml:31`; `Cargo.lock` | P-04 |
| P3-06 | P3 | `pending` decrementado por qualquer evento, não por correlação com o comando | `ui/lib.rs:168-170` | Rodada 5 (backend, correlação) |
| P3-07 | P3 | Histórico gravado antes de a reprodução efetivamente começar | `main.rs:201-205` | R2-FN-04 |
| P3-08 | P3 | `moved` verdadeiro no limite da lista rearma `scroll_target` sem mudança de índice | `ui/lib.rs:438-457` | R4-FE-05 |
| P3-09 | P3 | `audio_handler.dart` não cancela a assinatura de `playbackEventStream` no dispose | `mobile/app/lib/audio_handler.dart:7-11` | Análise local |
| P3-10 | P3 | Documentação desatualizada: README diz "UI nunca bloqueia" e que resolução/download são só via `yt-dlp`; `mobile/README.md` diz que nenhum APK foi gerado; [[Estado do Projeto]] diz que não há código | `README.md:46`, `:69`; `mobile/README.md:3`; `00 - Dashboard/Estado do Projeto.md:27-32` | Verificação local |

---

# 5. TESTES AUSENTES

| Lacuna | Por que importa | Evidência |
|---|---|---|
| Matriz de fallback de busca do controlador (InnerTube ok/vazio/erro × gateway ok/erro) | Mudanças recentes de comportamento sem teste; `Controller` vive só no binário | R5-BE-03; `crates/rustsound-app/src/main.rs:143-176` |
| Regressão de linha corrompida no banco | O fix R5-DB-01 não tem teste com `video_id` inválido inserido por SQL cru | R5-DB-02 |
| `ProcessRunner` real: deadlock de pipe, timeout, saída > 1 MiB | Todos os testes usam `FakeRunner`; os bugs R2-S-01/R5-YT-02 só aparecem no processo real | `ytdlp.rs:550-566`; R5-YT-02 |
| Navegação por teclado na UI (kittest) | Sem teste de teclado; permitiu a regressão do Enter (R5-UX-01) | R3-FE-08; `crates/rustsound-ui/tests/` |
| Concorrência do SQLite (duas instâncias/transações) | Migração IMMEDIATE foi corrigida, mas sem teste concorrente | R2-DB-03 |
| Ramo de erro de áudio e posição ao fim da faixa | `FakeAudio` só registra chamadas | R2-A-03/04 |
| Mobile: resolução de stream, retomada, background | Só 2 testes de widget Dart e 2 testes Rust | `mobile/app/test/widget_test.dart`; `mobile/rustsound-mobile/src/api.rs:86-108` |
| Licenças/RUSTSEC | Nenhum `cargo-deny`/`audit` | S-03 |
| Benchmarks | [[Benchmarks]] vazio | [[Metas e Métricas]] |

Contagem atual de testes Rust: **75** funções `#[test]` no workspace+mobile (inclui 1 teste ao vivo `#[ignore]` no crate YouTube). Flutter: **2** `testWidgets`.

---

# 6. RISCOS DE REGRESSÃO

1. **YouTube muda o esquema/cliente** - maior risco do produto (R6 do planejamento; R5-YT-04 mostra contexto de cliente inconsistente). Qualquer mudança em `innertube.rs` precisa de fixtures offline.
2. **Migração do motor de áudio** - trocar `rodio` pelo motor da ADR-0002 mexe em `AudioControl`, `Player::clear`, underruns e thread model; sem testes de áudio reais é fácil regredir reprodução.
3. **Migração de esquema para o cursor da sessão** (R3-DB-01) - exige migração e teste de faixas repetidas.
4. **Limites/truncamento do subprocesso** - mexer em `ProcessRunner` sem teste real pode reintroduzir deadlock de pipe (R2-S-01) ou perda silenciosa de saída (R5-YT-02).
5. **Fallback de busca** - a combinação InnerTube/yt-dlp já mudou várias vezes; sem teste da matriz, cada ajuste pode inverter o comportamento (erro mascarado como "0 resultados").
6. **Embalagem do `.so` Android** - sem checksum/proveniência, o APK pode empacotar binário antigo ou adulterado (R4-S-02).
7. **Deriva de versão** - `1.0.0` no Cargo/pubspec contra tags `v1.0.5` dificulta rastrear qual código gerou o release.
8. **Documentação como fonte de verdade** - README, `mobile/README.md` e [[Estado do Projeto]] afirmam estados diferentes do código; um agente novo pode partir de premissa errada.

---

# 7. Recomendações de curto prazo (ordem sugerida)

1. Adicionar `cargo-deny` + `cargo-audit` ao CI (e `--locked`/MSRV) e gerar `NOTICE`. *(P1-05, P2-13, P2-17)*
2. Fixar e verificar checksum do `yt-dlp` nos scripts e no release; fixar ações por SHA. *(P1-06)*
3. Trocar os canais por `sync_channel` limitado e orçar a busca total (ou mover a busca para thread própria). *(P1-01, P1-02)*
4. Corrigir assinatura do APK (keystore do usuário) e adicionar job mobile de analyze/test. *(P1-07, P2-10)*
5. Implementar o motor de áudio da ADR-0002 ou, no mínimo, mover a decodificação para thread produtora e eliminar `clear()` da thread da UI. *(P1-03, P1-04)*
6. Criar o primeiro registro em [[Benchmarks]] com commit, máquina e cenário antes de qualquer promessa de desempenho. *(Seção 3.1)*

---

# 8. Fontes consultadas

- Código e configuração no `HEAD c35410d`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `opencode.json`, `crates/**`, `mobile/**`, `.github/workflows/**`, `scripts/**`.
- Vault: [[Benchmarks]], [[Metas e Métricas]], [[Estratégia de Performance]], [[Profiling]], [[Gerenciamento de Memória]], [[Riscos Técnicos]], [[Limitações Conhecidas]], [[Segurança]], [[Agente 10 - Segurança e Privacidade]], [[Agente 03 - Performance Engineer]], [[Revisão Round 1]], [[Revisão Round 2]], [[Revisão Round 3]], [[Revisão Round 4 e 5]], notas `Round 1`–`Round 5` (especialmente `10-seguranca-perf.md`, `02-backend.md`, `07-audio.md`, `08-youtube.md`, `09-banco.md`, `01-frontend.md`), [[Port Android - Estado 2026-12-16]], [[ADR-0002 - Motor de áudio]], [[ADR-0004 - Concorrência]], [[ADR-0009 - Privacidade e rede]], [[ADR-0011 - Fonte de música YouTube]].
