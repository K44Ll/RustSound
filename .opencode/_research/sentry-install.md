# Instalação: getsentry/sentry-for-ai

- **Fonte**: clone local em `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\getsentry-sentry-for-ai`, commit `0fb614728124f527c52f9e0e7ecbb93a6c1c6d3b` (mesmo commit da pesquisa).
- **Destino**: `D:\projects\NorteEco\.opencode\skills`
- **Staging**: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\sentry-hydrated`
- **Data**: 2026-12-21

## Hidratação (método)

O `src/skills` do clone é incompleto por design: cada skill declara suas referências compartilhadas em `references.yml`, e o build as copia de `src/references/` com `scripts/hydrate-references.py` (via `uv run`, dependências `pyyaml` + `braceexpand`).

O que foi feito:

1. Copiei `src/skills/*` para o staging (8 skills).
2. **Não** executei o script do repo via `uv`, porque `braceexpand` não está instalado e o `uv` buscaria a dependência na rede. Em vez disso, escrevi um script local no staging (`_hydrate.py`) replicando o comportamento documentado do hidratador: expansão de grupos `{a,b}`, glob contra a biblioteca (`*`, `**`) e cópia de cada arquivo para `<skill>/references/<caminho-relativo>`. Usei o PyYAML já disponível (6.0.3, Python 3.14.6).
3. Removi o `references.yml` de cada skill de saída, como o build faz (é artefato de build).

Resultado (sem nenhum aviso de padrão sem correspondência):

| Skill | Referências hidratadas |
| --- | --- |
| sentry-debug-issue | 16 |
| sentry-fix-stack-traces | 27 |
| sentry-get-started | 34 |
| sentry-instrument | 92 (biblioteca inteira) |
| sentry-setup-releases | 32 |

- `sentry-create-alert`, `sentry-otel-exporter-setup` e `sentry-snapshots-cocoa` não têm `references.yml` (a última já traz suas 6 referências próprias); nada a hidratar.
- **Referências faltantes: nenhuma.** Todos os padrões dos 5 manifestos encontraram correspondência em `src/references/`.
- **Validação de links**: rodei `scripts/validate-skill-links.py` do próprio repo (só stdlib, somente leitura) contra o staging, com a biblioteca de referências para diagnóstico: `8 skills verificadas, 0 erros`. Ou seja, cada link relativo resolve dentro da própria skill.

## Adaptações aplicadas (mínimas)

| Skill | Adaptação |
| --- | --- |
| sentry-get-started | `AskUserQuestion` → ferramenta `question`. |
| sentry-otel-exporter-setup | `WebFetch` → `webfetch`; nota curta PowerShell para detecção de plataforma/`tar`/`chmod`/`which`/`rm` e para carregar `.env` (`source` não existe; `$(pwd)` → `$PWD`). |
| sentry-create-alert | Nota curta PowerShell: `curl` é alias de `Invoke-WebRequest` (usar `curl.exe` ou `Invoke-RestMethod`) e `python3` → `python`. |
| sentry-snapshots-cocoa | Nota curta: comandos de detecção são POSIX/macOS; no Windows usar `Get-ChildItem`/`Select-String`; o setup continua exigindo macOS/Xcode. |

Nenhuma outra ferramenta exclusiva de harness foi encontrada nos 8 arquivos (as demais usam Read/Write/Edit/Grep/Glob/shell, com equivalentes nativos no OpenCode).

## Instaladas (8)

Todas novas no destino (não havia nenhuma skill `sentry-*`; nada foi sobrescrito):

- `sentry-get-started` (35 arquivos)
- `sentry-instrument` (93)
- `sentry-debug-issue` (17)
- `sentry-fix-stack-traces` (28)
- `sentry-setup-releases` (33)
- `sentry-create-alert` (1)
- `sentry-otel-exporter-setup` (1)
- `sentry-snapshots-cocoa` (7)

## Puladas

- Nenhuma das 8 (todas foram instaladas).
- As **26 skills legacy** de `skills-legacy/` **não** foram instaladas, conforme instrução (congeladas, excluídas do build, frontmatter aposentado).

## Licenças

- Os `SKILL.md` mantêm o frontmatter original `license: Apache-2.0`; nenhum arquivo LICENSE/NOTICE existe dentro dos diretórios de skill (o build do repo copia o LICENSE MIT do repositório apenas para a raiz do plugin, não para cada skill), então nada foi removido.

## Dependência do Sentry MCP

5 das 8 skills (get-started, instrument, debug-issue, fix-stack-traces, setup-releases) dependem do **Sentry MCP server** conectado e autenticado para provisionar projetos, ler eventos/issues e verificar telemetria. O repo declara `https://mcp.sentry.dev/mcp` (HTTP) em `mcp.json`. Esse servidor **não** foi configurado nesta instalação: sem ele, as skills ainda carregam, mas os fluxos que dependem de MCP não funcionam. `sentry-create-alert` usa a API REST com token de org, `sentry-otel-exporter-setup` usa o otelcol-contrib, e `sentry-snapshots-cocoa` usa o Sentry Wizard/Xcode.
