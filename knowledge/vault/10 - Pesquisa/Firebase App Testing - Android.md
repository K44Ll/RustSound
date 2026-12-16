---
type: processo
status: removido-do-repositorio
updated: 2026-12-16
tags: [rustsound, mobile, android, firebase, testes]
---
# Firebase App Testing - Android

## Verificado em 2026-12-16
- APK assinado com **debug keystore**: `CN=Android Debug`, SHA-256 `25accf19a603b618c242ef45681d275bb8bb26ec121d51e9efe3d864e8015c10`.
- `firebase-tools` 15.40.0 instalado; `firebase apptesting:execute --help` funciona e expõe `--app`, `--test-dir`, `--test-devices`, `--test-devices-file`, `--test-username/password`, `--test-non-blocking`, `--results-bucket`.
- **Não existe** projeto Firebase configurado: sem `google-services.json`, `.firebaserc`, `firebase.json`, `GOOGLE_APPLICATION_CREDENTIALS`, `FIREBASE_TOKEN` ou `gcloud`.

## Preparado no repositório
- `mobile/firebase/tests/rustsound.yaml`: testes naturais de `startup`, `search`, `playback`, `navigation` e `background`.
- `mobile/firebase/README.md`: pré-requisitos, comando e cobertura.

## Bloqueio (precisa do usuário)
1. Projeto Firebase + App Distribution + preview do App Testing agent.
2. App Android registrado com package `dev.rustsound.rustsound_mobile` e App ID.
3. Autenticação (`firebase login` interativo ou service account via ambiente).
4. Lista de dispositivos válidos (`gcloud firebase test android models list`).

## Limites conhecidos
- `audio_service` não integrado: o teste de background só verifica sobrevivência, não áudio contínuo.
- O APK é debug-signed (fase alpha).
- Nenhum teste foi executado; nenhum resultado de dispositivo existe.

## Links
- [[Port Android - Estado 2026-12-16]]
- [[Port Android - Planejamento]]
