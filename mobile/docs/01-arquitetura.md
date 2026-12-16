# MOBILE 01 — Arquitetura do port Android do RustSound

> **Data:** 2026-12-16 · **Autor:** subagente MOBILE 01 · **Estado:** pesquisa e recomendação
> **Escopo:** leitura do repositório `/workspaces/RustSound` e pesquisa externa. Nenhum arquivo do
> repositório foi alterado; este relatório é a única saída.

---

## Resumo executivo

- **A é tecnicamente viável, mas ainda imaturo em UX.** `eframe` suporta Android desde 0.30
  (2024-12-16) e tem exemplo oficial (`hello_android`) com `glow` + `android-native-activity`
  [1][2][3]. Porém: o AccessKit está deliberadamente desativado no NativeActivity [1][38], o
  teclado virtual tem bugs abertos [36], as *insets*/*safe area* ainda não são resolvidas pelo
  winit [37], e um app real em egui (walker) precisou de 7 classes Java e de contornar teclado e
  ciclo de vida [12].
- **O áudio Rust funciona no Android** desde que o app tenha API 26+: `cpal` usa AAudio
  nativamente [4][5], e `rodio`/Symphonia são Rust puro [6]. Fora de um build `cargo-apk`, é
  obrigatório inicializar `ndk_context` (`JNI_OnLoad`) antes de qualquer chamada ao cpal [4].
- **SQLite funciona**: `rusqlite` com `bundled` compila o SQLite em C pelo NDK (via crate
  `cc`, conforme a documentação do rusqlite). O problema não é o SQLite, é o diretório: `directories::ProjectDirs`
  retorna `None` no Android [13], e o `main.rs` atual faz `.expect("project dirs")`, ou seja,
  **o binário atual panicaria no Android**; o caminho correto vem de
  `AndroidApp::internal_data_path()` [15] ou do `path_provider` no Flutter [14].
- **O YouTube é o risco dominante e é comum a A, B e C.** Em 2026 o `yt-dlp` exige runtime
  JavaScript externo (Deno/Node/QuickJS), scripts EJS e, para vários clientes, um provedor de
  PO token [20][21][22]; embutir Python + JS + provider no Android não é um caminho de produto
  [27]. InnerTube puro também enfrenta PO token/SABR [23][24][25][26]. O `yt-dlp` simplesmente
  não roda nativamente no Android.
- **Recomendação: B** (Flutter como casca de plataforma + núcleo Rust via
  `flutter_rust_bridge`), com **A como alternativa estratégica** se for requisito uma única base
  de UI em Rust, decidida por um spike em dispositivo real. **C é rejeitada** para o produto
  (duplica domínio, banco e extração), embora seja o caminho mais rápido para um app Android
  utilizável.
- **Estado do ambiente:** Java 25.0.5, Gradle 9.8.2, Rust 1.100.1 (em `~/.cargo/bin`, fora do
  `PATH` por padrão), 95 GB livres em `/tmp/opencode`; **sem Android SDK/NDK, sem Flutter/Dart,
  sem dispositivo/emulador** e sem os targets Android instalados. Isso bloqueia a geração de APK,
  mas não bloqueia o esqueleto `mobile/`, a documentação e o `cargo check`/`cargo test` no host.

---

## 1. Contexto e método

O RustSound é hoje um workspace Cargo com seis crates: domínio puro (`rustsound-core`), YouTube
(`rustsound-youtube`, com `yt-dlp` e busca InnerTube), SQLite (`rustsound-db`), áudio
`rodio`/`cpal` (`rustsound-audio`), UI egui/eframe (`rustsound-ui`) e composição (`rustsound-app`)
[repositório, `Cargo.toml` e `README.md`]. As decisões de GUI, áudio e fonte YouTube estão
registradas nas ADRs 0001, 0002 e 0011.

Este relatório responde a três perguntas:

1. **O que já funciona** em cada peça (UI, áudio, banco, YouTube) num Android real?
2. **Qual das três arquiteturas** (A, B, C) entrega o melhor Android com o menor risco?
3. **O que dá para preparar agora**, sem SDK, sem quebrar o build de desktop?

Método: leitura dos crates e ADRs do repositório; pesquisa de fontes atuais em 2026-12-16
(documentação oficial, changelogs, issues, artigos técnicos e crates). **Não houve build em
dispositivo** neste ambiente; as afirmações sobre toolchain são documentais, não medições.

---

## 2. Viabilidade por componente

| Componente | Estado no Android (evidência) | Risco |
|---|---|---|
| **UI egui/eframe** | Suportado desde 0.30; exemplo oficial `hello_android`; features `android-native-activity` e `android-game-activity` [1][2][3] | Médio-alto |
| **Texto/teclado (egui)** | IME com bugs abertos (teclado pisca ao arrastar em `TextEdit`) [36]; walker precisou de `TextInput` Java [12] | Alto |
| **Insets/safe area** | Sem suporte do winit; o próprio exemplo oficial usa um espaçador de 32 px como gambiarra [2][37] | Médio |
| **Acessibilidade (egui)** | `accesskit` proibido no NativeActivity [1][38]; `egui-winit` não ativa o adaptador `accesskit_android` [39] | Alto |
| **Ciclo de vida (egui)** | Activity é destruída no Home; `onDestroy` bloqueia; event loop é único por processo [12] | Alto |
| **Áudio (cpal)** | Backend AAudio, Android 8.0+ (API 26), MSRV 1.85 [4]; `ndk_context` obrigatório fora do cargo-apk [4] | Médio |
| **Decodificação (Symphonia/rodio)** | Rust puro, sem dependência de plataforma; o risco está no cpal [6] | Baixo-médio |
| **SQLite** | `rusqlite` + `bundled` compila via NDK `cc`; FTS5 disponível | Baixo |
| **Diretórios** | `ProjectDirs` → `None` no Android [13]; usar `AndroidApp::internal_data_path()` [15] ou `path_provider` [14] | Alto (crash atual) |
| **YouTube** | `yt-dlp` exige JS runtime/EJS/PO token [20][21][22]; InnerTube puro existe mas também sofre PO token/SABR [23][24][25][26] | Muito alto |
| **Background/MediaSession** | Exige serviço em foreground; o `MediaSessionService` do media3 é Java/Kotlin [19] | Alto no A; baixo no B/C |

### 2.1 UI: egui/eframe no Android

O suporte oficial existe e não é teórico:

- `eframe` ganhou Android em **0.30** (2024-12-16) [1].
- O exemplo `hello_android` declara `crate-type = ["cdylib", "lib"]`, `min_sdk_version = 23`,
  `target_sdk_version = 35` e usa `eframe` com `default-features = false`, `default_fonts`,
  `glow` e `android-native-activity` [2]. O entry point é
  `fn android_main(app: AndroidApp)` com `NativeOptions { android_app: Some(app), .. }` [2].
- As features `android-native-activity` e `android-game-activity` são explícitas no
  `Cargo.toml` do eframe [3]. O Google recomenda `GameActivity` para novos apps nativos, e ela
  traz entrada de texto; o walker ficou no NativeActivity e pagou o preço do teclado [12].
- O próprio exemplo oficial reconhece que não há *safe area*: reserva 32 px no topo até o winit
  resolver as insets [2][37].

**Conclusão:** egui roda. O que não está pronto é a camada de integração com o sistema
(teclado, insets, acessibilidade, ciclo de vida). Essa é exatamente a camada que decide se o
port será “tão bom quanto o Windows”.

### 2.2 Áudio: cpal, AAudio, Oboe e rodio

- `cpal` suporta Android com backend **AAudio** por padrão; mínimo **Android 8.0 (API 26)**,
  MSRV 1.85 [4]. O changelog registra a migração de Oboe para `ndk::audio` na versão 0.16,
  elevando o mínimo para API 26 [5].
- AAudio é o caminho nativo de baixa latência do Android (C API). Oboe é a biblioteca C++ do
  Google que usa AAudio e cai para OpenSL ES em versões antigas [9]. Num app Rust+NDK, dá para
  usar AAudio direto pelo crate `ndk` sem C++ [10]; o cpal já faz isso [5].
- `rodio` toca através do `cpal` e decodifica via Symphonia por padrão [6]. Symphonia é Rust
  puro; o risco de port é do backend de saída, não do decoder.
- **Pegadinhas reais:** o cpal exige `ndk_context::initialize_android_context(vm, activity)`
  quando embarcado via JNI/`flutter_rust_bridge` fora do `cargo-apk` [4]; a sintonia dinâmica de
  buffer do AAudio tem bug aberto no cpal 0.18.2 [40]; e troca de rota (fone, Bluetooth) invalida
  o stream e exige reconstrução [41].
- Para reprodução em segundo plano ainda é preciso foco de áudio, `WAKE_LOCK`, serviço em
  foreground e MediaSession do lado Java/Kotlin [19].

### 2.3 Armazenamento: SQLite e diretórios

- `rusqlite` com `bundled` é a escolha certa para Android: o SQLite é compilado pelo `cc` do
  NDK, sem depender da versão do sistema, e mantém FTS5/JSON1/WAL. O `Cargo.toml` do workspace já
  usa `rusqlite 0.44` com `bundled`.
- O problema é **descobrir o diretório**. `directories::ProjectDirs::from` retorna `None` no
  Android porque não existe um `$HOME` no sentido XDG; a issue oficial documenta isso [13]. O
  `main.rs` atual faz:
  ```rust
  let dirs = ProjectDirs::from(...).unwrap_or_else(|| ProjectDirs::from(...).expect("project dirs"));
  ```
  No Android isso **entra em panic**. As alternativas são `AndroidApp::internal_data_path()`
  (Rust/NDK) [15], `path_provider` no Flutter [14], ou o fork `robius-directories`, que usa
  `Context.getFilesDir()`/`getCacheDir()` [14].
- Não é necessária permissão de armazenamento para o diretório interno do app. Só faz sentido
  pedir `READ_MEDIA_AUDIO` se houver importação de arquivos locais.

### 2.4 YouTube no mobile: o ponto mais difícil

O estado atual (dezembro de 2026) é hostil a qualquer cliente não oficial:

- **yt-dlp** precisa de um **runtime JavaScript externo** (Deno recomendado, Node 22+ ou
  QuickJS), dos scripts **EJS** e, dependendo do cliente, de um **provedor de PO token**
  [20][21][22]. O anúncio oficial confirma que isso vale para o YouTube, não para os outros
  milhares de sites [22].
- **PO token e SABR** são mecanismos diferentes: o primeiro é atestação de origem; o segundo é
  um protocolo de entrega por sessão que substitui URLs estáticas [21]. Ambos quebram clientes.
- **No Android não existe yt-dlp nativo.** As alternativas embutidas são wrappers que carregam
  Python (youtubedl-android, Chaquopy) e, agora, também JS e ffmpeg [27]. Isso significa dezenas
  de MB, inicialização lenta, consumo de bateria e licenças de terceiros (o wrapper historicamente
  é GPL), incompatível com um player Apache-2.0.
- **InnerTube puro em Rust** existe: `rustypipe` 0.11 (GPL-3.0, requer o binário separado
  `rustypipe-botguard` para PO token) [23] e `innertube-rs` 0.14 (embute QuickJS para decifrar
  assinatura/n-token) [24]. Ou seja: até a via pura precisa de JS para a assinatura e, muitas
  vezes, de BotGuard/PO token.
- **NewPipe**, referência mobile em Java, também sofre: precisa implementar SABR e chegou a usar
  WebView para o DroidGuard [25][26]. O Musify (referência do projeto) usa
  `youtube_explode_dart` + `just_audio` [32][29].
- **Legal**: os Termos do YouTube restringem download fora do que a plataforma oferece; a Play
  Store também remove apps de download. A ADR-0011 já registra o risco e recomenda revisão
  jurídica. No Android isso pesa mais, porque a distribuição tende a ser por APK/F-Droid.

**Conclusão:** o RustSound deve manter a porta `YouTubeGateway` e tratar a extração como
componente substituível, com cache agressivo, teste de contrato e degradação graciosa. Não se
deve prometer “sempre toca”.

### 2.5 Integração Android: o que o framework dá e o que você constrói

| Necessidade | Flutter (B/C) | egui (A) |
|---|---|---|
| Teclado virtual / IME | Pronto | Bugs abertos; GameActivity ajuda; `TextInput` Java no caso walker [12][36] |
| Safe area / insets | Pronto | Manual até o winit resolver [37] |
| TalkBack / acessibilidade | `Semantics` nativo | Desativado no NativeActivity; exige `accesskit_android` + integração [1][38][39] |
| Serviço em foreground + notificação | `audio_service`/`just_audio_background` [30][31] | Escrever serviço Java/Kotlin + JNI + MediaSession [19] |
| Ciclo de vida / recriação | Framework trata | Activity destruída no Home; matar processo no destroy foi o contorno do walker [12] |
| Foco de áudio / fones / Bluetooth | Plugins tratam | Implementar no serviço |

---

## 3. Comparação A / B / C

| Critério | **A: Rust + egui via NDK** | **B: Flutter UI + núcleo Rust (FRB)** | **C: Flutter puro** |
|---|---|---|---|
| Reuso do código atual | Máximo: core, db, youtube, audio e ui | Alto no núcleo (core, db, youtube); UI mobile reescrita | Nenhum: reescreve domínio, banco e extração |
| UI mobile (toque, insets, teclado) | Média/baixa: insets e IME pendentes [36][37] | Alta: widgets Material, insets, teclado | Alta |
| Acessibilidade (TalkBack) | Falha hoje; exige trabalho no accesskit [1][38][39] | Alta (`Semantics`) | Alta |
| Background / MediaSession | Manual (serviço Java + JNI) [19] | Plugins maduros [30][31] | Plugins maduros |
| Áudio Rust (cpal/AAudio) | Direto, API 26+, contexto JNI [4] | Possível, mas exige `ndk_context` [4]; MVP pode usar áudio Dart | Não usa Rust |
| SQLite | `rusqlite` bundled funciona | Idem, caminho vindo do Dart | `sqflite`/drift |
| YouTube | InnerTube puro; mesmo risco de PO token/SABR | Idem no Rust, ou `youtube_explode` no Dart | `youtube_explode` (Musify) [29][32] |
| Maturidade da plataforma | Média: eframe Android desde 0.30 [1] | Alta: Flutter + FRB 2.13 estável [28] | Alta |
| Esforço inicial (estimativa)* | 9–13 semanas | 7–10 semanas | 6–9 semanas |
| Manutenção | Uma UI e um runtime; glue Android própria | Duas UIs (desktop egui, mobile Flutter), um núcleo Rust | Duas bases completas |
| Identidade / prioridade Rust | Máxima | Média-alta: Rust dono do núcleo | Baixa |
| Licença | Apache-2.0 preservada | Apache-2.0 + BSD do Flutter | Apache-2.0 + BSD |
| **Veredito** | Viável com gate; maior risco de UX | **Recomendada** | Rejeitada para o produto; fallback tático |

\* Estimativa grosseira para 1 desenvolvedor familiarizado com o código, sem contar o risco YouTube;
não é medição. O esforço de A e B é próximo; o que difere é onde está a incerteza.

---

## 4. Recomendação

**Recomendo B: Flutter como casca de plataforma no Android e Rust como núcleo de produto.**

Motivo: os critérios eliminatórios de um player no Android são de **plataforma**, não de
renderização — reprodução em segundo plano, MediaSession/notificação, foco de áudio, fones,
acessibilidade, teclado, insets e ciclo de vida. O Flutter resolve esses pontos com plugins
maduros [30][31]; o egui ainda tem lacunas abertas neles [1][36][37][38]. O Rust continua dono
do domínio, do SQLite, da busca/extração e do download. Isso satisfaz “priorizar Rust” no que
importa (o motor) sem apostar a UX numa camada ainda imatura.

**A é a alternativa estratégica** se for requisito de produto uma única base de UI em Rust
(desktop e mobile). Nesse caso, o caminho é `GameActivity` + `glow` + serviço Java/Kotlin, com um
spike em dispositivo antes de qualquer compromisso. **C fica como fallback tático**: é o caminho
mais rápido para um app bom, mas joga fora o núcleo Rust e cria duas bases de produto.

**Gate de decisão (1–2 semanas em dispositivo real, antes de escrever muito código):**

1. egui: abrir o app, rolar uma lista, focar a busca, digitar com o teclado, girar a tela.
2. Background: tocar, apertar Home, apagar a tela por 10 min, controlar pela notificação,
   desconectar fone, atender uma ligação (perda de foco).
3. TalkBack: ler e acionar campo de busca, item de lista e botão de play.
4. YouTube: resolver e tocar 10 vídeos por 30 min; medir falhas.
5. Memória/bateria: RSS e consumo em 1 h de reprodução.

Critérios de abandono de A: TalkBack inutilizável, teclado perdendo texto, background instável ou
resolução de áudio abaixo de 70%. Se A falhar, B já está justificada; se B falhar por peso/FFI,
C é o recuo.

---

## 5. Arquitetura proposta (B)

### 5.1 Visão de camadas

```text
┌─────────────────────────── App Android (Flutter) ───────────────────────────┐
│  UI Flutter (Dart, Material 3, layout mobile)                                │
│   ├─ Busca · Fila · Tocando agora · Playlists · Ajustes                      │
│   ├─ just_audio + audio_service + just_audio_background                      │
│   │     └─ serviço em foreground, MediaSession, notificação, foco de áudio   │
│   └─ flutter_rust_bridge (código gerado)                                     │
│          │                                                                  │
│  ┌───────▼──────────── Rust: crates/rustsound-mobile ─────────────────────┐  │
│  │ api.rs: comandos/eventos e streams expostos ao Dart                   │  │
│  │ controlador: uma thread dona do SQLite e do gateway (ADR-0004)        │  │
│  │ ├─ rustsound-core    domínio, fila, comandos/eventos                  │  │
│  │ ├─ rustsound-db      rusqlite bundled; caminho recebido do Dart       │  │
│  │ ├─ rustsound-youtube porta + InnertubeGateway (sem yt-dlp no Android) │  │
│  │ └─ (fase 2) rustsound-audio  cpal/AAudio atrás de AudioControl        │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘

Desktop (inalterado): rustsound-app (eframe) → mesmos crates de núcleo
```

### 5.2 Fronteiras e contratos

- **Dart nunca** faz parse de JSON do YouTube nem abre o SQLite.
- **Rust nunca** conhece `Activity`, `Service`, permissões ou widgets. Nada de tipos Android no
  `rustsound-core`.
- **Caminhos:** o Dart obtém `getApplicationSupportDirectory()`/`getCacheDir()` via
  `path_provider` e passa para o Rust no `init`. O `directories` deixa de ser usado no mobile
  (o `ProjectDirs` retorna `None`) [13][14].
- **Erros:** `Result` do FRB vira exceção Dart; nenhum `panic!` atravessa a FFI.
- **Eventos:** os `mpsc` atuais são adaptados para streams do FRB, preservando o padrão
  comando/evento e o “cada comando responde com exatamente um evento”.
- **Threads:** mantém-se a thread controladora; o Flutter não bloqueia.

### 5.3 Áudio e segundo plano

Duas fases, deliberadamente separadas:

- **MVP (recomendado):** o áudio é do Dart. `just_audio` toca, `audio_service` mantém o serviço
  em foreground e a MediaSession [30][31]. O Rust resolve a URL e **baixa o áudio para o cache**
  do app; o ExoPlayer toca `file://`. Vantagens: seek confiável, URL que expira deixa de importar,
  notificação/lock screen/Bluetooth/foco de áudio resolvidos por plugin.
- **Fase 2:** se gapless, EQ, ReplayGain ou DSP exigirem o motor próprio (ADR-0002), o Rust pode
  assumir a saída via `cpal`/AAudio dentro do processo do serviço. Aí é obrigatório
  `ndk_context::initialize_android_context` no `JNI_OnLoad` [4], tratar `DeviceChanged`/
  `StreamInvalidated` reconstruindo o stream [41] e manter a MediaSession no lado Java/Dart [19].

Essa divisão evita no MVP o pior acoplamento: um callback de áudio Rust dependendo de um
`Activity` que o Android pode destruir.

### 5.4 YouTube

- Manter a porta `YouTubeGateway` (`search`, `resolve_stream`, `download_audio`).
- `YtDlpGateway` continua no desktop; no Android, `#[cfg(not(target_os = "android"))]` ou uma
  feature `ytdlp`.
- Novo `InnertubeGateway` reaproveitando o parser de busca existente
  (`rustsound-youtube/src/innertube.rs`) e adicionando `/player` + decifra de assinatura/n-token.
  Se precisar de JS, embutir QuickJS (como o `innertube-rs` [24]) em vez de um runtime inteiro.
- PO token: tratar como degradação explícita. Enquanto houver cliente que dispense token, usar;
  quando não houver, mostrar erro claro e oferecer cache já baixado. Não embutir Python/Deno.
- Cache de áudio no diretório interno, com limite e LRU.
- Conformidade: manter o aviso da ADR-0011 e não publicar na Play Store sem revisão jurídica.

### 5.5 O que muda no código atual

| Crate | Mudança |
|---|---|
| `rustsound-core` | Nenhuma (já é puro) |
| `rustsound-db` | Nenhuma; continua recebendo `&Path` |
| `rustsound-youtube` | Separar yt-dlp por target/feature; adicionar gateway InnerTube |
| `rustsound-audio` | Inalterado no MVP; reutilizado na fase 2 |
| `rustsound-ui` / `rustsound-app` | Continuam sendo o desktop; corrigir o `expect("project dirs")` para não paniquear em Android |
| **novo** `rustsound-mobile` | API FRB, controlador mobile, inicialização de path/log |

---

## 6. Dependências nativas e toolchain

| Dependência | Versão/observação | Onde aparece |
|---|---|---|
| Android SDK platform | 35 ou 36 (AGP 9.6 suporta até API 37) [17] | A/B/C |
| Build Tools | 36/37 [17] | A/B/C |
| NDK | 28.2 (default do AGP 9.x) ou 29.0.14206865 (exemplo egui) [2][17] | A/B (Rust) |
| Gradle | 9.9.x via wrapper para AGP 9.6 (o sistema tem 9.8.2) [16][17] | A/B/C |
| JDK | 17 mínimo; Gradle 9.1+ roda em Java 25 [16][18] | A/B/C |
| `rustup` targets | `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` | A/B |
| `cargo-ndk` | Gera `jniLibs` e configura CC/AR/linker [34] | A/B |
| `cargo-apk2` | Alternativa ao cargo-apk estagnado [33][35] | A |
| `android-activity` + `winit` | Backend NativeActivity/GameActivity [3][15] | A |
| `flutter_rust_bridge_codegen` | 2.13.x (estável, 2026-08-23) [28] | B |
| Flutter SDK | stable atual (Dart 3.9+ é exigido pelo FRB 2.13) [28] | B/C |
| `jni` + `ndk-context` | Inicialização do cpal/AAudio [4] | A/B (se áudio Rust) |
| `libaaudio` / `liblog` / `libandroid` | Fornecidas pelo NDK/dispositivo; AAudio exige API 26 [4][8] | A/B |
| `libEGL` / `libGLESv3` | Renderer `glow` do eframe [2][3] | A |
| SQLite (C) | Compilado pelo `cc` do NDK com `bundled` | A/B |
| `ring` (via rustls/ureq) | Preferir a `aws-lc-sys`, que exige cmake e ajuste do CC no Android [42] | A/B |

> Observação de ambiente: o `rustc`/`cargo` existem em `~/.cargo/bin`, mas não estão no `PATH`
> desta sessão (`export PATH="$HOME/.cargo/bin:$PATH"`). Os targets instalados são apenas
> `x86_64-pc-windows-msvc` e `x86_64-unknown-linux-gnu`.

---

## 7. Passos de build

### 7.1 Host (funciona hoje)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

O `mobile/` não deve quebrar esses comandos: as dependências Android entram em
`[target.'cfg(target_os = "android")'.dependencies]` e o crate mobile só compila no target Android.

### 7.2 Android (bloqueado neste ambiente: falta SDK/NDK)

```sh
# 1. SDK (fora deste ambiente)
export ANDROID_HOME=/opt/android-sdk
sdkmanager "platform-tools" "platforms;android-36" "build-tools;36.0.0" \
           "ndk;29.0.14206865"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"

# 2. Rust
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk

# 3. 16 KB pages (NDK r28+ já faz; explícito se r27)
# .cargo/config.toml:
# [target.aarch64-linux-android]
# rustflags = ["-C", "link-arg=-Wl,-z,max-page-size=16384"]
# [target.x86_64-linux-android]
# rustflags = ["-C", "link-arg=-Wl,-z,max-page-size=16384"]
```

**Variante B (Flutter):**

```sh
# Flutter SDK instalado (fora deste ambiente)
flutter doctor
flutter_rust_bridge_codegen generate

cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o mobile/flutter/android/app/src/main/jniLibs \
  build -p rustsound-mobile --release

cd mobile/flutter
flutter build apk --release          # ou --debug / flutter run
adb install -r build/app/outputs/flutter-apk/app-release.apk
```

**Variante A (egui):**

```sh
cargo apk2 run --target aarch64-linux-android --lib
# ou
cargo ndk -t arm64-v8a -o mobile/android/app/src/main/jniLibs \
  build -p rustsound-android --release
cd mobile/android && ./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

**Custo de build (estimativas, não medidas):** SDK + NDK + Gradle ≈ 3–5 GB de disco e 20–60 min
de download; primeira compilação Rust para Android 10–25 min (egui/wgpu é o pior caso);
build limpo de release 3–10 min; Flutter acrescenta ~2 GB e 2–5 min por build. O APK tende a
ficar na casa de 10–25 MB por ABI (Rust) mais a base do Flutter no caso B.

---

## 8. Riscos

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| YouTube quebra (PO token/SABR) | Alta | Alto | Porta plugável, clientes alternativos, cache, teste de contrato, mensagem clara |
| Extração no mobile sem yt-dlp | Alta | Alto | InnerTube próprio + QuickJS; degradação explícita; nunca embutir Python |
| egui: IME/insets/TalkBack (A) | Alta | Alto | GameActivity, spike em dispositivo; migrar para B se falhar [12][36][37][38] |
| Ciclo de vida no A (Activity destruída) | Alta | Alto | Serviço foreground, persistir estado, encerrar processo no destroy [12] |
| `ProjectDirs` → `None` no Android | Alta | Alto (panic) | Usar `AndroidApp::internal_data_path()`/`path_provider`; remover o `expect` [13][15] |
| `ndk_context` não inicializado com cpal | Média | Alto | `JNI_OnLoad` antes de qualquer chamada [4] |
| Troca de rota invalida stream | Média | Médio | `error_callback` + rebuild; foco de áudio no serviço [41] |
| Bug de buffer AAudio no cpal | Média | Médio | Fixar buffer, monitorar xruns, acompanhar issue [40] |
| 16 KB pages (Play) | Média | Alto | NDK r28+, AGP 8.5.1+, `readelf` 0x4000, `zipalign -P 16` [7][11] |
| TLS `aws-lc-sys` no Android | Média | Médio | Usar `ring`; testar cross-compile [42] |
| Licença GPL (rustypipe, NewPipe, youtubedl-android) | Média | Alto | Evitar; auditoria com `cargo-deny`; InnerTube próprio |
| Política da Play Store / ToS | Alta | Alto | Distribuir fora da Play; revisão jurídica (ADR-0011) |
| Java/Gradle/AGP incompatíveis | Média | Baixo | Wrapper 9.9.x, JDK 17/21/25 documentado [16][17] |
| APK grande / memória | Baixa-média | Médio | LTO, strip, uma ABI por APK, perfil release |
| Duas linguagens no B | Média | Médio | Contrato FRB pequeno, lógica testada no Rust, codegen em CI [28] |

---

## 9. O que está bloqueado sem SDK

| Atividade | Sem Android SDK/NDK | Sem Flutter SDK |
|---|---|---|
| Gerar APK/AAB | **Bloqueado** | **Bloqueado** (B/C) |
| Linkar `.so` Rust para Android | **Bloqueado** ( falta o linker do NDK) | n/a |
| Compilar SQLite/AAudio para Android | **Bloqueado** | n/a |
| Rodar em emulador/dispositivo | **Bloqueado** | **Bloqueado** |
| Verificar 16 KB / zipalign | **Bloqueado** | **Bloqueado** |
| Testar TalkBack/teclado/background | **Bloqueado** | **Bloqueado** |
| `flutter create/pub get/analyze/test` | n/a | **Bloqueado** |
| Escrever `mobile/`, configurações e docs | Possível | Possível |
| `cargo check/test` no host | Possível | Possível |
| `rustup target add *-linux-android` | Possível (download), mas pouco útil sem NDK | n/a |
| Análise estática de Dart | n/a | Limitada (sem analyzer) |

O ambiente tem Java 25 e Gradle 9.8.2, que são compatíveis com Gradle 9.1+ e AGP 9.x [16][17];
ainda assim, para reduzir atrito com `sdkmanager` e templates Flutter, JDK 17/21 é a escolha
mais segura.

---

## 10. Plano mínimo para `mobile/` no repositório

Objetivo: versionar a arquitetura e o esqueleto de build, **sem APK, sem keystore, sem binários e
sem artefatos de build**. Nada aqui deve quebrar o workspace de desktop.

```text
mobile/
├── README.md                     # escopo, estado, pré-requisitos, como buildar
├── docs/
│   ├── 01-arquitetura.md         # este relatório
│   └── ADR-mobile-0001.md        # proposta: Flutter shell + núcleo Rust (B), gate de spike
├── scripts/
│   ├── check-toolchain.sh        # detecta Java/Gradle/SDK/NDK/Flutter; não instala nada
│   └── build-android.sh          # recusa rodar se faltar SDK; documenta os comandos
├── .gitignore                    # target/, jniLibs/, .gradle/, *.apk, *.aab, keystores...
└── (após o spike) flutter/        # app Flutter + android/ gerado
```

E, no workspace Rust, um membro novo (não dentro de `mobile/` para seguir a convenção atual):

```text
crates/rustsound-mobile/
├── Cargo.toml                    # crate-type = ["cdylib", "staticlib"]; FRB
└── src/
    ├── lib.rs                    # init, path, logging
    ├── api.rs                    # contratos FRB (comandos/eventos)
    └── controller.rs             # thread dona do SQLite + gateway
```

Conteúdo mínimo dos arquivos:

- **`mobile/README.md`**: “Android port em avaliação. Não há APK neste repositório. Requer
  Android SDK/NDK e Flutter para a variante B; veja `docs/01-arquitetura.md`.”
- **`mobile/scripts/check-toolchain.sh`** (esboço):
  ```bash
  #!/usr/bin/env bash
  set -euo pipefail
  missing=0
  need() { command -v "$1" >/dev/null 2>&1 || { echo "faltando: $1 ($2)"; missing=1; }; }
  need java "JDK 17-25"
  need gradle "Gradle 9.1+ (ou use o wrapper)"
  [ -n "${ANDROID_HOME:-}" ] || { echo "faltando: ANDROID_HOME"; missing=1; }
  [ -n "${ANDROID_NDK_HOME:-}" ] || echo "aviso: ANDROID_NDK_HOME não definido (cargo-ndk tenta detectar)"
  need flutter "Flutter SDK (variante B/C)"
  exit "$missing"
  ```
- **`mobile/scripts/build-android.sh`**: roda `check-toolchain.sh`, e só então executa
  `cargo ndk ...` + `flutter build apk` (ou `gradlew`). Sem SDK, sai com código 2 e uma mensagem
  apontando o README.
- **`mobile/.gitignore`**:
  ```gitignore
  /target/
  **/jniLibs/
  .gradle/
  local.properties
  *.apk
  *.aab
  *.jks
  *.keystore
  flutter/.dart_tool/
  flutter/build/
  ```
- **`mobile/docs/ADR-mobile-0001.md`**: decisão proposta (B), alternativas A/C, gate de spike e
  critérios de abandono (copiados da seção 4).
- **CI**: não adicionar job Android até existir runner com SDK. O job atual de host continua
  valendo; quando houver SDK, rodar `cargo check --target aarch64-linux-android -p rustsound-mobile`
  e `flutter build apk --debug`.

O que **não** versionar: `app-release.apk`, `jniLibs/*.so`, `.gradle/`, `local.properties`,
keystores, `flutter/build/`, `.dart_tool/`, `rustsound_cache.json`.

---

## 11. Spike de decisão (resumo operacional)

| Dia | Atividade | Saída |
|---|---|---|
| 1 | Instalar SDK/NDK/Flutter, compilar o “hello world” de cada variante | Build reproduzível |
| 2–3 | Portar busca + lista + reprodução de uma faixa no A e no B | Comparação funcional |
| 4 | Background, notificação, foco, fone, Bluetooth | Nota de estabilidade |
| 5 | TalkBack, teclado, insets, rotação | Nota de acessibilidade/UX |
| 6 | YouTube: 10 vídeos, 30 min, cache | Taxa de sucesso |
| 7 | Medir memória, bateria, tamanho de APK | Decisão A vs B |

Critérios: se A passar em acessibilidade/teclado/background, ele vence pela unificação em Rust;
se falhar em qualquer um, B vence. C só entra se o custo de manter Rust no mobile superar o
valor de reuso do núcleo.

---

## Fontes

Todas acessadas em **2026-12-16**, salvo indicação em contrário.

| # | Fonte | URL | Data |
|---|---|---|---|
| 1 | eframe CHANGELOG (Android 0.30; accesskit desativado 0.32; 0.38.1) | https://github.com/emilk/egui/blob/main/crates/eframe/CHANGELOG.md | 0.38.1 em 2026-12-14 |
| 2 | Exemplo oficial `hello_android` (README, Cargo.toml, lib.rs) | https://github.com/emilk/egui/tree/main/examples/hello_android | 2026-12-16 |
| 3 | eframe `Cargo.toml` (features Android) | https://github.com/emilk/egui/blob/main/crates/eframe/Cargo.toml | 2026-12-16 |
| 4 | cpal README (AAudio; API 26; `ndk_context`) | https://github.com/RustAudio/cpal | 2026-12-16 |
| 5 | cpal CHANGELOG (migração Oboe → `ndk::audio` na 0.16; 0.18.2) | https://github.com/RustAudio/cpal/blob/master/CHANGELOG.md | 0.18.2 em 2026-08-16 |
| 6 | rodio (cpal + Symphonia) | https://github.com/RustAudio/rodio | 2026-12-16 |
| 7 | Android: suporte a páginas de 16 KB | https://developer.android.com/guide/practices/page-sizes | atualizado 2026-12-09 |
| 8 | AAudio (guia Android NDK) | https://developer.android.com/ndk/guides/audio/aaudio/aaudio | 2026-12-16 |
| 9 | Oboe (Android Developers) | https://developer.android.com/games/sdk/oboe | 2026-12-16 |
| 10 | “Low-Latency Audio DSP with Rust: AAudio and Oboe” | https://www.davthecoder.com/blog/low-latency-audio-dsp-rust-android-aaudio-oboe | 2026-09-25 |
| 11 | “Binary Size and the 16KB Page Requirement” | https://www.davthecoder.com/blog/rust-binary-size-android-16kb-page-size | 2026-10-16 |
| 12 | “Writing a whole Android app in Rust” (walker) | https://k-forge.dev/blog/android-app-in-rust | 2026-09-27 |
| 13 | directories-rs #83: sem diretório de projeto no Android | https://codeberg.org/dirs/directories-rs/issues/83 | 2023-06-29 |
| 14 | robius-directories (fork com suporte a Android) | https://github.com/project-robius/robius-directories | 2026-12-16 |
| 15 | `android_activity::AndroidApp` (`internal_data_path`) | https://docs.rs/android-activity/latest/android_activity/struct.AndroidApp.html | 2026-12-16 |
| 16 | Gradle Compatibility Matrix (Java 17–27; Gradle 9.1+ roda em Java 25) | https://docs.gradle.org/current/userguide/compatibility.html | Gradle 9.9.4, 2026-12-16 |
| 17 | Android Gradle Plugin: versões e requisitos (AGP 9.6: Gradle 9.9.3, JDK 17, NDK 28.2) | https://developer.android.com/build/releases/about-agp | atualizado 2026-12-15 |
| 18 | “Java versions in Android builds” | https://developer.android.com/build/jdks | atualizado 2026-12-04 |
| 19 | Background playback com MediaSessionService (media3) | https://developer.android.com/media/media3/session/background-playback | 2026-12-16 |
| 20 | yt-dlp Wiki: EJS (runtime JS, scripts) | https://github.com/yt-dlp/yt-dlp/wiki/EJS | 2026-07-12 |
| 21 | yt-dlp Wiki: PO Token Guide | https://github.com/yt-dlp/yt-dlp/wiki/Po-Token-Guide | 2026-07-12 |
| 22 | yt-dlp #15012: runtime JS externo exigido para o YouTube | https://github.com/yt-dlp/yt-dlp/issues/15012 | criado 2025-11-12 |
| 23 | rustypipe 0.11 (GPL-3.0; PO token via rustypipe-botguard) | https://docs.rs/rustypipe/latest/rustypipe/ | 2026-12-16 |
| 24 | innertube-rs 0.14 (QuickJS para assinatura/n-token) | https://docs.rs/innertube-rs/latest/innertube_rs/ | 2026-12-16 |
| 25 | NewPipe #12248: coordenação da implementação de SABR | https://github.com/TeamNewPipe/NewPipe/issues/12248 | aberto em 2026 |
| 26 | NewPipe #13320: SABR forçando formatos limitados | https://github.com/TeamNewPipe/NewPipe/issues/13320 | aberto em 2026-03-08 |
| 27 | youtubedl-android (yt-dlp + Python no Android) | https://github.com/yausername/youtubedl-android | 2026-12-16 |
| 28 | flutter_rust_bridge 2.13.0 (estável) | https://github.com/fzyzcjy/flutter_rust_bridge | 2.13.0 em 2026-08-23 |
| 29 | youtube_explode_dart 3.1.0 | https://pub.dev/packages/youtube_explode_dart | 3.1.0 em maio/2026 |
| 30 | audio_service (background + MediaSession) | https://pub.dev/packages/audio_service | 2026-12-16 |
| 31 | just_audio_background | https://pub.dev/packages/just_audio_background | 2026-12-16 |
| 32 | Musify (referência do projeto) | https://github.com/gokadzev/Musify | 2026-12-16 |
| 33 | cargo-apk2 (fork do cargo-apk estagnado) | https://github.com/mzdk100/cargo-apk2 | 2026-12-16 |
| 34 | cargo-ndk | https://github.com/bbqsrc/cargo-ndk | 2026-12-16 |
| 35 | Slint Docs: Android (cargo-apk, cargo-apk2, cargo-ndk, xbuild) | https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/ | 2026-12-16 |
| 36 | egui #8884: teclado Android pisca ao arrastar em TextEdit | https://github.com/emilk/egui/issues/8884 | aberto em 2026-11-13 |
| 37 | winit #3910: safe area no Android | https://github.com/rust-windowing/winit/issues/3910 | 2026-12-16 |
| 38 | egui #6855: desativar accesskit no Android NativeActivity | https://github.com/emilk/egui/pull/6855 | 2025 |
| 39 | Relato de integração `accesskit_android`/TalkBack | https://github.com/anefzaoui/misterdownloadmanager/issues/2492 | 2026 |
| 40 | cpal #1414: ajuste dinâmico de buffer do AAudio | https://github.com/RustAudio/cpal/issues/1414 | 2026 |
| 41 | rodio #836: reconstruir stream após invalidação no Android | https://github.com/RustAudio/rodio/issues/836 | 2026 |
| 42 | ureq #1013: backend TLS padrão (ring vs aws-lc) | https://github.com/algesten/ureq/issues/1013 | 2026-12-16 |
