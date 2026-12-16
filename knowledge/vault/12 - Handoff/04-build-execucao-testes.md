---
type: handoff
agente: "04 - Documentador"
rodada: 1
data: 2026-12-16
status: aberta
tags: [rustsound, handoff, build, testes, android, codespaces]
---

# 04 - Build, execução e testes (desktop + Android)

Documento de passagem para o próximo agente: como compilar, rodar e testar o RustSound neste repositório, com os comandos exatos e o que foi **verificado** neste Codespace em 2026-12-16.

Somente leitura no código: nenhum arquivo do repositório foi alterado, exceto esta nota.

## 0. Fontes consultadas

`Cargo.toml`, `rust-toolchain.toml`, `crates/rustsound-ui/Cargo.toml`, `mobile/app/pubspec.yaml`, `mobile/app/android/{build.gradle.kts,settings.gradle.kts,gradle.properties,app/build.gradle.kts,gradle/wrapper/gradle-wrapper.properties}`, `.github/workflows/{ci.yml,release-windows.yml}`, `scripts/fetch-ytdlp.sh`, `mobile/build-rust-android.sh`, `mobile/flutter_rust_bridge.yaml`, `README.md`, `AGENTS.md`, `mobile/README.md`, `mobile/docs/01-arquitetura.md`.

## 1. Versões verificadas neste ambiente

Nada aqui é estimativa: veio de `rustc --version`, `flutter --version`, `java -version`, `sdkmanager --list_installed`, `cargo ndk --version`, `gradle --version` e do APK gerado.

| Item | Versão |
|---|---|
| Rust / Cargo | 1.100.1 (toolchain `stable`; workspace declara `rust-version = "1.89"`, edition 2024) |
| Flutter | 3.50.3 stable |
| Dart | 3.14.3 (`pubspec.yaml` exige `sdk: ^3.14.3`) |
| Java | OpenJDK 25.0.5 (Microsoft), em `JAVA_HOME=/usr/local/sdkman/candidates/java/current` |
| Gradle (wrapper do projeto) | 9.5.0 |
| Gradle do sistema (sdkman) | 9.8.2 |
| Android Gradle Plugin (AGP) | 9.3.1 |
| Kotlin (plugin Gradle) | 2.4.20 |
| Android SDK Platform | android-36 (compileSdk/targetSdk do APK = 36; minSdk = 24) |
| Build Tools | 36.0.0 |
| Platform Tools (adb) | 37.0.3 |
| NDK | 28.2.13676358 |
| CMake | 3.22.1 |
| Emulador | 37.3.10 |
| System image | android-35 `google_apis` `x86_64` (Android 15, API 35) |
| `cargo-ndk` | 4.1.2 |
| `flutter_rust_bridge_codegen` | 2.13.0 |
| Targets Rust Android | `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` |
| APK release existente | `app-release.apk`, 62.197.282 bytes, `dev.rustsound.rustsound_mobile` 1.0.0 (versionCode 1), ABIs arm64-v8a / armeabi-v7a / x86_64 |

Observações:

- O APK existente é **release assinado com a chave de debug** (`mobile/app/android/app/build.gradle.kts` usa `signingConfig = signingConfigs.getByName("debug")`). Não há keystore no repositório (`*.jks`/`*.keystore` estão no `.gitignore`).
- O `mobile/README.md` está desatualizado: ele diz que nenhum APK foi gerado, mas existe APK em `mobile/app/build` e o app está instalado/rodando no emulador. Ver seção 11.

## 2. Onde cada ferramenta está e o que está no `PATH`

Neste Codespace, `cargo`, `flutter`, `adb` e `sdkmanager` **não** estão no `PATH` padrão. Os SDKs foram instalados em `/tmp/opencode`:

| Ferramenta | Caminho |
|---|---|
| Flutter | `/tmp/opencode/flutter` (bin em `/tmp/opencode/flutter/bin`) |
| Android SDK | `/tmp/opencode/android-sdk` |
| NDK | `/tmp/opencode/android-sdk/ndk/28.2.13676358` |
| adb | `/tmp/opencode/android-sdk/platform-tools/adb` |
| Emulador | `/tmp/opencode/android-sdk/emulator/emulator` |
| Rust | `$HOME/.cargo/bin` |
| Gradle caches | `/home/codespace/.gradle` (3,1 GB) |

Exports usados nesta verificação:

```sh
. "$HOME/.cargo/env"                     # cargo/rustc
export ANDROID_HOME=/tmp/opencode/android-sdk
export ANDROID_SDK_ROOT=$ANDROID_HOME
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/28.2.13676358
export PATH="/tmp/opencode/flutter/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/emulator:$HOME/.cargo/bin:$PATH"
# JAVA_HOME já vem definido no Codespace (Java 25).
```

> `/tmp` é efêmero. Em um rebuild do Codespace, Flutter/SDK/emulador somem e precisam ser reinstalados. Instale fora do volume de 32 GB do workspace quando possível.

## 3. Ambiente Linux (host)

Fatos do host: Ubuntu 24.04.5 LTS, kernel 6.8, 4 vCPU, 15 GiB de RAM, `/dev/kvm` presente.

### 3.1 Pacotes de sistema para o desktop

Do `README.md` e do workflow `ci.yml`:

```sh
sudo apt-get update
sudo apt-get install -y libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libudev-dev
```

O `flutter doctor -v` também aponta faltas para desenvolvimento **Flutter Linux desktop** (não necessário para o app desktop Rust nem para o Android): `ninja-build`, `libgtk-3-dev`, `mesa-utils`.

### 3.2 Espaço em disco

Medido nesta rodada:

| Local | Tamanho / livre |
|---|---|
| `/workspaces` (volume do repo) | 32 GB, **2,9 GB livres** |
| `/tmp` | 118 GB, ~69 GB livres |
| `target/` do workspace | 5,9 GB |
| `mobile/app/build` | ~1,0 GB |
| Android SDK | 7,2 GB |
| Flutter SDK | 2,3 GB |
| `~/.gradle` | 3,1 GB |

Por isso a regra do `AGENTS.md`: para builds paralelos, `CARGO_TARGET_DIR=/tmp/opencode/target-<agente>`. Rodar dois `cargo` no mesmo `target/` corrompe o build.

## 4. Desktop (Rust)

Diretório: `/workspaces/RustSound`.

### 4.1 Verificar, testar e lintar (verificado)

```sh
cd /workspaces/RustSound
. "$HOME/.cargo/env"

cargo fmt --all --check                              # exit 0
cargo test --workspace                              # 74 testes passaram
cargo clippy --workspace --all-targets -- -D warnings # exit 0 (limpo)
```

Para formatar de verdade: `cargo fmt --all`.

O `ci.yml` roda `cargo fmt --all --check` apenas no Linux, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` nos dois SOs.

### 4.2 Rodar o app

```sh
cd /workspaces/RustSound
cargo run -p rustsound-app
```

Requer os pacotes de sistema da seção 3.1 e um servidor gráfico (não há `DISPLAY` neste Codespace; a execução da janela egui não foi testada aqui).

### 4.3 yt-dlp (obrigatório para YouTube no desktop)

`bin/yt-dlp` existe neste ambiente (3 MB) mas **não é versionado**. Para baixar:

```sh
cd /workspaces/RustSound
scripts/fetch-ytdlp.sh
# ou aponte um binário já baixado:
export RUSTSOUND_YTDLP=$PWD/bin/yt-dlp
```

Teste ao vivo (ignorado por padrão, exige rede + yt-dlp):

```sh
RUSTSOUND_YTDLP=bin/yt-dlp cargo test -p rustsound-youtube --test live -- --ignored --nocapture
```

## 5. Testes de UI com egui_kittest

- Dependência: `egui_kittest = { version = "0.38", features = ["eframe"] }` em `crates/rustsound-ui/Cargo.toml` (dev-dependency).
- Testes: `crates/rustsound-ui/tests/search.rs`, `crates/rustsound-ui/tests/playback.rs` e o helper `crates/rustsound-ui/tests/support/mod.rs`.

```sh
cd /workspaces/RustSound
cargo test -p rustsound-ui
```

Verificado: passam sem `DISPLAY` (headless) neste Codespace. Para ver todos os testes com nome: `cargo test -p rustsound-ui -- --nocapture`.

## 6. Android (Flutter + núcleo Rust via flutter_rust_bridge)

Fluxo real: compilar o `.so` Rust para as ABIs Android → gerar bindings Dart (quando o contrato muda) → `flutter build apk`. **`flutter build apk` não compila o Rust**: os `jniLibs` são ignorados pelo Git e precisam ser gerados antes.

### 6.1 Toolchain

Já instalado aqui (seção 1). Para reproduzir em outra máquina:

```sh
# Android SDK
export ANDROID_HOME=$HOME/android-sdk
export ANDROID_SDK_ROOT=$ANDROID_HOME
mkdir -p "$ANDROID_HOME/cmdline-tools" && cd "$ANDROID_HOME/cmdline-tools"
# baixe commandlinetools-linux-*.zip do site do Android, extraia como "latest" e:
yes | sdkmanager --licenses
sdkmanager "platform-tools" "platforms;android-36" "build-tools;36.0.0" \
           "ndk;28.2.13676358" "cmake;3.22.1" "emulator" \
           "system-images;android-35;google_apis;x86_64"

# Rust para Android
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
cargo install flutter_rust_bridge_codegen --version 2.13.0

# Flutter stable: baixe em https://docs.flutter.dev/get-started/install
export PATH="$HOME/flutter/bin:$PATH"
flutter doctor
```

> Os comandos de instalação acima são a receita padrão reconstruída a partir do que está instalado; a instalação em si não foi repetida nesta rodada.

### 6.2 `local.properties`

`mobile/app/android/local.properties` é **ignorado pelo Git** (`mobile/.gitignore`). Conteúdo neste ambiente:

```properties
flutter.sdk=/tmp/opencode/flutter
sdk.dir=/tmp/opencode/android-sdk
```

O `settings.gradle.kts` falha com `flutter.sdk not set in local.properties` se o arquivo não existir. O `flutter build`/`flutter pub get` normalmente recria esse arquivo; se não, crie à mão com os caminhos da máquina.

### 6.3 Compilar o núcleo Rust (`.so`)

Do diretório raiz do repositório:

```sh
cd /workspaces/RustSound
export ANDROID_NDK_HOME=/tmp/opencode/android-sdk/ndk/28.2.13676358
mobile/build-rust-android.sh
```

O script faz (de `mobile/build-rust-android.sh`):

```sh
cargo ndk \
  -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o mobile/app/android/app/src/main/jniLibs \
  build -p rustsound-mobile --release
```

Verificado: existem `librustsound_mobile.so` em `jniLibs/{arm64-v8a,armeabi-v7a,x86_64}` e dentro do APK (`lib/<abi>/librustsound_mobile.so`, ~2,3–5,0 MB por ABI).

### 6.4 Gerar bindings (só quando `mobile/rustsound-mobile/src/api.rs` muda)

A configuração está em `mobile/flutter_rust_bridge.yaml`:

```yaml
rust_input: crate::api
rust_root: rustsound-mobile/
dart_output: app/lib/src/rust
```

Rodar a partir de `mobile/` (onde o yaml está):

```sh
cd /workspaces/RustSound/mobile
flutter_rust_bridge_codegen generate
```

Os arquivos gerados (`mobile/app/lib/src/rust/*`, `mobile/rustsound-mobile/src/frb_generated.rs`) são versionados. Não edite à mão.

### 6.5 Gerar o APK

```sh
cd /workspaces/RustSound/mobile/app
flutter pub get
flutter build apk --debug
# ou
flutter build apk --release
```

Saída: `mobile/app/build/app/outputs/flutter-apk/app-{debug,release}.apk` (e também `.../apk/{debug,release}/`). O `android/build.gradle.kts` redireciona o build do Gradle para `mobile/app/build`, no volume de 32 GB do workspace.

Estado verificado: `app-release.apk` existe (62 MB) e contém as três ABIs. O build não foi reexecutado nesta rodada.

### 6.6 Emulador / dispositivo

O AVD `RustSoundTest` (Pixel 7, Android 15/API 35, x86_64, 1,5 GB RAM) está rodando como `emulator-5554`. Parâmetros registrados em `emu-launch-params.txt`:

```sh
$ANDROID_HOME/emulator/emulator -avd RustSoundTest \
  -no-window -no-audio -no-snapshot -no-boot-anim \
  -gpu swiftshader_indirect \
  -dns-server 8.8.8.8
```

Criar o AVD (se não existir):

```sh
avdmanager create avd -n RustSoundTest \
  -k "system-images;android-35;google_apis;x86_64" -d pixel_7
```

Instalar e abrir:

```sh
adb devices
adb install -r mobile/app/build/app/outputs/flutter-apk/app-release.apk
adb shell am start -n dev.rustsound.rustsound_mobile/.MainActivity
# alternativa: flutter run -d emulator-5554
```

Verificado: o pacote `dev.rustsound.rustsound_mobile` está instalado e o processo estava rodando. O emulador foi iniciado com `-no-audio`, então reprodução de áudio não foi validada.

### 6.7 Testes e análise Flutter

```sh
cd /workspaces/RustSound/mobile/app
flutter test        # 2 widget tests passaram
flutter analyze     # 2 infos, 0 erros
```

`flutter analyze` aponta duas depreciações informativas: `package:flutter/material.dart` foi depreciado a favor de `package:material_ui/material_ui.dart` (`lib/main.dart:2`, `test/widget_test.dart:1`). Não quebram o build.

## 7. CI (GitHub Actions)

| Workflow | Gatilho | O que faz |
|---|---|---|
| `.github/workflows/ci.yml` | push em `main`, PR | matriz `ubuntu-latest` + `windows-latest`: toolchain stable com `rustfmt`/`clippy`, cache, deps de sistema no Linux, `cargo fmt --all --check` (só Linux), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| `.github/workflows/release-windows.yml` | tag `v*` ou dispatch | `windows-latest`: `cargo build --release -p rustsound-app`, empacota `RustSound.exe` + `yt-dlp.exe` + README/LICENSE em `RustSound-windows-x64.zip`, empacota `mobile/*` em `RustSound-mobile-source.zip` e publica o release |

Ponto importante: **nenhum workflow compila o Android nem gera APK**. O APK é produzido localmente (ou em outro runner com SDK/NDK). Se isso mudar, o job precisa de `sdkmanager`, NDK, `cargo-ndk`, targets e Flutter.

## 8. Usar tudo em um GitHub Codespaces

Este ambiente é um Codespace (Ubuntu 24.04, 4 vCPU, 15 GiB, volume de 32 GB para o repo e `/tmp` maior). Roteiro reproduzível:

```sh
# 1. Rust
. "$HOME/.cargo/env"

# 2. Pacotes de sistema do desktop
sudo apt-get update
sudo apt-get install -y libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libudev-dev

# 3. Flutter + Android SDK (prefira /tmp ou $HOME, não o volume do repo)
#    ver seção 6.1; neste ambiente: /tmp/opencode/flutter e /tmp/opencode/android-sdk

# 4. Exports
export ANDROID_HOME=/tmp/opencode/android-sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/28.2.13676358
export PATH="/tmp/opencode/flutter/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/emulator:$HOME/.cargo/bin:$PATH"

# 5. Desktop
cd /workspaces/RustSound && cargo test --workspace

# 6. Android
mobile/build-rust-android.sh
cd mobile/app && flutter pub get && flutter build apk --release
```

Notas de Codespaces:

- `local.properties` é por máquina e não é versionado: recrie após rebuild.
- `/tmp/opencode` é efêmero; SDK/Flutter/emulador precisam ser reinstalados após rebuild.
- O emulador precisa de KVM (`/dev/kvm` existe aqui) e pode rodar headless com `-no-window`.
- Segredos (`GITHUB_TOKEN` para o MCP do GitHub) vão em Codespaces secrets, nunca no repositório.
- Para CI/release, use os workflows da seção 7; eles não cobrem Android.

## 9. Problemas comuns

### DNS do emulador

Sintoma: o emulador do Android não resolve nomes (busca InnerTube falha com erro de rede) mesmo com internet no host. Neste ambiente o emulador foi iniciado com `-dns-server 8.8.8.8` (verificado nos parâmetros de launch). Alternativas usuais (não verificadas nesta rodada): desligar o DNS privado dentro do emulador (`adb shell settings put global private_dns_mode off`) ou reiniciar o emulador com outro `-dns-server`.

### Espaço em disco

Sintoma: `No space left on device` no Gradle/`cargo`/`flutter build`. O volume do workspace tem 32 GB e, após builds, ficou com **2,9 GB livres**; `target/` sozinho ocupa 5,9 GB. Soluções:

- `export CARGO_TARGET_DIR=/tmp/opencode/target-<agente>` para builds Rust;
- apagar `mobile/app/build` (1 GB) e rodar `flutter clean` quando necessário;
- `cargo clean` é caro (recompila tudo);
- não rode dois `cargo` no mesmo `target/`.

### Java / Gradle

Sintomas: `Unsupported class file major version`, OOM do daemon ou falha de AGP.

- Versões deste projeto: wrapper Gradle **9.5.0**, AGP **9.3.1**, Kotlin **2.4.20**; JDK 17 é o mínimo do Android, e **Java 25 funcionou** aqui.
- `mobile/app/android/gradle.properties` define `org.gradle.jvmargs=-Xmx8G -XX:MaxMetaspaceSize=4G`. Em máquina com 15 GiB (e emulador usando 1,5 GB), reduza o `-Xmx` se houver OOM.
- Use o wrapper (`./gradlew`), não o Gradle do sistema (9.8.2 aqui), para manter a versão do projeto.
- Se `flutter.sdk not set in local.properties` aparecer, recrie o arquivo (seção 6.2).

### yt-dlp ausente

Sintoma: busca/reprodução no desktop falham com erro de gateway; o teste live fica ignorado.

```sh
cd /workspaces/RustSound
scripts/fetch-ytdlp.sh            # Linux
# Windows: powershell -ExecutionPolicy Bypass -File scripts\fetch-ytdlp.ps1
export RUSTSOUND_YTDLP=$PWD/bin/yt-dlp
```

`bin/yt-dlp` não é versionado; cada clone precisa baixar de novo.

### `.so` ausente no APK / `UnsatisfiedLinkError`

Rode `mobile/build-rust-android.sh` antes de `flutter build apk`. `jniLibs/` é ignorado pelo Git; um clone limpo não os tem.

### `cargo`/`flutter`/`adb` “não encontrados”

Neste Codespace eles não estão no `PATH` padrão. Use os exports da seção 2.

### NDK não encontrado pelo cargo-ndk

Defina `ANDROID_NDK_HOME` (o script exige explicitamente) ou `ANDROID_NDK_ROOT`. O NDK instalado é `28.2.13676358`.

## 10. O que NÃO foi verificado neste ambiente

- Execução dos workflows do GitHub Actions (CI e release) nesta rodada.
- Build Windows (`release-windows.yml`) e o `.exe`/ZIP de release.
- Instalação em **dispositivo Android real**; só emulador x86_64.
- Assinatura de release com keystore real: o APK é **debug-signed**.
- Reprodução de áudio no emulador (iniciado com `-no-audio`) e em dispositivo.
- Teste ao vivo do YouTube (marcado `#[ignore]`; exige rede + yt-dlp).
- Conformidade de páginas de 16 KB / Play Store do APK.
- Janela egui do desktop (sem `DISPLAY` neste Codespace).
- Build Flutter para web/Linux desktop (`flutter doctor` acusa Chrome e `ninja`/GTK ausentes).
- Números de performance: nenhum benchmark foi medido.
- Rebuild completo do APK nesta rodada; o artefato existente foi inspecionado, não regerado.

## 11. Dívidas de documentação encontradas

1. `mobile/README.md` diz “Nenhum APK foi gerado” e “este ambiente não tem Android SDK/NDK nem Flutter SDK”. Hoje há APK release, SDK/NDK/Flutter instalados, emulador rodando e o app instalado. Precisa de atualização (ou de uma nota indicando que descreve o estado do início do port).
2. `mobile/docs/01-arquitetura.md` também registra o ambiente sem SDK/NDK/Flutter (seção 6, nota de rodapé). O corpo técnico continua válido; o retrato do ambiente envelheceu.
3. O `README.md` raiz não menciona o app Android nem os comandos de build mobile; o caminho está em `mobile/README.md` + este handoff.

## 12. Referências rápidas de arquivos

- Workspace e MSRV: `Cargo.toml` (`rust-version = "1.89"`, edition 2024)
- Toolchain: `rust-toolchain.toml` (`stable`, `rustfmt`, `clippy`)
- Testes de UI: `crates/rustsound-ui/tests/`
- App mobile: `mobile/app/` (Flutter), `mobile/rustsound-mobile/` (crate Rust)
- Build Rust Android: `mobile/build-rust-android.sh`
- Codegen: `mobile/flutter_rust_bridge.yaml`
- Gradle: `mobile/app/android/`
- CI/release: `.github/workflows/`
