# Pesquisa: mattpocock/skills (biblioteca de Agent Skills)

## Fonte

| Campo | Valor |
| --- | --- |
| URL | https://github.com/mattpocock/skills |
| Licença | MIT (README/LICENSE; `package.json` e `plugin.json` também declaram MIT) |
| Commit pesquisado | `6634aff3416b6cd9cc6ac825ab68349096ff35eb` |
| Data do commit | 2026-12-19 08:54:59 +0000 (clone raso, `--depth 1`) |
| Versão | 1.3.2 (`package.json` / `.claude-plugin/plugin.json`) |
| Atividade | Alta: CHANGELOG ativo com dezenas de entradas recentes (última 1.3.2), muitos PRs/changesets. O clone raso não permite histórico completo, mas o último commit é de dois dias antes da data da pesquisa. |
| Autor | Matt Pocock (aihero.dev) |

## Estrutura do repositório

```
skills/
├── engineering/    20 skills promovidas (trabalho de código)
├── productivity/    7 skills promovidas (fluxo geral)
├── in-progress/     9 skills beta (não empacotadas)
├── misc/            3 skills congeladas, não mantidas
└── deprecated/      vazio (skill aposentada é deletada)
.claude-plugin/      plugin.json + marketplace.json (empacotamento Claude Code)
.agents/             docs internos: invocation.md, install-block.md, writing-docs.md, adr/
.agents/, docs/, scripts/, .github/, .changeset/, .out-of-scope/
AGENTS.md, SCOPE.md, GLOSSARY.md, CONTRIBUTING.md, CHANGELOG.md, README.md, LICENSE
package.json / package-lock.json (privado; só ferramentas de release)
```

- Total de `SKILL.md`: **39** (27 promovidas + 9 in-progress + 3 misc).
- Cada skill é uma pasta com `SKILL.md` e, invariavelmente, `agents/openai.yaml` (metadados de UI do Codex). Pastas adicionais (`scripts/`, `references` em markdown, templates) existem em algumas skills.
- Convenção do repo: skills promovidas precisam constar do README e de `plugin.json`; `misc/`, `in-progress/` e `deprecated/` não são empacotadas.
- Sem em-dashes na prosa do repo (regra explícita no AGENTS.md).

## Inventário de skills

Descrições resumidas do frontmatter/corpo. "Recursos" = arquivos auxiliares dentro da pasta da skill.

### Engineering (promovidas)

| Skill | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| ask-matt | `skills/engineering/ask-matt` | Roteador: qual skill/fluxo usar; mapa do fluxo "ideia → ship" | `PHASE-BOUNDARIES.md`, `agents/openai.yaml` |
| code-review | `skills/engineering/code-review` | Revisão em dois eixos (Standards + Spec) do diff desde um ponto fixo, via subagentes paralelos | `agents/openai.yaml` |
| codebase-design | `skills/engineering/codebase-design` | Vocabulário compartilhado de "deep modules": module, interface, depth, seam, adapter, leverage, locality | `DEEPENING.md`, `DESIGN-IT-TWICE.md`, `agents/openai.yaml` |
| diagnosing-bugs | `skills/engineering/diagnosing-bugs` | Loop disciplinado de diagnóstico: feedback loop → minimizar → hipóteses → instrumentar → corrigir → teste de regressão | `scripts/hitl-loop.template.sh`, `agents/openai.yaml` |
| domain-modeling | `skills/engineering/domain-modeling` | Construir/afiar o modelo de domínio: `GLOSSARY.md` e ADRs, desafio de termos, cenários de borda | `GLOSSARY-FORMAT.md`, `ADR-FORMAT.md`, `agents/openai.yaml` |
| grill-with-docs | `skills/engineering/grill-with-docs` | Entrevista implacável que também gera docs (ADRs e glossary) durante o processo | `agents/openai.yaml` (corpo delega a `grilling` + `domain-modeling`) |
| implement | `skills/engineering/implement` | Implementar trabalho a partir de spec/tickets; conduz `tdd` e fecha com `code-review` | `agents/openai.yaml` |
| implement-spec | `skills/engineering/implement-spec` | Implementar uma spec inteira numa integration branch; tickets como grafo de tarefas; subagentes implementadores paralelos em worktrees | `agents/openai.yaml` |
| improve-codebase-architecture | `skills/engineering/improve-codebase-architecture` | Escanear o codebase por oportunidades de "deepening", relatório HTML visual, depois grilling da escolha | `HTML-REPORT.md`, `agents/openai.yaml` |
| pr | `skills/engineering/pr` | Formato do corpo de PR: sumário visual mínimo, evidência antes/depois, merge danger (one-way/two-way door, blast radius) | `CREDITS.md`, `agents/openai.yaml` |
| prototype | `skills/engineering/prototype` | Protótipo descartável para responder a uma pergunta de design (lógica/estado ou UI) | `LOGIC.md`, `UI.md`, `agents/openai.yaml` |
| research | `skills/engineering/research` | Investigar uma pergunta em fontes primárias e salvar um Markdown citado no repo, via agente em background | `agents/openai.yaml` |
| retro | `skills/engineering/retro` | Retrospectiva da sessão: melhorar o *ambiente* do agente (navegação, checks, padrões, steering files, ferramentas) | `agents/openai.yaml` |
| setup-matt-pocock-skills | `skills/engineering/setup-matt-pocock-skills` | Configuração por repo: issue tracker, labels de triagem, layout de docs de domínio; roda uma vez antes das demais | `issue-tracker-github.md`, `issue-tracker-gitlab.md`, `issue-tracker-local.md`, `triage-labels.md`, `domain.md`, `agents/openai.yaml` |
| tdd | `skills/engineering/tdd` | TDD red-green-refactor; o que é um bom teste, seams, anti-padrões, regras do loop | `tests.md`, `mocking.md`, `agents/openai.yaml` |
| to-spec | `skills/engineering/to-spec` | Sintetizar a conversa atual numa spec e publicá-la no issue tracker (sem entrevista) | `agents/openai.yaml` |
| to-tickets | `skills/engineering/to-tickets` | Quebrar plano/spec/conversa em tickets "tracer bullet" verticais com arestas de bloqueio | `agents/openai.yaml` |
| triage | `skills/engineering/triage` | Máquina de estados de papéis de triagem para issues e PRs externos; briefs prontos para agente | `AGENT-BRIEF.md`, `OUT-OF-SCOPE.md`, `agents/openai.yaml` |
| wayfinder | `skills/engineering/wayfinder` | Planejar esforço grande demais para uma sessão como mapa de "decision tickets" no tracker; resolve um por vez | `agents/openai.yaml` |
| wizard | `skills/engineering/wizard` | Gerar um wizard bash interativo para passos manuais (infra, credenciais, CI secrets, dashboards) | `template.sh` (biblioteca bash), `agents/openai.yaml` |

### Productivity (promovidas)

| Skill | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| grill-me | `skills/productivity/grill-me` | Entrevista implacável para afiar plano/design (wrapper de `grilling`) | `agents/openai.yaml` |
| grilling | `skills/productivity/grilling` | Primitiva de entrevista: design tree em rodadas, fronteira de perguntas, fatos via subagente | `agents/openai.yaml` |
| handoff | `skills/productivity/handoff` | Compactar a conversa num documento de handoff para outro agente continuar | `agents/openai.yaml` |
| teach | `skills/productivity/teach` | Ensinar um conceito ao longo de sessões, usando o diretório atual como workspace de aprendizado | `MISSION-FORMAT.md`, `RESOURCES-FORMAT.md`, `LEARNING-RECORD-FORMAT.md`, `agents/openai.yaml` |
| to-questionnaire | `skills/productivity/to-questionnaire` | Transformar uma decisão em questionário Markdown para outra pessoa preencher | `agents/openai.yaml` |
| wait-what | `skills/productivity/wait-what` | "Não entendi": re-explicar a última mensagem com contexto, inglês simplificado e vocabulário do `GLOSSARY.md` | `agents/openai.yaml` |
| writing-for-agents | `skills/productivity/writing-for-agents` | Referência de como escrever documentos para agentes: skills, `AGENTS.md`/`CLAUDE.md`, docs apontados | `SKILL-MECHANICS.md`, `agents/openai.yaml` |

### In-progress (beta, fora do plugin)

| Skill | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| claude-handoff | `skills/in-progress/claude-handoff` | Handoff e lançamento de um agente background via `claude --bg` | `agents/openai.yaml` |
| ea | `skills/in-progress/ea` | "Executive assistant": delega a subagentes e mantém memória em wiki de markdown datada | `agents/openai.yaml` |
| loop-me | `skills/in-progress/loop-me` | Grilling focado em specs de workflows recorrentes do usuário, com workspace stateful | `agents/openai.yaml` |
| perfect-docs | `skills/in-progress/perfect-docs` | Estado-alvo de um site de documentação de biblioteca (quick starts, Learn, Guides, Reference, checks automatizados) | `learn.md`, `guides.md`, `reference.md`, `examples.md`, `links.md`, `style.md`, `agents/openai.yaml` |
| setup-ts-deep-modules | `skills/in-progress/setup-ts-deep-modules` | Instalar dependency-cruiser num repo TS para forçar entry points de pacote (deep modules) | `dependency-cruiser.config.cjs`, `agents/openai.yaml` |
| software-factory | `skills/in-progress/software-factory` | Vocabulário compartilhado para projetar uma "software factory" (tasks, runs, serviços) | `EXAMPLE-TASKS.md`, `TICKET-TRACKERS.md`, `GIT-HOSTS.md`, `RUNNERS.md`, `OBSERVABILITY-PLATFORMS.md`, `agents/openai.yaml` |
| writing-beats | `skills/in-progress/writing-beats` | Escrita (exploit): montar material bruto em jornada de "beats", grounding termo a termo | `agents/openai.yaml` |
| writing-fragments | `skills/in-progress/writing-fragments` | Escrita (explore): minerar fragmentos brutos sem estrutura | `agents/openai.yaml` |
| writing-shape | `skills/in-progress/writing-shape` | Escrita (exploit): moldar material bruto em artigo, parágrafo a parágrafo | `agents/openai.yaml` |

### Misc (congeladas, não mantidas)

| Skill | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| git-guardrails-claude-code | `skills/misc/git-guardrails-claude-code` | Configurar hooks PreToolUse do Claude Code para bloquear comandos git perigosos | `scripts/block-dangerous-git.sh` |
| migrate-to-shoehorn | `skills/misc/migrate-to-shoehorn` | Migrar asserções `as` em testes para `@total-typescript/shoehorn` | `agents/openai.yaml` |
| scaffold-exercises | `skills/misc/scaffold-exercises` | Criar estrutura de exercícios (seções, problemas, soluções, explainers) que passa no lint do `ai-hero-cli` | `agents/openai.yaml` |

## Convenções de frontmatter e empacotamento

Campos encontrados nos 39 `SKILL.md`:

- `name` + `description`: todos (obrigatórios, validados por `scripts/check-frontmatter.mjs` com o parser `yaml`).
- `disable-model-invocation: true`: **24 skills** (todas as "user-invoked"). Mecanismo do Claude Code.
- `argument-hint`: 4 skills (`handoff`, `teach`, `loop-me`, `claude-handoff`). Mecanismo de slash command do Claude Code.
- `metadata.credits`: 1 skill (`pr`, créditos a Dex Horthy/Humanlayer).
- `agents/openai.yaml` em praticamente toda skill: `interface.display_name`, `interface.short_description` e, nas user-invoked, `policy.allow_implicit_invocation: false` (Codex).

Empacotamento: `.claude-plugin/plugin.json` (lista as 27 promovidas), `.claude-plugin/marketplace.json` (marketplace próprio), instalação via `claude plugin`, `codex plugin`, `copilot plugin`, `gemini skills install` ou `npx skills@latest` (que já suporta `-a opencode`).

## Compatibilidade com OpenCode

Referências aos recursos disponíveis no OpenCode desta sessão: skill tool nativa; `subagent` (agentes `general` e `explore`); `todowrite`; `shell`; `read`/`write`/`edit`/`grep`/`glob`; `webfetch`/`websearch`; namespace `automation`; ferramentas de worktree em `opencode` (Code Mode).

| Mecanismo usado pelo repo | Onde aparece | Situação no OpenCode | Ação |
| --- | --- | --- | --- |
| `Skill tool` | `grill-me`, `grill-with-docs`, `implement`, `tdd`, `wayfinder`, `improve-codebase-architecture`, `retro`, etc. | **Compatível**: o OpenCode tem skill tool nativa; "call the Skill tool with X" vira `skill` com o id X | Manter, garantindo que as skills dependentes estejam instaladas |
| `disable-model-invocation: true` | 24 skills | Campo do Claude Code, fora do frontmatter padrão (name/description). O OpenCode não o honra; a skill continua visível ao modelo | Reescrever a description se for indesejável a invocação automática, ou aceitar que o modelo pode invocá-la |
| `argument-hint` | 4 skills | Campo de slash command do Claude Code, ignorado | Remover ou inofensivo |
| `agents/openai.yaml` | ~todas | Metadados de UI do Codex | Ignorar/remover na instalação |
| `.claude-plugin/` | raiz | Empacotamento do Claude Code | Ignorar; instalar por cópia (skills.sh ou manual) |
| `subagent` / "background agent" / "fresh context window" | `code-review`, `implement-spec`, `research`, `grilling`, `improve-codebase-architecture`, `codebase-design`, `wayfinder`, `ea` | **Parcial**: existe `subagent` com `general`/`explore`, mas neste harness ele roda sempre em background (retorna `sessionID`; resultado chega assíncrono), enquanto as skills assumem chamadas em foreground cujo retorno é o relatório | Adaptar textos para: disparar, aguardar os resultados, agregar. Verificar se o subagente tem acesso a skill/shell/worktree |
| `/clear` e `/compact` | `ask-matt` e `PHASE-BOUNDARIES.md` | Comandos do harness Claude Code. O OpenCode tem compactação de sessão, mas a sintaxe exata do comando na TUI deve ser confirmada | Reescrever para "abra nova sessão" / "compacte a sessão" sem a sintaxe `/...` |
| Hooks `PreToolUse` + `.claude/settings.json` | `git-guardrails-claude-code` | API de hooks do OpenCode é via plugins, formato diferente; não há JSON de settings equivalente | Descartar ou reescrever como plugin/permissão do OpenCode |
| `claude --bg` / `claude agents` | `claude-handoff` | CLI específica do Claude Code | Descartar (o `handoff` portátil já cobre o resumo) ou reescrever com `opencode run`/subagent |
| `CLAUDE.md` preferido a `AGENTS.md` | `setup-matt-pocock-skills`, `retro`, `writing-for-agents`, `ea` | No OpenCode, `AGENTS.md` é o arquivo canônico | Inverter a preferência: `AGENTS.md` primeiro |
| `~/.claude/skills`, `~/.agents/skills` (symlinks) | `scripts/link-skills.sh` (dev) | Diretórios de outros harnesses | Ignorar; instalar em `.opencode/skills` ou `~/.config/opencode/skills` |
| `TodoWrite`, `Task`, `AskUserQuestion` | — | Nenhuma ocorrência | Nada a fazer. O repo rejeita explicitamente usar o question tool nativo (`.out-of-scope/native-question-tool.md`) |
| Worktrees | `implement-spec` | Existem ferramentas de worktree neste harness (`opencode.worktree_*`), mas subagentes podem não tê-las | Orquestrador cria/gerencia worktrees e passa caminhos aos subagentes |
| `gh` / `glab` | `triage`, `to-spec`, `to-tickets`, `wayfinder`, `setup-matt-pocock-skills`, `pr` | Dependência de shell, não do harness | Funciona se os CLIs estiverem instalados e autenticados |
| Scripts bash (`wizard/template.sh`, `hitl-loop.template.sh`, `block-dangerous-git.sh`) | 3 skills | Ambiente Windows/PowerShell; depende de Git Bash/WSL | Ressalva de ambiente; o wizard gera bash por design |
| Abertura de arquivos (`xdg-open`/`open`/`start`) | `improve-codebase-architecture`, `teach` | `start` existe no Windows | Ajustar a linha para Windows |

Pontos fortes para OpenCode: o corpo das skills é essencialmente texto e instruções de processo (read/write/edit/grep/glob/shell), sem dependência de ferramentas exclusivas. A arquitetura de invocação entre skills (`Skill tool`) casa com a skill tool do OpenCode. O maior atrito é a semântica de subagentes (background vs. foreground, paralelismo, acesso a ferramentas pelos filhos) e os comandos de harness (`/clear`, `/compact`, hooks).

## Dependências

- **Runtime**: nenhuma dependência de runtime nas skills. `package.json` é privado e traz apenas devDependencies de manutenção (`@changesets/cli`, `@changesets/changelog-github`, `yaml`), com `packageManager: npm@10.9.4`.
- **CLIs externos**: `git` (todas as de tracker/fluxo), `gh` (GitHub), `glab` (GitLab), `bash`/`chmod` (wizard, hitl loop, git-guardrails), `claude` (claude-handoff), `pnpm` (scaffold-exercises).
- **Pacotes npm citados por skills específicas**: `@total-typescript/shoehorn` (migrate-to-shoehorn), `dependency-cruiser` (setup-ts-deep-modules), `ai-hero-cli` (scaffold-exercises).
- **Serviços**: issue tracker (GitHub/GitLab/Linear/local markdown) para o fluxo de spec/tickets/triagem/wayfinder.
- **Instalador**: `npx skills@latest` (skills.sh), que já lista `opencode` entre os agentes suportados.

## Redundâncias e sobreposições

- `grilling` (primitiva) x `grill-me` (wrapper) x `grill-with-docs` (wrapper + `domain-modeling`): composição intencional, não duplicação. Instalar as três ou só `grilling` + um wrapper.
- `handoff` x `claude-handoff`: mesma função de resumo; `claude-handoff` acrescenta o lançamento via CLI do Claude. Preferir `handoff`.
- `implement` x `implement-spec`: mesma família; por ticket vs. spec inteira. Manter ambos só se o fluxo de orquestração for usado.
- `improve-codebase-architecture` (survey) x `codebase-design` (vocabulário): complementares, um chama o outro.
- `ask-matt` x README: o roteador repete o mapa do README; precisam ser atualizados juntos (regra explícita do AGENTS.md).
- `domain-modeling` é pré-requisito conceitual de `grill-with-docs`, `triage`, `wayfinder`, `improve-codebase-architecture`.
- `to-questionnaire` é o inverso de `grilling` (entrevista o "envio", não o assunto).
- `writing-for-agents` é meta-skill que orienta a escrita das demais (e de `AGENTS.md`).
- `ea` referencia outras skills por caminho relativo (`../retro/SKILL.md` etc.), o que quebra a própria convenção do repo de invocação via Skill tool.

## Recomendação por skill

### Instalar (portáveis, sem adaptação relevante) - 21

| Skill | Motivo |
| --- | --- |
| codebase-design | Referência pura de vocabulário; sem ferramentas específicas |
| diagnosing-bugs | Processo + shell/edição; script HITL é opcional |
| domain-modeling | Convenções de arquivo (GLOSSARY/ADR) são agnósticas de harness |
| grill-with-docs | Depende só de `grilling` + `domain-modeling` via skill tool |
| pr | Referência de formato de PR; sem ferramentas |
| prototype | HTML/arquivos locais; agnóstica |
| tdd | Referência de disciplina; usa read/write/shell |
| grill-me | Wrapper de `grilling` |
| grilling | Primitiva de entrevista; subagente para fatos mapeia em `explore` |
| handoff | Escreve Markdown no temp do OS; portátil |
| teach | Workspace em arquivos HTML/Markdown; só a abertura do arquivo precisa de ajuste |
| to-questionnaire | Gera documento Markdown; portátil |
| wait-what | Instrução pura |
| writing-for-agents | Referência de escrita para agentes (útil para manter as próprias skills) |
| loop-me | Specs de workflow em arquivos; agnóstica |
| perfect-docs | Referência de documentação; agnóstica |
| software-factory | Vocabulário; agnóstica |
| writing-fragments | Sessão de escrita em arquivos |
| writing-beats | Sessão de escrita em arquivos |
| writing-shape | Sessão de escrita em arquivos |
| migrate-to-shoehorn | Instalar apenas se o projeto usar shoehorn (nicho) |

### Adaptar - 15

| Skill | Adaptação necessária |
| --- | --- |
| ask-matt | Substituir `/clear`, `/compact`, "background agent"; é o roteador do kit inteiro |
| code-review | Subagentes em foreground/paralelo → semântica background do `subagent`; aggregar resultados; depende do tracker só para a spec |
| implement | Fetch de ticket no tracker; depende de `tdd` + `code-review`; commits via shell |
| implement-spec | O mais complexo: subagentes implementadores, worktrees, merger subagent. Precisa orquestração explícita no OpenCode e verificar ferramentas dos filhos |
| improve-codebase-architecture | Spawn de subagente; abrir HTML com `start` no Windows; chamadas a `codebase-design`/`grilling` |
| research | "Background agent" → `subagent`; garantir webfetch/websearch no filho |
| retro | Procura logs de sessão do harness; mapear para o armazenamento de sessões do OpenCode |
| setup-matt-pocock-skills | Núcleo do ecossistema: preferir `AGENTS.md` a `CLAUDE.md`; é invocado como `/setup...` no texto; shell para labels |
| to-spec | Depende de tracker configurado e labels de triagem |
| to-tickets | Depende de tracker configurado (sub-issues, blocking nativo ou `.scratch/`) |
| triage | Depende de `gh`/`glab`, labels e convenção de PRs; invocação `/triage` |
| wayfinder | Depende de tracker com assignee/sub-issues/blocking; dispara subagentes de research |
| ea | Beta; subagentes background, wiki, referências relativas a outras skills; precisa de ajuste fino |
| setup-ts-deep-modules | Assume pnpm/yarn/bun/npm e shell; no Windows funciona com os CLIs correspondentes; verificar tipo de pacote |
| wizard | Gera script bash (por design); no Windows exige Git Bash/WSL. Adaptar mensagens de sistema operacional |

### Descartar - 3

| Skill | Motivo |
| --- | --- |
| git-guardrails-claude-code | 100% baseada em hooks/settings do Claude Code; no OpenCode exigiria reescrita como plugin ou regra de permissão |
| scaffold-exercises | Depende de `pnpm ai-hero-cli` e da estrutura de cursos do autor; inútil fora desse contexto |
| claude-handoff | Depende do CLI `claude --bg`/`claude agents`; `handoff` já cobre a parte portátil |

> Observação: nenhuma skill foi instalada, nenhum script do repo foi executado, e nenhum arquivo `.env` foi lido.
