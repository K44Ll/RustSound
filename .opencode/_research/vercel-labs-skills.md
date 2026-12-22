# Pesquisa: vercel-labs/skills

## Identificação

| Campo | Valor |
| --- | --- |
| URL | https://github.com/vercel-labs/skills |
| Licença | MIT (`LICENSE`, "Copyright (c) 2026 Vercel, Inc.") |
| Commit analisado | `fbf1a44bbc4ba991ba6efdba08580f82dbbb8c75` |
| Data do commit | 2026-12-21 03:04:27 +0000 (UTC) — repositório ativo, commit do próprio dia da pesquisa |
| Pacote npm | `skills` v1.12.1 (bins `skills` e `add-skill`) |
| Node exigido | `>=22.20.0` |
| Gerenciador | `pnpm@12.28.0` (apenas desenvolvimento) |
| Sites relacionados | https://skills.sh (diretório), https://agentskills.io (especificação Agent Skills) |
| Clone local | `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\vercel-labs-skills` (clone raso) |

## Natureza do repositório

**Este repositório não é uma biblioteca de Agent Skills.** Ele é o CLI `skills` (o "gerenciador de pacotes" do ecossistema aberto de Agent Skills): descobre, instala, atualiza, sincroniza e remove skills em diretórios de dezenas de agentes de código. O próprio README define: "CLI for the open agent skills ecosystem. Discover reusable agent instructions at skills.sh".

O repositório contém apenas **três SKILL.md distintos** (cinco arquivos, por haver espelhos):

1. `find-skills` — a única skill pública, em `skills/find-skills/SKILL.md`;
2. `pr-labeling` e `triage` — skills internas de automação de PR, em `.automations/`, com cópias espelhadas em `.vc/automations/workflows/`.

Não há `references/`, `scripts/`, `templates/` ou `assets/` citados por nenhuma dessas skills. A pasta `scripts/` do repositório contém apenas ferramentas de manutenção do próprio projeto (`validate-agents.ts`, `sync-agents.ts`, `generate-licenses.ts`, `execute-tests.ts`, `type-check.ts`), não recursos de skills.

## Inventário de skills

| Nome | Caminho | Descrição (frontmatter) | Recursos auxiliares |
| --- | --- | --- | --- |
| `find-skills` | `skills/find-skills/SKILL.md` (5.904 bytes) | "Helps users discover and install agent skills. Use when the user asks to find or install a skill, or asks whether one exists for a task. Skip ordinary how-to questions that need no new capability." | Somente o `SKILL.md`. Não tem references/scripts/templates/assets. Depende do CLI `npx skills`, de shell e de acesso à rede (skills.sh). |
| `pr-labeling` | `.automations/pr-labeling/skills/pr-labeling/SKILL.md` | "Classify a skills CLI pull request from its description and patch, while respecting existing labels." | Nenhum. Depende das ferramentas de automação Factory: `read_pull_request`, `add_label`. |
| `triage` | `.automations/triage/skills/triage/SKILL.md` | "Identify focused, evidence-backed skills CLI bug fixes worth quuu's attention." | Nenhum. Depende de `read_pull_request`, `add_label`, `comment`, `search_repository_issues`, `read_issue`, `list_workflow_runs`, `list_run_jobs`, `read_job_log`. |
| `find-skills` (origem) | `skills/find-skills/SKILL.md` | É a skill "find-skills" referenciada de forma ambígua como "Skill-finder". O nome "Skill-finder" não aparece em lugar nenhum do repositório; o nome real é `find-skills`. O CLI ainda oferece instalá-la ao final de `skills add`: `npx skills add vercel-labs/skills@find-skills`. | — |
| duplicatas | `.vc/automations/workflows/pr-labeling/skills/pr-labeling/SKILL.md` e `.vc/automations/workflows/triage/skills/triage/SKILL.md` | Cópias idênticas das skills internas de `.automations` (espelho da configuração Vercel interna). | — |

## Análise específica: find-skills

- **O que faz:** orienta o agente a descobrir skills instaláveis no ecossistema: consultar o leaderboard do skills.sh, buscar com `npx skills find [query] [--owner <owner>]`, avaliar qualidade (nº de instalações, reputação da origem, estrelas do repositório, auditoria de segurança), apresentar opções ao usuário e só instalar após confirmação explícita (`npx skills add <owner/repo@skill>`), sem `-y`, com escopo de projeto por padrão e `-g` apenas se pedido.
- **Estrutura:** um único `SKILL.md` (5.904 bytes no HEAD), frontmatter apenas com `name` e `description`; sem references/scripts/templates/assets.
- **Dependências:** Node ≥22.20 com `npx`, shell e rede (npm + skills.sh). Nenhuma ferramenta exclusiva de agente.
- **Compatibilidade com OpenCode:** total (ferramenta nativa `skill`; `shell` para o `npx`; `webfetch`/`websearch` para o skills.sh). Ajustes recomendados: sempre passar uma query (o picker interativo sem query pressupõe TTY), direcionar instalações para o local centralizado do projeto, manter a confirmação do usuário e não usar `-y`/`-g`.
- **Instalação global existente (verificada em 2026-12-21):** há uma cópia instalada em `C:\Users\Dell\.agents\skills\find-skills\SKILL.md` (5.472 bytes), registrada em `C:\Users\Dell\.agents\.skill-lock.json` com `"source": "vercel-labs/skills"`, `"sourceType": "github"`, `"sourceUrl": "https://github.com/vercel-labs/skills.git"`, `"skillPath": "skills/find-skills/SKILL.md"`, commit `b8bd9835b665fc434c9ed54247a5f320a4208707`, instalada em 2026-12-10. O caminho citado como `C:\Users\Dell\.config\opencode\skills\find-skills` foi checado e **não existe**; a cópia global real está em `~\.agents\skills`. A skill também está disponível nesta sessão do OpenCode, com a descrição antiga (a do commit instalado, não a do HEAD).
- **Estado/atualização:** a cópia global está atrás do HEAD do repositório (`b8bd983`, 2026-12-10 vs `fbf1a44`, 2026-12-21); `npx skills check`/`npx skills update` pode atualizá-la. Como já existe globalmente, **a biblioteca do projeto não deve duplicá-la**.

## Estrutura do repositório

- `src/` — código TypeScript do CLI: `commands/` (add, find, install, sync, list, use, check, update, remove, init, config, migrate), `agents/` (definições dos agentes suportados, detecção, instalador), `sources/` (parser de fontes git/GitHub/GitLab/Azure/download/well-known), `skills/` (descoberta, frontmatter, hash, sanitização, plugin manifests), `lock/`, `api/`, `ui/`, `utils/`.
- `docs/` — `commands.md` (referência do CLI), `agents.md` (84 agentes e matriz de compatibilidade), `creating-skills.md` (frontmatter e descoberta), `troubleshooting.md` (env vars), `api.md` (API programática).
- `schema/config.json` — schema da configuração YAML.
- `tests/`, `e2e/`, `src/**/*.test.ts`, `__snapshots__/tsnapi` — suíte de testes.
- `cli-preview/` — renderização determinística de saídas do CLI (snapshots ANSI/texto e imagens SVG/PNG).
- `skills/find-skills/` — a única skill pública.
- `.automations/` e `.vc/automations/` — workflows internos da Vercel/Factory.
- `bin/cli.mjs`, `build.config.mjs`, `package.json`, `pnpm-lock.yaml`, `AGENTS.md`.

## Funcionalidades do CLI (contexto)

Comandos principais: `add` (instala de repositórios git, URLs, pacotes ou caminhos locais), `find` (busca no skills.sh), `install` (restaura de `skills-lock.json`), `sync` (sincroniza skills empacotadas em dependências npm), `list`, `use` (roda uma skill sem instalar), `check`, `update`, `remove`, `init` (gera template de `SKILL.md`), `config`, `migrate`.

Aspectos relevantes:

- Suporta **84 agentes**, incluindo **OpenCode** (`-a opencode`), Claude Code, Codex, Cursor, Gemini CLI, GitHub Copilot, Windsurf etc.
- Formato de skill: `SKILL.md` com frontmatter YAML `name` + `description` (opcional `metadata.internal`), conforme a especificação agentskills.io.
- Instalação canônica em `.agents/skills/` (projeto) e `~/.agents/skills/` (global), com links simbólicos para cada agente (ou `--copy`).
- Lock file `skills-lock.json` (v3) com hash de conteúdo por skill e commit pinado.
- Auditorias de segurança do skills.sh antes de instalar (opt-out por `--bypass-audit`).
- Telemetria anônima ativada por padrão; desativável com `DISABLE_TELEMETRY=1` ou `DO_NOT_TRACK=1`.

## Dependências

**Do CLI (`package.json`, runtime):**

- Node.js `>=22.20.0`.
- npm: `nostics` ^1.4.0 (diagnósticos), `tar` ^8.1.5 (arquivos), `yaml` ^2.9.1 (config/frontmatter).
- Git para clonar fontes; `gh` opcional para repositórios privados do GitHub; `GITHUB_TOKEN`/`GH_TOKEN`/`GITLAB_TOKEN`/`CI_JOB_TOKEN` opcionais; `ntn` (Notion) opcional; rede para skills.sh (busca/auditoria/telemetria) e npm.
- Env vars documentadas: `INSTALL_INTERNAL_SKILLS`, `SKILLS_CONFIG`, `SKILLS_NO_CONFIG`, `DISABLE_TELEMETRY`, `DO_NOT_TRACK`, `GITHUB_TOKEN`, `GH_TOKEN`, `GITLAB_TOKEN`, `CI_JOB_TOKEN`.

**Da skill `find-skills`:**

- Shell com `npx`/Node >= 22.20, rede (npm + skills.sh), nenhuma chave de API.
- Nenhuma dependência de ferramenta exclusiva de agente.

**Do repositório (desenvolvimento):** TypeScript 6, Vitest 5, Prettier, `@clack/prompts`, `simple-git`, `@vercel/detect-agent`, `@resvg/resvg-js`, `husky`, `lint-staged`, `obuild`, `tsnapi` etc. Não são necessárias para usar as skills.

## Compatibilidade com OpenCode

O próprio projeto lista o **OpenCode como agente suportado** (`-a opencode`) e o coloca no grupo "universal":

- Caminho de projeto: `.agents/skills/`; global: `~/.agents/skills/`.
- Caminhos legados reconhecidos: `.opencode/skills/` e `~/.config/opencode/skills/` (este workspace usa `.opencode/skills` como diretório centralizado).
- Matriz de recursos (docs/agents.md) para OpenCode: **skills básicas = sim**; **`allowed-tools` = sim**; **`context: fork` = não**; **hooks = não**.

**`find-skills`:** compatível com OpenCode sem reescrita estrutural. O formato de frontmatter é o aceito pela ferramenta nativa `skill`; o corpo usa apenas shell (`npx skills ...`) e consulta web (skills.sh), mapeáveis para `shell` e `webfetch`/`websearch` do OpenCode. Não usa Task/TodoWrite/slash commands/hooks. Adaptações recomendadas: (1) sempre passar uma query ao `skills find` (o picker interativo sem query pressupõe TTY); (2) direcionar instalações para o local centralizado deste projeto (`.opencode/skills`), sem `-g` e sem `-y`; (3) manter a exigência de confirmação explícita do usuário antes de instalar.

**`pr-labeling` e `triage`:** incompatíveis com OpenCode como skills. Dependem de ferramentas proprietárias do workflow Factory (`read_pull_request`, `add_label`, `comment`, `search_repository_issues`, `read_issue`, `list_workflow_runs`, `list_run_jobs`, `read_job_log`) que não existem no OpenCode. Só fariam sentido reescritas com `gh` CLI (via `shell`) dentro de um workflow de CI, e ainda assim são específicas do repositório vercel-labs/skills.

## Funcionalidades específicas de Claude Code/Codex/outros agentes

- **Diretórios por agente:** Claude Code usa `.claude/skills/` e `~/.claude/skills/` (respeitando `CLAUDE_CONFIG_DIR`); Codex usa `.agents/skills/` canônico com legado `.codex/skills/` e `CODEX_HOME`; OpenCode usa `.agents/skills/` com legado `.opencode/skills/`; Eve usa `agent/skills/`.
- **`context: fork`:** suportado somente pelo Claude Code.
- **Hooks:** suportados apenas por Claude Code, Cline, CodeBuddy e Kiro CLI, segundo a matriz do projeto.
- **Plugin marketplace do Claude Code:** o CLI lê `.claude-plugin/marketplace.json` e `.claude-plugin/plugin.json`.
- **`skills use --agent`:** dispara o binário do agente (`claude`, `codex`, ...) com a skill como prompt.
- **Eve:** transformação de frontmatter, skills markdown planas, descoberta de subagentes (`agent/subagents/<name>/skills`) e prompt exclusivo de projeto.
- Não há, neste repositório, skills que definam slash commands, subagents, Task ou TodoWrite. As skills internas é que citam ferramentas de board/workflow do Factory.

## Redundâncias

- `.vc/automations/workflows/**` duplica `.automations/**` (mesmas skills `pr-labeling` e `triage`).
- `find-skills` já está instalada na biblioteca global (`~\.agents\skills`) e disponível nesta sessão do OpenCode; uma cópia no projeto seria duplicata.
- `find-skills` é apenas um guia sobre o CLI `skills`; sem o CLI ela não agrega nada.
- `skills sync` (baseado em pacotes npm) e `skills install` (baseado em lock) têm propósitos distintos, apesar de parecerem próximos.

## Recomendação por skill

| Skill | Recomendação | Motivo |
| --- | --- | --- |
| `find-skills` | **Não duplicar; manter a cópia global e, se preciso, atualizá-la** | Já instalada em `~\.agents\skills\find-skills` (lock com source `vercel-labs/skills`, commit `b8bd983`). É portável para OpenCode sem adaptação estrutural; se for usada no projeto, referencie a cópia global e ajuste apenas a orientação de instalação (local centralizado, sem `-g`/`-y`, sempre com confirmação). Atualizar com `npx skills update` se quiser a versão do HEAD. |
| `pr-labeling` | **Descartar** | Automação interna do repositório vercel-labs/skills; depende de ferramentas Factory indisponíveis no OpenCode e não tem valor geral. |
| `triage` | **Descartar** | Mesma razão; prompt longo e acoplado ao board/workflow da Vercel (`quuu`), exigindo ferramentas inexistentes no OpenCode. |
| CLI `skills` | **Avaliar separadamente como ferramenta** | É o produto real do repositório, compatível com OpenCode (`-a opencode`), útil para instalar/atualizar skills de múltiplos agentes. Não é uma skill e não deve ser confundido com biblioteca de skills. |

## Conclusão

O repositório é o **CLI oficial do ecossistema de Agent Skills**, não uma coleção de skills. Para OpenCode, o único artefato diretamente aproveitável é a skill `find-skills` (já instalada globalmente em `~\.agents\skills` e disponível nesta sessão; não duplicar no projeto), opcionalmente acompanhada do CLI como ferramenta de gerenciamento. As skills internas de automação de PR não são portáveis. A referência ambígua "Skill-finder" corresponde, com alta confiança, a `find-skills` deste repositório: é o único skill de descoberta existente nele e o nome "Skill-finder" não ocorre em nenhum arquivo.
