# Pesquisa: getsentry/sentry-for-ai

- **URL**: https://github.com/getsentry/sentry-for-ai
- **Licença**: MIT (LICENSE do repositório, Copyright 2025 Sentry). O frontmatter de cada skill declara `license: Apache-2.0`; o pacote instalador npm (`packages/installer`) é MIT. Todas permissivas.
- **Commit pesquisado**: `0fb614728124f527c52f9e0e7ecbb93a6c1c6d3b` (2026-12-18 10:33:40 -0600) — repositório ativo.
- **Tipo**: repositório-fonte de skills. Não é instalável diretamente: os builds em `src/plugins/<agente>/build.sh` geram plugins por agente (Agent Plugins, Antigravity, Claude Code, Copilot, Cursor, Codex, Grok), publicados em repos de distribuição separados. Também servido em https://skills.sentry.dev e via `skills.sh`.
- **Clone local**: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\getsentry-sentry-for-ai` (391 arquivos).

## Estrutura

```
src/skills/            # 8 skills ativas (fonte da verdade)
src/references/        # biblioteca compartilhada: 92 arquivos, ~3.166 linhas
  concepts/            # 15 arquivos (errors, tracing, logging, metrics, profiling, replay, feedback, crons, uptime, releases, ai-monitoring, ...)
  debug-artifacts/     # 8 arquivos (index, matching, javascript, apple, android, dotnet, flutter, react-native)
  semantics/           # 58 arquivos de convenções semânticas de atributos
  releases/            # 5 arquivos (index, tagging, ci-pipeline, suspect-commits, troubleshooting)
  + 6 arquivos raiz: sdk-docs.md, first-error-setup.md, new-project.md, setup-verification.md, search-query-language.md, auth-token.md
src/plugins/<agente>/  # manifests + build.sh por agente
skills-legacy/         # 26 skills congeladas, EXCLUÍDAS do build
packages/installer/    # CLI npm @sentry/agent-plugin (instalador; não é skill)
scripts/               # build/lint/hydrate (não são recursos de runtime)
assets/                # apenas logos SVG
```

Não existe `templates/` neste repo. Cada skill é um diretório com `SKILL.md`; referências compartilhadas são hidratadas no build a partir de um `references.yml` (globs), tornando cada skill distribuída autocontida.

## Skills ativas (src/skills)

| Nome | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| sentry-get-started | `src/skills/sentry-get-started/` | Ponto de entrada guiado: orienta sobre o setup atual e, para projeto novo, roda o setup ponta a ponta (provisiona projeto, instala SDK com defaults sensatos, confirma telemetria real). Roteia para as demais skills. | SKILL.md + `references.yml` (hidrata sdk-docs, debug-artifacts/*, auth-token, concepts/*, search-query-language, first-error-setup, new-project, releases/*, setup-verification) |
| sentry-instrument | `src/skills/sentry-instrument/` | Instrumenta app com Sentry: detecta plataforma, instala/inicializa SDK e conecta qualquer sinal (errors, tracing, logging, metrics, profiling, replay, feedback, crons, uptime, AI/LLM monitoring). | SKILL.md + `references.yml` (o maior: inclui semantics/*, 58 arquivos, além de todo o resto) |
| sentry-debug-issue | `src/skills/sentry-debug-issue/` | Depura e corrige uma issue do Sentry: localiza, puxa contexto completo (stack trace, breadcrumbs, trace, logs), opcionalmente Seer root-cause/autofix, aplica correção e resolve via commit/PR `Fixes PROJETO-12A`. | SKILL.md + `references.yml` (search-query-language + concepts/*) |
| sentry-fix-stack-traces | `src/skills/sentry-fix-stack-traces/` | Torna stack traces legíveis: source maps (JS/TS) ou debug files (dSYM, ProGuard/R8, NDK, Dart, PDBs). Para frames minificados, endereços hex, "unknown". | SKILL.md + `references.yml` (debug-artifacts/*, auth-token, sdk-docs, concepts/*, search-query-language, setup-verification) |
| sentry-setup-releases | `src/skills/sentry-setup-releases/` | Configura releases e deploy tracking: tag de versão/ambiente, criação da release em CI com commits, suspect commits e code mappings. Diagnóstico de falhas silenciosas. | SKILL.md + `references.yml` (releases/*, auth-token, sdk-docs, debug-artifacts/*, concepts/*, search-query-language, setup-verification) |
| sentry-create-alert | `src/skills/sentry-create-alert/` | Cria alertas via API do workflow engine (beta): email, Slack, PagerDuty, Discord, Teams, Opsgenie, Jira, GitHub. | SKILL.md apenas; requer `curl`, `python3` e token de org com `alerts:write` |
| sentry-otel-exporter-setup | `src/skills/sentry-otel-exporter-setup/` | Configura OTel Collector com Sentry Exporter (roteamento multi-projeto, auto-criação de projetos, pipelines traces/logs). | SKILL.md apenas; requer `otelcol-contrib >= 0.145.0` (binário ou Docker), WebFetch, manipulação de `.env` |
| sentry-snapshots-cocoa | `src/skills/sentry-snapshots-cocoa/` | Setup completo de Sentry Snapshots para Apple/Cocoa (SnapshotPreviews, swift-snapshot-testing, GitHub Actions simples/fanout). | SKILL.md + 6 referências próprias (`wizard-setup`, `snapshot-previews`, `snapshots`, `github-actions-simple`, `github-actions-fanout`, `github-actions-swift-snapshot-testing`); exige macOS/Xcode |

## Skills legacy (`skills-legacy/`, 26 diretórios)

Congeladas e excluídas do build. Carregam campos de frontmatter aposentados (`category`, `parent`, `role`, `disable-model-invocation`) que o AGENTS.md atual rejeita. São majoritariamente por SDK/plataforma:

`sentry-android-sdk`, `sentry-browser-sdk`, `sentry-cloudflare-sdk`, `sentry-cocoa-sdk`, `sentry-dotnet-sdk`, `sentry-elixir-sdk`, `sentry-flutter-sdk`, `sentry-go-sdk`, `sentry-nestjs-sdk`, `sentry-nextjs-sdk`, `sentry-node-sdk`, `sentry-php-sdk`, `sentry-python-sdk`, `sentry-react-native-sdk`, `sentry-react-router-framework-sdk`, `sentry-react-sdk`, `sentry-ruby-sdk`, `sentry-svelte-sdk`, `sentry-tanstack-start-sdk`, `sentry-sdk-setup` (router), `sentry-sdk-skill-creator`, `sentry-sdk-upgrade`, `sentry-setup-ai-monitoring`, `sentry-fix-issues`, `sentry-instrument-logging`, `sentry-instrumentation-guide`.

Foram substituídas por `sentry-instrument` + `src/references/` (conceitos, semânticas, sdk-docs). A única legacy com `allowed-tools` (Read, Grep, Glob) é `sentry-instrumentation-guide`.

## Dependências

- **Sentry MCP server** (`https://mcp.sentry.dev/mcp`, HTTP) — pré-requisito das skills de setup/debug/fix/releases. Ferramentas citadas: `find_organizations`, `whoami`, `find_projects`, `search_issues`, `search_events`, `get_sentry_resource`, `update_issue`, `analyze_issue_with_seer`, `create_uptime_monitor`, `get_release_details`, `find_releases`, e o padrão catálogo `search_sentry_tools` / `execute_sentry_tool`.
- **Sentry auth token** (org token) para upload de artefatos/releases; variáveis `SENTRY_AUTH_TOKEN`, `SENTRY_ORG`, `SENTRY_PROJECT`.
- **GitHub CLI (`gh`)** — o README e o AGENTS.md exigem para fluxos de PR, mas o texto das 8 skills ativas não invoca `gh`; é requisito de skills/rotinas antigas.
- **curl + python3** (sentry-create-alert), **otelcol-contrib >= 0.145.0 ou Docker** (otel), **Node >= 22.13** (apenas o instalador), **pnpm@11** (apenas tooling do repo), **macOS/Xcode** (snapshots-cocoa).
- Build de distribuição: `bash`, `rsync`, `uv` (hidratação via `scripts/hydrate-references.py`), `python3`.

## Compatibilidade com OpenCode

| Recurso usado pelas skills | Onde aparece | Situação no OpenCode |
| --- | --- | --- |
| Ferramentas MCP Sentry | 5 das 8 skills | Funciona se o servidor MCP Sentry estiver configurado (`opencode.json`). Os nomes vêm do servidor, então o padrão catálogo `search_sentry_tools`/`execute_sentry_tool` é do MCP, não do agente. Verificar exposição das ferramentas na sessão. |
| `AskUserQuestion` | `sentry-get-started` (citado como "e.g.", genérico) | OpenCode não tem essa ferramenta; reescrever como pergunta em texto. Única menção a ferramenta exclusiva de harness. |
| `WebFetch` | `sentry-otel-exporter-setup` | Equivalente direto: `webfetch`. |
| `Bash`/shell POSIX | otel, create-alert, snapshots | `shell` existe, mas no Windows é PowerShell: heredocs, `set -a && source`, `find | xargs`, `uname`, `chmod`, `tar`, `docker -v` etc. precisam de adaptação. |
| Read/Write/Edit/Grep/Glob | todas | Equivalência nativa (`read`, `write`, `edit`, `grep`, `glob`). |
| Subagents/Task, TodoWrite, hooks | nenhuma | Não são usados; nada a adaptar. |
| Slash commands | apenas packaging Antigravity (`/sentry-get-started`) | OpenCode usa a skill tool nativa; não é necessário. |
| `disable-model-invocation` | só nas legacy | Não se aplica: no OpenCode as skills são carregadas sob demanda pela skill tool. |
| Frontmatter | `name`, `description`, `license` | OpenCode exige `name`/`description`; `license` é metadado extra e deve ser verificado na instalação. |

Ponto crítico de instalação: as skills em `src/skills/` são **fontes incompletas** (o `references/` só existe após hidratação). Para instalar no OpenCode, é preciso hidratar antes (rodar um `build.sh` num ambiente bash com rsync+uv, ou copiar manualmente os arquivos listados em cada `references.yml` a partir de `src/references/`). Copiar `src/skills/` cru deixa links quebrados.

## Redundâncias

- `sentry-get-started` e `sentry-instrument` compartilham o fluxo de first-error (o get-started delega ao instrument).
- `sentry-instrument`, `sentry-fix-stack-traces` e `sentry-setup-releases` hidratam o mesmo `debug-artifacts/*`, `concepts/*` e `auth-token.md`; há sobreposição de conteúdo entre elas por design (a diferença é o ponto de entrada).
- `sentry-snapshots-cocoa` sobrepõe-se parcialmente à legacy `sentry-cocoa-sdk` (só no tema Apple).
- `skills-legacy/` inteiro é redundante com as 8 ativas + biblioteca de referências.
- Drift no README: ele cita `src/references/sdks/<platform>/`, diretório que não existe mais na árvore atual (substituído por `sdk-docs.md`, que mapeia para docs.sentry.io).

## Recomendação por skill

| Skill | Recomendação | Motivo |
| --- | --- | --- |
| sentry-instrument | **Instalar** (adaptação mínima) | Núcleo da biblioteca; cobre todos os SDKs via docs; só depende de MCP + fetch. Grande volume de referências (hidratar). |
| sentry-debug-issue | **Instalar** | Fluxo de depuração completo e genérico; MCP necessário; sem ferramentas exclusivas. |
| sentry-fix-stack-traces | **Instalar** | Diagnóstico de source maps/debug files é valioso e independente de harness; requer MCP para ler eventos. |
| sentry-setup-releases | **Instalar** | Útil quando o projeto usa releases; requer MCP e acesso ao CI. |
| sentry-get-started | **Adaptar** | Roteador útil, mas: trocar `AskUserQuestion` por pergunta em texto; ignorar o bloco "Onboarding UI progress" (só faz sentido no onboarding web da Sentry via `onboarding_status_update`); depende do MCP. |
| sentry-create-alert | **Adaptar** | Conteúdo é bom (payload da API), mas os comandos são bash+curl+python3; portar para PowerShell/`Invoke-RestMethod` e `python` no Windows. Exige token com `alerts:write`. |
| sentry-otel-exporter-setup | **Adaptar** | `WebFetch` → `webfetch` ok; o resto é fortemente Linux/bash/Docker (`uname`, `tar`, `chmod`, `source .env`, paths POSIX). Portar comandos antes de usar; é a skill mais longa e mais dependente de shell. |
| sentry-snapshots-cocoa | **Descartar** neste ambiente | Exclusiva de macOS/Xcode (`find`/`xcodebuild`/simuladores/brew). Só faz sentido em projeto Apple com macOS. |
| skills-legacy (26) | **Descartar** | Congeladas, excluídas do build, frontmatter aposentado, supersedidas pelas 8 ativas + biblioteca de referências. |

**Resumo**: o repo é uma boa fonte para 5–7 skills do OpenCode após hidratação. O único acoplamento real a outro agente é `AskUserQuestion` (1 menção) e `WebFetch` (1 menção, com equivalente). O risco prático maior é a dependência do Sentry MCP server e os comandos POSIX em ambiente Windows.
