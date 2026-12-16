# MOBILE 02 — YouTube e áudio no Android

- **Data**: 2026-12-16
- **Papel**: subagente de pesquisa do RustSound (MOBILE 02)
- **Escopo**: extração de áudio do YouTube e reprodução no Android para o MVP mobile
- **Regra seguida**: o repositório foi apenas lido; nenhum arquivo do RustSound foi alterado. Este é o único arquivo produzido.
- **Sem código de produto**: este documento compara caminhos e recomenda; não implementa nada.

---

## Resumo executivo

1. **O problema não é "tocar um MP3"; é sobreviver a três barreiras do YouTube**: decifrar `n`/assinatura (JavaScript do player), obter PO Token quando o cliente exige, e não parecer tráfego automatizado para o IP. Em 2026 as três mudam juntas e quebram bibliotecas de extração com frequência [2][3][7][24].
2. **O Musify (referência do ADR-0011) não usa uma crate mágica**: ele mantém um *fork* local de `youtube_explode_dart` + um pacote local `youtube_music_explode_dart`, usa cliente `visionOS` por padrão (desde 2026-08-18), cai para `tv`, e toca com `just_audio` + `audio_service` sobre ExoPlayer/Media3 [6][7][11][12]. Isso é o caminho Dart mais maduro, mas exige manutenção contínua.
3. **Em Rust puro, a crate mais promissora é `innertube-rs`** (0.14.1, 2026-12-08, MIT), que embute QuickJS para `sig`/`n-token` e resolve URL de stream. Ela é **jovem** (criada em 2026-08-24), de um mantenedor, assíncrona (tokio/reqwest) e não documenta tratamento de PO Token/BotGuard [20].
4. **`rusty_ytdl` não serve para 2026**: última release 0.7.4 em 2024-08-10, e issues abertas de 403 após mudanças do YouTube [18][19]. **`youtubei`** existe no GitHub, mas não está publicado no crates.io (a API responde 404), então não é `cargo add` [21].
5. **PO Token não conserta IP de datacenter**: tokens são vinculados ao vídeo e/ou à sessão/visitante (na prática, à identidade e ao IP que os gerou), têm vida curta e não podem ser gerados num IP e usados em outro. YouTube bloqueia faixas de datacenter de forma ampla; "Sign in to confirm you're not a bot" é reputação de IP, não falta de token [2][3][5][30]. Isso invalida proxy/servidor próprio e testes "live" em CI.
6. **No Android, o dono da reprodução deve ser o Media3/ExoPlayer, não o `rodio`**. O `cpal` tem backend Android via AAudio (API 26+), mas MediaSession, notificação, foco de áudio, Bluetooth e o *foreground service* exigidos pelo Android 17 são entregues prontos pelo `MediaSessionService` [13][14][15]. `rodio`/`cpal` continuam bons no Windows.
7. **Recomendação para o MVP**: manter extração em Rust (porta `YouTubeGateway` atual), tocar com um serviço Kotlin fino de Media3/ExoPlayer + MediaSessionService, e usar egui/eframe no Android se a prioridade for uma única stack de UI. Se a prioridade for velocidade de UI mobile, a alternativa de menor risco é Flutter + `flutter_rust_bridge` para o core Rust + `just_audio`/`audio_service`.
8. **Termos do YouTube**: baixar/transmitir fora das funções oficiais é proibido pelo contrato, além de a cláusula de não contornar mecanismos de proteção ser diretamente relevante. Isso é risco de contrato e de distribuição (removção, bloqueio, lojas), separado de copyright. Revisão jurídica antes de release público continua necessária, como o ADR-0011 já registra [1].

---

## 1. O que o repositório já resolve

### 1.1 `crates/rustsound-youtube`

O crate já separa bem as responsabilidades:

- **Porta `YouTubeGateway`** com três operações: `search`, `resolve_stream` e `download_audio`. É a fronteira certa para adaptar por plataforma.
- **Taxonomia de erro** (`YouTubeError`): ferramenta ausente, sem resultados, indisponível, rede, saída inválida, processo, formato não suportado. Reutilizável quase intacta no Android.
- **Tipos de domínio** (`Track`, `VideoId`) vêm de `rustsound-core`, então não carregam dependência de plataforma.
- **`InnertubeSearch`**: pesquisa pura em Rust via `POST /youtubei/v1/search`, com contexto `WEB`, `clientVersion = 2.20250101.00.00`, `hl=pt`, `gl=BR`, e parser tolerante para `videoRenderer` e `musicResponsiveListItemRenderer`.
  - Ponto de atenção: a versão de cliente é de janeiro de 2025; em dezembro de 2026 ela está velha, e o cliente `WEB` não resolve stream sem PO Token.
- **`YtDlpGateway`**: processo externo com argumentos em vetor, cookies opcionais, cache por `video_id`, e `ensure_supported` que rejeita `webm`/`opus`.
  - É a peça mais reutilizável no **desktop** e a menos reutilizável no **Android**, porque no Android o yt-dlp só roda embutido em Python (ver §2.6).
- **Testes de contrato com fixtures** já existem (`tests/fixtures/innertube_search.json`), o que é exatamente o que o ADR-0011 pede.

### 1.2 `crates/rustsound-audio`

- `RodioAudio` implementa `AudioControl` usando `rodio` sobre `cpal` (WASAPI no Windows), com decodificação Symphonia.
- A abstração está correta: trocar o motor não toca a UI.
- Limitações para mobile:
  - `play_file` recebe **caminho de arquivo**, não URL/stream. Não há fila, buffer de rede nem "próxima faixa".
  - Não há MediaSession, foco de áudio, notificação, *foreground service* nem integração Bluetooth.
  - `is_finished`/`position` existem, mas o ciclo de vida Android (pausar ao ir para background, retomar, interrupções) não está modelado.
  - `ensure_supported` no crate do YouTube rejeita Opus/WebM; no Android isso é uma limitação artificial (ver §3.5).

### 1.3 ADR-0011

Há **dois arquivos** com `id: ADR-0011` no vault: "Organização do workspace" e "Fonte de música YouTube". É uma colisão de numeração a resolver na documentação; neste relatório interessa o de fonte de música.

O ADR de fonte de música já decide: porta `YouTubeGateway`, adaptador `yt-dlp` no MVP desktop, InnerTube puro só se houver crate mantido e teste offline, cache de áudio, sem conta Google, sem WebView, e revisão jurídica antes de release público. Este relatório reavalia essas escolhas **para o Android**, onde duas premissas mudam: yt-dlp não é barato de embutir, e background audio exige MediaSession.

---

## 2. Extração do YouTube no Android em 2026

### 2.1 As três barreiras

| Barreira | O que é | Quem quebra |
|---|---|---|
| **Assinatura / `n-token`** | O player JS do YouTube transforma parâmetros da URL do stream. Sem isso, a URL vem limitada ou dá 403. | Reimplementações que não executam o JS atualizado. yt-dlp usa `yt-dlp-ejs` + runtime JS; `innertube-rs` embute QuickJS; o fork do Musify usa solver Deno quando disponível [7][20][24]. |
| **PO Token (Proof of Origin)** | Atestação gerada por BotGuard (web), DroidGuard (Android) ou iOSGuard (iOS). Pode ser vinculada ao vídeo e/ou à sessão/visitante, expira e é específica de plataforma. | Bibliotecas que não geram token quando o cliente escolhido exige. Tokens de uma plataforma não valem em outra [2]. |
| **Reputação de IP** | O YouTube decide se o IP parece automação. Datacenter é tratado como suspeito; IP residencial/móvel é muito menos. | Servidores, VPS, CI, proxies próprios. PO Token **não** resolve isso [3][5][30]. |

### 2.2 Caminhos possíveis para obter áudio

| Caminho | Como funciona | Prós | Contras |
|---|---|---|---|
| **InnerTube puro em Rust** (`innertube-rs`) | Requisições à API interna + QuickJS para decifrar; recebe URL de áudio | Uma linguagem; sem subprocesso; sem Python; cabe num APK Rust | Crate jovem, mantenedor único, async; sem PO Token/BotGuard documentado; quebra quando o YouTube muda [20] |
| **InnerTube puro em Dart** (`youtube_explode_dart` + `youtube_music_explode_dart`, como Musify) | Fork local com seleção de clientes, UA correto, solver JS opcional | Modelo comprovado em produção no Musify; cobre YouTube e YouTube Music | Só faz sentido num app Flutter/Dart; fork precisa ser mantido; mesma fragilidade de cliente [6][7][9] |
| **yt-dlp embutido** (`youtubedl-android`, Seal, `ytdlp_flutter`) | Python + yt-dlp + ffmpeg empacotados; atualização do yt-dlp no dispositivo | Extrator mais maduro e atualizado; lida com n-sig e mudanças | ~30 MB por ABI; Python embutido; runtime JS/PO provider extra; GPL-3.0 do wrapper; lentidão e complexidade [23][24] |
| **NewPipeExtractor** (Kotlin/Java, GPL-3.0) | Biblioteca de extração usada pelo NewPipe | Muito madura, Android-native, ativa (0.27.1 em 2026-11-10) | GPL-3.0 contamina o app inteiro; integração via JVM/JNI; também sofre com mudanças do YouTube [22] |
| **YouTube Data API oficial** | API documentada do Google | Estável para metadados/busca | Não entrega stream de áudio; quota e chave; não resolve reprodução |
| **WebView / player embutido** | Rodar o player web | "Funciona" | Proibido no briefing do RustSound; peso; não é nativo; não resolve background |

Observação: `librespot` não entra nesta comparação. É implementação de Spotify Connect, não de YouTube.

### 2.3 Estado das crates Rust (dezembro/2026)

| Crate | Versão / data | Licença | Situação | Veredito para o MVP |
|---|---|---|---|---|
| `innertube-rs` | 0.14.1, 2026-12-08 | MIT | 13 versões desde 2026-08-24; tokio/reqwest; QuickJS embutido para `sig`/`n-token`; busca, player, YouTube Music; ~45 mil linhas; um mantenedor | **Melhor aposta Rust**, usar atrás da porta e com testes de contrato; não tratar como estável |
| `rusty_ytdl` | 0.7.4, 2024-08-10 | MIT/Apache-2.0 | Sem release há >2 anos; 27 deps diretas; issues de 403 (#53, #57) após mudanças do YouTube | **Não usar** para reprodução em 2026 |
| `youtubei` (ddd/youtubei) | Sem versão no crates.io (404 em 2026-12-16) | Ver repositório | Foco em browse/metadados/canais via protobuf; rotação IPv6; não é player | **Não é dependência publicada**; no máximo referência de design |
| `youtube_explode_dart` (Dart) | 3.1.0, 2026-05-09 | BSD-3-Clause | Ativo; suporta escolha de cliente, solver Deno/JEJS; Musify usa fork local | Relevante só no caminho Flutter |
| `librespot` | — | — | Spotify Connect | Fora de escopo |

### 2.4 PO Token: o que muda no celular e no datacenter

Pontos confirmados pelas fontes:

- O yt-dlp documenta que o PO Token é exigido para **GVS** (requisições ao servidor de vídeo) em vários clientes, e às vezes para o **Player** e **Subs**. A tabela de 2026-07-12 indica exigência para `web`, `mweb`, `web_music`, `android`, `ios`; `tv`, `web_embedded` e `android_vr` aparecem como não exigidos (com ressalvas: `tv` pode vir com DRM se cookies não forem passados; `android_vr` não tem vídeos "made for kids") [2].
- Tokens são **específicos de plataforma** (token web não vale no Android), têm *content binding* ao vídeo ou à sessão/visitante, e vida curta (possivelmente 12 h, com relatos de meses) [2].
- O próprio yt-dlp avisa: PO Token **não** contorna restrição de login por IP. Em IP de datacenter, mesmo com token gerado, o "Sign in to confirm you're not a bot" continua comum [3][5][30].
- Um token gerado em outro IP não pode ser reutilizado: ele está amarrado à identidade que o gerou [3].
- O YouTube passou a vincular GVS PO Token ao vídeo em experimento; VPS/datacenter falham mesmo quando o mesmo vídeo toca no Firefox local [4].
- No Android real, é possível gerar token no aparelho. O Metrolist faz isso com uma WebView oculta + BotGuard, cache de ~10 min, token de player e token de streaming por vídeo, e fallback para cliente "VISIONOS" sem token quando o token é rejeitado [26]. Isso mostra o custo real: WebView escondida, IPC, cache e fallback.

**Consequência para o RustSound**: o princípio "sem WebView" do ADR-0011 entra em conflito direto com a forma mais robusta de gerar PO Token no Android. No MVP sem WebView, a estratégia realista é multi-cliente *tokenless* (`visionOS` → `tv` → `web_embedded`), aceitando quebras periódicas.

### 2.5 O caso Musify (modelo mais próximo do ADR)

Fatos lidos do código e do `pubspec` em 2026-12-16:

- `pubspec.yaml` (10.8.1+191): `just_audio 0.10.6`, `audio_service 0.18.19`, `audio_session 0.2.4`, `youtube_explode_dart` e `youtube_music_explode_dart` como **path dependencies** locais [6].
- `youtube_music_explode_dart` **não existe no pub.dev** (API 404); é código vendorizado no repositório [6].
- O `stream_client.dart` do fork diz que, por padrão, usa **apenas `visionOs`** (espelhando os clientes "jsl-less" do yt-dlp em 2026-08-18), que `androidVr` foi **bloqueado em 2026-08-17**, e que `safari` só entra se houver solver JS. Se falhar, tenta `tv` [7].
- O mesmo arquivo documenta que a URL de `googlevideo` é amarrada ao cliente que a pediu, sobretudo ao **User-Agent**; usar UA diferente dá **403 mesmo com URL válida**. É a causa mais comum de erro de stream.
- O FAQ do projeto afirma que o app não hospeda mídia e que o uso é pessoal; é a posição do desenvolvedor, não uma decisão judicial [8].

Lição: mesmo o caminho "comprovado" é um fork mantido, com clientes que mudam de mês em mês. Não existe integração estável e oficial para tocar YouTube num app de terceiros.

### 2.6 yt-dlp no Android

- O yt-dlp não roda nativamente no Android como binário simples: é Python. A solução usada por Seal/YTDLnis/`ytdlp_flutter` é `youtubedl-android`, que embute Python + yt-dlp + ffmpeg (GPL-3.0) [23][24].
- Custo típico: **~30 MB por ABI** só de Python/ffmpeg, sem contar yt-dlp e runtime JS [24].
- O yt-dlp 2026 precisa de runtime JavaScript (Deno/Node/Bun/QuickJS) para suporte completo; Seal tem issues abertas de "No supported JavaScript runtime" e 403 em vídeos restritos [24].
- Vantagem: é o extrator que mais rápido acompanha o YouTube, e pode se atualizar no aparelho.
- Para o MVP RustSound, isso é peso e licença (GPL-3.0 no wrapper Android) demais para o ganho, a menos que o produto aceite ser GPL-3.0 e um APK grande.

### 2.7 NewPipeExtractor

- v0.27.1 em 2026-11-10; GPL-3.0; Java 17 desde 0.27.0 [22].
- A release 0.27.0 removeu métodos de PO Token para clientes **ANDROID e IOS** porque "poToken cannot be generated anymore" [22].
- A 0.26.3 já tinha "workaround SABR enforcement by using another player client" [22].
- É a prova de que até o extrator Android mais maduro vive de trocar cliente e de gerar token. A licença GPL-3.0 é incompatível com um app Apache-2.0 fechado; só faz sentido se o RustSound inteiro adotar GPL-3.0.

---

## 3. Reprodução de áudio no Android

### 3.1 Opções

| Caminho | Decodificação / saída | MediaSession / background | Esforço | Veredito |
|---|---|---|---|---|
| **rodio/cpal em Rust** | Symphonia + AAudio (API 26+) | Nada pronto: precisa de Kotlin para FGS, MediaSession, foco, notificação, Bluetooth | Médio para tocar; alto para background | Bom no desktop; **não é o dono do playback no Android** |
| **Media3/ExoPlayer em Kotlin** | MediaCodec/decoders do Android (AAC, Opus, FLAC, MP3) | `MediaSessionService` entrega notificação, foco, media buttons, Bluetooth, Android Auto, retomada | Baixo no playback; precisa de JNI com o Rust | **Recomendado para o MVP** |
| **just_audio + audio_service (Flutter)** | ExoPlayer no Android | `audio_service` implementa o serviço/MediaSession; `audio_session` cuida de interrupções | Baixo | **Melhor se a UI mobile for Flutter** |

### 3.2 cpal/rodio no Android

- O README atual do `cpal` lista **AAudio** como backend Android, mínimo Android 8.0 (API 26) e MSRV 1.85 [15].
- Fora do `cargo-apk`, é preciso inicializar o contexto NDK (`ndk_context::initialize_android_context`) antes de qualquer chamada do cpal; senão ele entra em pânico. Isso vale para eframe, Flutter+Rust, Tauri etc. [15].
- Oboe é o wrapper C++ recomendado pelo Google para baixa latência (AAudio no Android 8.1+, OpenSL ES antes) [29]. O README atual do cpal lista **AAudio** como backend Android e não menciona Oboe [15]. Para música, latência não é o gargalo; ciclo de vida é.
- `rodio` tem suporte Android desde a 0.13, e a 0.22.2 (2026-03-05) adicionou Opus via `symphonia-adapter-libopus` [16].
- O que falta no `RodioAudio` para mobile: tocar URL/stream, fila, buffering, pausa por perda de foco, notificação, MediaSession e sobreviver ao app em background.

### 3.3 Media3/ExoPlayer

- O `MediaSessionService` mantém `Player` + `MediaSession` num `Service`, permitindo reprodução com a tela apagada e o app fora da tela. Ele cria a notificação MediaStyle e expõe o controle para Assistant, Wear OS, Android Auto, Bluetooth e botões de mídia [13].
- Permissões exigidas: `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, serviço declarado com `foregroundServiceType="mediaPlayback"`, além de `WAKE_LOCK` e, no Android 13+, `POST_NOTIFICATIONS` [13][12].
- O ExoPlayer já decodifica AAC, Opus, FLAC, MP3 e WebM via plataforma, suporta HLS/DASH, gapeless e range requests. Isso elimina a limitação de Opus do stack rodio/Symphonia.
- A desvantagem é ter uma camada Kotlin: o Rust deixa de ser dono do áudio. Mas o Rust continua dono da **resolução** e dos metadados, que é onde está o valor do `rustsound-youtube`.

### 3.4 Background, MediaSession e Android 17

- Android 17 endurece áudio em background: sem atividade visível ou *foreground service* (que não seja `SHORT_SERVICE`), chamadas de reprodução, foco e volume **falham silenciosamente**. Para apps que miram API 37, o FGS precisa ter capacidade "while-in-use" (iniciado enquanto o app está visível ou por ação do usuário) [14].
- A documentação do Android recomenda explicitamente o `MediaSessionService` do Media3 para apps de música; quem não usa a biblioteca precisa iniciar manualmente um FGS `mediaPlayback` enquanto o app está visível [14].
- Consequência prática: se o Rust (AAudio) for dono do áudio, o app terá que implementar à mão FGS + MediaSession (ou MediaSessionCompat) + foco + "becoming noisy" + botões + metadados AVRCP. É muito mais trabalho e mais frágil do que deixar o ExoPlayer dentro do `MediaSessionService`.
- Se o app ficar em foreground (tela ligada), `rodio` funciona. Para um player de música, isso não é MVP suficiente.

### 3.5 Codecs e formatos

- O YouTube costuma oferecer áudio em **AAC/M4A** (itag 140) e **Opus/WebM** (itag 251). Nem todo cliente retorna ambos.
- `symphonia` **não tem decoder Opus nativo**; o crate `symphonia-codec-opus` é placeholder. Opus no rodio depende de adapter externo (`libopus`) [16][17].
- O Android decodifica Opus nativamente (MediaCodec/ExoPlayer). No Android 17 há decoders in-process para AAC e Opus, e FLAC/MP3 chegam no Android 17 QPR2, reduzindo latência e gasto [14].
- Portanto, a política atual do `rustsound-youtube` de **rejeitar WebM/Opus** faz sentido no desktop, mas deve ser **específica de plataforma**: no Android, rejeitar Opus é desperdiçar o formato mais comum e mais eficiente.

---

## 4. Comparação de arquiteturas

| # | UI | Extração | Playback | Reuso Rust | Risco | Esforço inicial |
|---|---|---|---|---|---|---|
| **A** | egui/eframe Android | Rust (`innertube-rs` atrás da porta) | rodio/cpal (AAudio) | Alto | Alto: sem background/MediaSession; Android 17 silencia áudio; codecs | Baixo para tocar, alto para virar player |
| **B** | egui/eframe Android | Rust (`innertube-rs` atrás da porta) | Kotlin Media3 `MediaSessionService` via JNI | Alto no core; zero no áudio | Médio: ponte JNI e ciclo de vida; extração ainda frágil | Médio |
| **C** | Flutter | Rust via `flutter_rust_bridge` (ou Dart) | `just_audio` + `audio_service` (ExoPlayer) | Alto no core; UI reescrita | Baixo-médio: duas stacks de UI | Médio |
| **D** | Flutter | Dart (`youtube_explode_dart` fork + `youtube_music_explode_dart`) | `just_audio` + `audio_service` | Baixo (quase nada do core) | Baixo-médio: é o modelo Musify, mas sem reuso Rust | Médio |
| **E** | egui/eframe Android | Rust | Rust (rodio) + Kotlin MediaSessionCompat/FGS manual | Alto | Muito alto: reimplementar o que o Media3 já faz | Alto |

Notas:

- **A** é aceitável só para um protótipo de tela ligada.
- **B** mantém o Rust como núcleo e delega a parte que o Android exige. É a melhor relação entre identidade Rust-first e viabilidade de player.
- **C** preserva o core Rust, mas troca a UI no mobile; é o caminho mais rápido se a equipe aceitar Flutter.
- **D** é o caminho comprovado pelo Musify, mas abandona o valor do core Rust.
- **E** demonstra que "fazer tudo em Rust" no Android custa reimplementar MediaSession, notificação, foco e serviço.

---

## 5. Recomendação para o MVP Android

### Decisão principal (Rust-first): caminho **B**

1. **UI**: egui/eframe Android com `android-native-activity` (ou `game-activity`). É suportado desde o eframe 0.30 e tem exemplo oficial `hello_android`, mas ainda tem bugs de inicialização no Android (PR #8850 aberto em 2026-11-08) [27]. Tratar como "funciona, mas exige QA em aparelho real".
2. **Extração**: manter a porta `YouTubeGateway` e implementar um adaptador Rust de InnerTube:
   - `search`: pode começar reaproveitando o parser do `InnertubeSearch` atual; atualizar `clientVersion` e validar com fixtures.
   - `resolve_stream`: criar um adaptador multi-cliente inspirado no `stream_client.dart` do Musify (`visionOS` → `tv` → `web_embedded`), mantendo o **User-Agent do cliente que gerou a URL** junto com a URL (sem isso, 403).
   - `download_audio`: opcional no MVP; se existir, é cache curto, não biblioteca offline.
   - Usar `innertube-rs` como implementação experimental atrás da porta (não como dependência irreversível). Ele é async; rodar num runtime tokio em thread de trabalho e manter a porta síncrona.
3. **Playback**: serviço Kotlin fino com **Media3 ExoPlayer + `MediaSessionService`**. O Rust resolve metadados/URL e envia ao serviço; o ExoPlayer é o dono do áudio, do foco, da notificação e do ciclo de vida. Não portar `RodioAudio` como dono do playback no Android.
4. **Cache**: metadados e playlists no SQLite; áudio só em cache curto e descartável. Resolver a URL **imediatamente antes de tocar**, porque ela expira e é amarrada ao IP/UA.
5. **Sem yt-dlp no Android** no MVP. Manter `YtDlpGateway` para Windows.
6. **Sem WebView** no MVP. Aceitar a estratégia tokenless e documentar a degradação esperada. Se o produto exigir estabilidade de reprodução, reabrir a discussão com dados (ver §9).

### Alternativa se a prioridade for velocidade de UI: caminho **C**

Flutter na UI + `flutter_rust_bridge` (2.13.0) para o core Rust + `just_audio`/`audio_service`/`audio_session` para playback. É o mais próximo do Musify mantendo o core Rust. Escolher esta rota se:
- a equipe aceitar duas stacks de UI (egui no desktop, Flutter no mobile); e
- o cronograma do MVP mobile for mais importante que a paridade visual com o desktop.

### O que fica explicitamente fora do MVP

- Download/offline permanente de músicas.
- Conta Google, login ou cookies.
- PO Token via WebView/BotGuard.
- yt-dlp embutido no Android.
- Android Auto, Wear OS, widgets.
- Equalizador, letras, rádio.

### Fases sugeridas

1. **Prova técnica (1-2 semanas)**: egui no Android + resolver URL com `innertube-rs` + tocar uma faixa no ExoPlayer via JNI. Medir taxa de sucesso em 20 vídeos, aparelho real, IP móvel.
2. **MVP**: busca + fila + play/pause/skip + notificação + background + cache de metadados.
3. **Endurecimento**: clientes de fallback, classificação de erro por cliente, telemetria local (sem vídeo ID), testes de contrato offline.
4. **Decisão de produto**: se a taxa de sucesso cair abaixo do aceitável, avaliar C (Flutter) ou reabrir PO Token/WebView.

### Critérios para matar o caminho

- Se a reprodução ficar abaixo de ~80% em aparelho real com IP móvel por duas semanas, o custo de manutenção do caminho B (egui + JNI + InnerTube Rust) pode não se pagar.
- Se o background exigir mais de ~2 semanas de Kotlin, a vantagem sobre C/D desaparece.

---

## 6. O que é reutilizável do backend Rust atual

| Item atual | Reuso no Android | Como adaptar |
|---|---|---|
| Porta `YouTubeGateway` (`search`, `resolve_stream`, `download_audio`) | **Alto** | Manter a fronteira; implementações diferem por plataforma (`YtDlpGateway`, `InnertubeGateway`) |
| `YouTubeError` | **Alto** | Acrescentar variantes de PO Token/403/cliente esgotado; mapear para mensagens acionáveis |
| `Track`, `VideoId` (`rustsound-core`) | **Alto** | Nenhum ajuste |
| Parser de busca InnerTube (`parse_search_response`, `parse_duration`, thumbnails) | **Médio-alto** | Funciona offline; atualizar contexto de cliente e validar com fixtures; não resolve stream |
| `InnertubeSearch` (POST direto) | **Médio** | A lógica HTTP é simples, mas o `clientVersion` de 2025 está velho e não há PO Token; considerar migrar para `innertube-rs` |
| `YtDlpGateway` / `ProcessRunner` | **Baixo no Android, alto no desktop** | No Android só faria sentido via `youtubedl-android` chamado do Kotlin, não como processo Rust; não transportar o modelo de processo |
| `parse_search_json` (saída do yt-dlp) | **Baixo no Android** | Só útil se yt-dlp for embutido |
| `ensure_supported` (rejeita Opus/WebM) | **Não reutilizar no Android** | Tornar política por plataforma: no Android aceitar Opus/WebM porque o ExoPlayer decodifica |
| `cached_audio` (cache por `video_id`) | **Médio** | Útil para cache curto; revisar legalidade e expiração; não virar biblioteca |
| `RodioAudio` / `AudioControl` | **Baixo no Android** | Manter para Windows; no Android o `AudioControl` deveria ser implementado sobre o MediaController/ExoPlayer (API diferente: fila, URL, estado) |
| Abstração do motor de áudio (ADR-0002) | **Alto como princípio** | A interface precisa ganhar "tocar URI/fila", não só "tocar arquivo" |
| Política "sem WebView" | **Reavaliar** | É uma decisão de produto, não técnica; ver §9 |

---

## 7. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|---|---|---|---|
| YouTube muda cliente/API e a extração quebra | **Alta** (histórico de 2025-2026) | Alto | Porta com múltiplos adaptadores; clientes de fallback; testes offline; atualização frequente; nunca acoplar UI ao extrator |
| PO Token exigido para o cliente que funciona hoje | **Alta** | Alto | Multi-cliente; monitorar yt-dlp/NewPipe/Musify; fallback; decisão futura sobre BotGuard |
| IP de datacenter bloqueado | **Alta** em CI/servidor | Alto para testes e para qualquer proxy | Testar em aparelho real/IP móvel; fixtures no CI; não prometer reprodução em VPS |
| 403 por User-Agent diferente do cliente | Alta se não tratado | Médio | Guardar `(url, headers, client)` juntos; nunca trocar UA entre resolução e download |
| URL expira / muda de IP | Alta | Médio | Resolver just-in-time; cache curto; baixar se precisar de estabilidade |
| Opus/WebM não tocar no stack Rust atual | Média | Médio | No Android usar ExoPlayer; no desktop usar adapter `libopus` ou preferir M4A |
| Android 17 silencia áudio sem FGS adequado | Média-alta | Alto | Usar `MediaSessionService` do Media3; permissões e ciclo de vida corretos [14] |
| Licença GPL-3.0 de NewPipe/`youtubedl-android` | Certa se usados | Alto | Não usar, ou relicenciar o app inteiro como GPL-3.0 conscientemente |
| Tamanho do APK com yt-dlp | Certo (~30 MB/ABI) | Médio | Não embutir no MVP |
| Crate de extração jovem/um mantenedor (`innertube-rs`) | Alta | Médio | Isolar atrás da porta; aceitar trocar de implementação; testes de contrato |
| Termos do YouTube e distribuição | Certa (contrato) | Alto | Revisão jurídica; não vender conteúdo; não contornar DRM; disclaimers não são defesa jurídica |
| Conta Google marcada/banida ao usar cookies | Média | Alto | Não usar conta no MVP; se usar, deixar claro o risco |
| Duplicação de UI (egui desktop + Flutter mobile) | Certa no caminho C | Médio | Decidir conscientemente; ou egui único (B) |

---

## 8. Termos do YouTube e limites legais

Os Termos de Serviço do YouTube (efetivos desde 2023-12-15, acessados em 2026-12-16) dizem, na seção "Your Use of the Service" [1]:

- É permitido **ver ou ouvir** conteúdo para uso pessoal e não comercial, e exibir vídeos pelo player embeddable.
- É proibido **acessar, reproduzir, baixar, distribuir, transmitir**, etc. qualquer parte do Serviço ou do Conteúdo, exceto (a) como expressamente autorizado pelo Serviço ou (b) com permissão escrita prévia do YouTube e dos detentores de direitos.
- É proibido **contornar, desativar ou interferir** com o Serviço, incluindo "security-related features" e features que "prevent or restrict the copying or other use of Content".
- É proibido acessar por meios automatizados (robôs, scrapers) sem permissão.
- O uso de conteúdo é limitado a pessoal e não comercial.

Implicações práticas:

- Um app que resolve e reproduz streams fora do player oficial conflita com a cláusula de download/acesso e com a de circumvenção, independentemente de o usuário ser pessoa física. Os Termos são um contrato, não lei, mas o YouTube pode bloquear, remover ou perseguir o projeto.
- **Copyright é uma camada separada**: os fonogramas e obras continuam dos artistas, gravadoras e editores. "Uso pessoal" não cria licença. Na legislação brasileira (Lei 9.610/98), a exceção de cópia privada é estreita e não deve ser tratada como salvo-conduto para streaming/baixar.
- **Não implementar contorno de DRM** em nenhuma hipótese. O ADR-0011 já registra isso.
- Lojas: o modelo de baixar/streamar YouTube fora do player oficial tende a ser rejeitado pela Play Store; o Musify, por exemplo, evita a Play Store [8]. F-Droid pode marcar "Non-Free Network Services".
- O app não deve vender, hospedar ou distribuir conteúdo. Cache local, se existir, deve ser curto e descartável.
- Isso **não é parecer jurídico**. O ADR-0011 recomenda revisão jurídica antes de release público; este relatório reforça a recomendação com a redação atual dos Termos.

---

## 9. Questões em aberto (decisões de produto)

1. **UI mobile**: egui único (B) ou Flutter no mobile (C)? A decisão muda o custo de background e a velocidade do MVP.
2. **Política de WebView**: o "sem WebView" vale para player (sim) e também para atestação BotGuard oculta (a discutir)? Sem BotGuard, o PO Token fica limitado a estratégias tokenless.
3. **Licença**: o projeto aceitaria GPL-3.0 se isso destravar NewPipeExtractor ou `youtubedl-android`? Hoje é Apache-2.0.
4. **Distribuição**: só sideload/GitHub/F-Droid? Isso afeta o quanto o risco de Termos é operacional.
5. **Offline**: o MVP precisa de download permanente ou só streaming com cache curto?
6. **Revisão jurídica**: quando, com qual jurisdição (BR?) e qual apetite de risco?

---

## 10. Fontes

Todas acessadas em **2026-12-16**; a data entre parênteses é de publicação/atualização quando conhecida.

1. YouTube, *Terms of Service* (vigentes desde 2023-12-15). https://www.youtube.com/static?template=terms
2. yt-dlp, *PO Token Guide* (wiki atualizada em 2026-07-12). https://github.com/yt-dlp/yt-dlp/wiki/Po-Token-Guide
3. yt-dlp, issue #11053, *Clarifications of PO Token process* (2024-09-21). https://github.com/yt-dlp/yt-dlp/issues/11053
4. yt-dlp, issue #16225, *[youtube] Video unavailable: GVS PO Token binding experiment (Data Center IP / VPS)* (2026-03-12). https://github.com/yt-dlp/yt-dlp/issues/16225
5. Brainicism, *bgutil-ytdlp-pot-provider* (README). https://github.com/Brainicism/bgutil-ytdlp-pot-provider
6. gokadzev, *Musify* (versão 10.8.1+191; `pubspec.yaml`). https://github.com/gokadzev/Musify e https://raw.githubusercontent.com/gokadzev/Musify/master/pubspec.yaml
7. gokadzev, *Musify* — `packages/youtube_explode_dart/lib/src/videos/streams/stream_client.dart`. https://raw.githubusercontent.com/gokadzev/Musify/master/packages/youtube_explode_dart/lib/src/videos/streams/stream_client.dart
8. gokadzev, *Musify FAQ* (discussão #728, 2026-02-25). https://github.com/gokadzev/Musify/discussions/728
9. pub.dev, *youtube_explode_dart* (versão 3.1.0, 2026-05-09). https://pub.dev/api/packages/youtube_explode_dart
10. Hexer10, *youtube_explode_dart* (README, clientes e solver Deno/EJS). https://github.com/Hexer10/youtube_explode_dart
11. pub.dev, *just_audio* (versão 0.10.6, 2026-06-29). https://pub.dev/packages/just_audio
12. pub.dev, *audio_service* (versão 0.18.19, 2026-06-29). https://pub.dev/packages/audio_service
13. Android Developers, *Background playback with a MediaSessionService*. https://developer.android.com/media/media3/session/background-playback
14. Android Developers, *Background audio hardening* (mudanças do Android 17). https://developer.android.com/about/versions/17/changes/bg-audio
15. RustAudio, *CPAL* (README: backend Android AAudio, API 26, `ndk_context`). https://github.com/RustAudio/cpal
16. RustAudio, *Rodio CHANGELOG* (0.22.2 em 2026-03-05; Opus via `symphonia-adapter-libopus`). https://github.com/RustAudio/rodio/blob/master/CHANGELOG.md
17. pdeljanov, *Symphonia* (tabela de codecs; Opus sem decoder nativo). https://github.com/pdeljanov/Symphonia
18. crates.io / rustio.net, *rusty_ytdl* (versão 0.7.4, 2024-08-10; health 50/100). https://crates.io/crates/rusty_ytdl e https://rustio.net/crate/rusty_ytdl
19. Mithronn, *rusty_ytdl* issue #57, *403 error continuations due to new changes from Youtube* (2025-10/11). https://github.com/Mithronn/rusty_ytdl/issues/57
20. caya8205-2, *innertube-rs* (versão 0.14.1, 2026-12-08; MIT; QuickJS embutido). https://crates.io/crates/innertube-rs e https://github.com/caya8205-2/innertube-rs
21. ddd, *youtubei* (repositório GitHub; sem publicação no crates.io em 2026-12-16). https://github.com/ddd/youtubei
22. TeamNewPipe, *NewPipeExtractor* (GPL-3.0; v0.27.1 em 2026-11-10; remoção de PO Token Android/iOS na 0.27.0). https://github.com/TeamNewPipe/NewPipeExtractor/releases
23. yausername, *youtubedl-android* (GPL-3.0; Python + yt-dlp + ffmpeg embutidos). https://github.com/yausername/youtubedl-android
24. pub.dev, *ytdlp_flutter* (versão 0.1.0, 2026-08-29; ~30 MB por ABI; notas sobre IP de datacenter e n-token). https://pub.dev/packages/ytdlp_flutter
25. JunkFood02, *Seal* (GPL-3.0; app Android baseado em yt-dlp/youtubedl-android). https://github.com/JunkFood02/Seal
26. MetrolistGroup, *Metrolist* — `BotGuardPoTokenMinter.kt` (WebView + BotGuard; token por vídeo; fallback VISIONOS). https://github.com/MetrolistGroup/Metrolist/blob/main/shared/src/androidMain/kotlin/com/metrolist/shared/youtube/playback/BotGuardPoTokenMinter.kt
27. emilk, *egui* — exemplo `hello_android` e PR #8850 (inicialização no Android, 2026-11-08). https://github.com/emilk/egui/tree/main/examples/hello_android e https://github.com/emilk/egui/pull/8850
28. pub.dev, *flutter_rust_bridge* (versão 2.13.0). https://pub.dev/packages/flutter_rust_bridge
29. Android Developers, *Oboe* (AAudio no Android 8.1+, OpenSL ES antes). https://developer.android.com/games/sdk/oboe
30. Corpora, *yt-dlp "Sign in to confirm you're not a bot": How to Fix It* (2026-11-04; fonte secundária que consolida wiki, README e código do yt-dlp). https://globalcorpora.com/blog/yt-dlp-sign-in-to-confirm-not-a-bot/
