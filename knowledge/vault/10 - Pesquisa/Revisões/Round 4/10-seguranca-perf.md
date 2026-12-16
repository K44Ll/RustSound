---
type: revisao-agente
agente: "10 - Segurança e Performance"
rodada: 4
data: 2026-12-16
status: aberta
tags: [rustsound, revisao]
---
# Revisão 10 (Rodada 4) — Segurança e Performance (somente leitura)

Escopo: port Android (`mobile/`), `Cargo.toml`, `Cargo.lock`, workflows e o estado atual de `crates/`. Itens abertos de R1–R3 não são repetidos; o R3-S-02 é reavaliado porque a Rodada 3 o marcou corrigido.

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R4-S-01 | **Alta** | `mobile/app/android/app/src/main/AndroidManifest.xml:1-5` | O APK de release não pede `INTERNET`: a busca do núcleo Rust (ureq) falha em release; só debug/profile funcionam. | O manifesto principal não tem `<uses-permission>`; o manifesto mesclado de release gerado localmente (`mobile/app/build/app/intermediates/merged_manifests/release/.../AndroidManifest.xml:25-31`) só traz `ACCESS_NETWORK_STATE` (do plugin) e a permissão interna de receivers; `src/debug/AndroidManifest.xml:4` e `src/profile/AndroidManifest.xml:4` são os únicos que declaram `INTERNET`. | Declarar `android.permission.INTERNET` no manifesto principal (é requisito de qualquer socket, inclusive nativo). |
| R4-S-02 | **Média** | `mobile/.gitignore:19`, `mobile/app/android/app/src/main/jniLibs/{arm64-v8a,armeabi-v7a,x86_64}/librustsound_mobile.so` | 13,8 MB de binários nativos estão versionados apesar da regra que os declara saída de build. A regra está ineficaz porque repete o prefixo `mobile/` dentro do próprio `mobile/` (resolve para `mobile/mobile/...`), então `git ls-files` rastreia os três `.so` (commits `3c1c81a`, `1f1b7a7`). Sem checksum/proveniência, um APK pode empacotar binário velho ou adulterado, e `release-windows.yml:34` os envia no zip "source". | `git ls-files mobile \| grep '\.so$'` lista os três; `.gitignore` com caminho duplicado; nenhuma tarefa Gradle verifica que o `.so` corresponde ao fonte Rust. | Corrigir a regra para `app/android/app/src/main/jniLibs/`, `git rm --cached` dos `.so` e construí-los no build/CI (`build-rust-android.sh`) com verificação. |
| R4-S-03 | **Média** | `mobile/app/android/app/build.gradle.kts:32-38` | O APK de release é assinado com a chave de debug. A chave de debug é universal e conhecida, então qualquer um pode assinar uma atualização/substituto do app; não é distribuível. | `signingConfig = signingConfigs.getByName("debug")` no `buildTypes.release`; `apksigner verify --print-certs` do APK local mostra `CN=Android Debug, O=Android, C=US`. | Gerar keystore de release (segredo de CI) e assinar só no pipeline; nunca publicar APK assinado com debug. |
| R4-S-04 | **Baixa** | `.github/workflows/ci.yml:12-38`, `mobile/app/android/gradle/wrapper/gradle-wrapper.properties:5`, `mobile/app/android/gradle.properties:1` | Nenhum CI cobre o mobile: `flutter analyze`, `flutter test` e o build do APK não rodam em lugar nenhum, então dependências Dart e o empacotamento nativo saem sem verificação. A distribuição do Gradle 9.5.0 (`-all.zip`) é baixada sem `distributionSha256Sum`, e o Gradle é configurado com `-Xmx8G`/4G de metaspace, que pode estourar runners menores. | `ci.yml` só tem matriz ubuntu/windows com `cargo fmt/clippy/test`; nenhum workflow referencia `mobile/`; o wrapper não fixa checksum; `gradle.properties` aloca 8G de heap. | Adicionar job mobile (analyze/test/`flutter build apk --debug`, clippy do crate `rustsound-mobile`), fixar o sha256 da distribuição e reduzir o heap. |
| R4-S-05 | **Média** | `crates/rustsound-youtube/src/ytdlp.rs:84-94`, `:105-113`, `:118-120` | A correção de deadline do R3-S-02 fechou o `join`, mas não o limite de memória: as threads leitoras ainda fazem `read_to_end` sem `take`, e no timeout são destacadas (o filho é morto, netos não), acumulando buffers ilimitados até o pipe fechar. No sucesso, o `recv_timeout` de 1 s descarta a saída silenciosamente, e a busca passa a reportar "JSON inválido" em vez de timeout. | `let mut buffer = Vec::new(); pipe.read_to_end(&mut buffer);`; `return Err(...)` em `:105-113` antes de qualquer join; `stdout_rx.recv_timeout(drain_deadline).unwrap_or_default()`. | Ler com `Read::take(MAX_OUTPUT)`, matar a árvore de processos (job object/grupo) no timeout e distinguir dreno expirado de saída vazia. |
| R4-S-06 | **Baixa** | `mobile/app/pubspec.yaml:33`, `:37` | Dependências diretas sem uso ampliam a superfície de supply chain sem benefício. `material_ui` (resolve 1.14.0) e `cupertino_icons` não são importados em `lib/` nem em `test/`. | `grep -rn "material_ui\|cupertino_icons" mobile/app/lib mobile/app/test` não retorna nada; ambos seguem como `direct main` no lock. | Remover as duas dependências (e regenerar o lock) até que sejam usadas. |

## Verificações que passaram

- Licenças das novas dependências Rust do mobile: `flutter_rust_bridge`/`_macros` MIT, `dart-sys` MIT/Apache-2.0, `allo-isolate` Apache-2.0; sem copyleft forte. `flutter_rust_bridge` está fixado em 2.13.0 no `Cargo.toml` e no `pubspec.yaml`, e o código gerado declara a mesma versão.
- `limit` vindo do Dart é convertido e depois limitado a `1..=50` em `innertube.rs:81`, então não há alocação guiada pelo chamador; a busca FFI é `Future` no Dart (executa no pool do frb, não bloqueia a UI).
- O `Cargo.lock` continua sem fontes git/path externas além dos crates do workspace.

## Observação de método

Nenhum build foi executado nesta rodada. A auditoria de licenças ficou parcial: `cargo metadata --offline` falha no lock atual porque `console_error_panic_hook 0.1.7` não está em cache local (a mesma limitação que mantém S-03/RUSTSEC aberto). A verificação de assinatura foi feita com `apksigner` do SDK local sobre o APK já compilado.
