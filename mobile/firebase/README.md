# Firebase App Testing (Android)

Status em 2026-12-16: **não executado**. O ambiente não tem projeto Firebase, credenciais nem `--app` id; a CLI foi instalada (firebase-tools 15.40.0) e o comando `apptesting:execute` foi verificado.

## Pré-requisitos (fornecidos pelo usuário)

1. Projeto Firebase com **App Distribution** habilitado.
2. App Android registrado com o package exato `dev.rustsound.rustsound_mobile` (case-sensitive) e o **App ID** (`1:...:android:...`).
3. Opt-in no preview do **App Testing agent** no console do Firebase.
4. Autenticação:
   - `firebase login` (interativo), ou
   - service account em `GOOGLE_APPLICATION_CREDENTIALS` (nunca versionar o JSON).
5. `gcloud` para listar modelos de dispositivo (`gcloud firebase test android models list`).

## Assinatura

O APK atual é assinado com a **debug keystore** (`CN=Android Debug`, SHA-256 `25accf19...8015c10`). Isso está correto para a fase alpha e é aceito pelo App Distribution. Não criar keystore de release sem decisão explícita.

## Executar

```sh
firebase apptesting:execute \
  --app=<APP_ID> \
  --test-dir=mobile/firebase/tests \
  --test-devices="model=<modelo>,version=<api>,locale=pt-BR,orientation=portrait" \
  mobile/app/build/app/outputs/flutter-apk/app-release.apk
```

Não coloque o App ID, tokens ou credenciais neste repositório; passe-os por argumento/ambiente na máquina de execução.

## Cobertura da suíte (`tests/rustsound.yaml`)

| Teste | O que verifica | Dependência |
|---|---|---|
| `startup` | Abre e mostra a tela inicial com campo de busca e transporte | APK |
| `search` | Busca real retorna lista **ou** erro explícito; nunca fica preso em "Pesquisando…" | rede |
| `playback` | Seleciona faixa, toca/pausa, não trava | `resolveStream` + rede |
| `navigation` | Cria playlist, seleciona e volta à busca | APK |
| `background` | Sobrevive a ir para segundo plano e voltar | APK |

## O que não é validado

- **Áudio em segundo plano contínuo**: `audio_service` ainda não está integrado; o teste `background` verifica apenas que o app não cai.
- **Reprodução YouTube**: depende de `resolveStream` retornar URL tocável em dispositivo com rede.
- **Qualidade visual**: o agente usa a árvore de acessibilidade; não substitui inspeção visual.
