# Pesquisa: obra/superpowers

> Relatório de pesquisa para avaliação de uma biblioteca de Agent Skills do OpenCode.
> Pesquisa feita em 2026-12-21 a partir de um clone raso do repositório.

## Identificação

| Item | Valor |
|------|-------|
| URL | https://github.com/obra/superpowers |
| Licença | MIT (`LICENSE`, Copyright (c) 2025 Jesse Vincent) |
| Commit analisado | `522986dabe61efd8bee711a6ffe30df679cf6195` |
| Data do commit | 2026-12-11 16:00:15 -0800 |
| Branch / tag | `main` / `v7.1.0` |
| Versão do pacote | 7.1.0 (`package.json`, manifestos de plugin) |
| Clone local | `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\obra-superpowers` |
| Autor / empresa | Jesse Vincent / Prime Radiant |

Atividade do repositório:

```
$ git -C <clone> log -1 --format="%H %ci"
522986dabe61efd8bee711a6ffe30df679cf6195 2026-12-11 16:00:15 -0800
```

Repositório ativo: o commit é recente, há tag de release `v7.1.0` e o README/RELEASE-NOTES documentam a versão.

## Contexto deste ambiente (importante)

Neste ambiente o Superpowers **já está instalado como plugin oficial do OpenCode**. As 15 skills
abaixo já aparecem no catálogo nativo de skills desta sessão (via plugin), e o bootstrap
`using-superpowers` já é injetado nas mensagens. Portanto:

- **Nenhuma skill deste repositório deve ser copiada para `D:\projects\NorteEco\.opencode\skills`.**
  Copiar criaria duplicatas de nome; o próprio repositório documenta que nomes iguais têm precedência
  ambígua (no V2: projeto > pessoal > Superpowers; em versões V1 testadas o bundled pode sombrear a
  cópia local). A instalação deve continuar centralizada no plugin.
- O clone serve como **biblioteca de referência somente leitura** para consulta, diff de versões e
  adaptação de ideias, não como fonte de registro de skills.

## Visão geral

Superpowers é uma metodologia de desenvolvimento para agentes de código, composta por skills
componíveis e por um bootstrap que garante que o agente as consulte antes de agir. O fluxo básico:

1. `brainstorming` → entender o que o usuário quer antes de construir.
2. `writing-plans` → plano de implementação em tarefas pequenas, com caminhos e verificação.
3. `using-git-worktrees` → workspace isolado no início da execução.
4. `subagent-driven-development` (revisão por tarefa) ou `executing-plans` (execução inline).
5. `test-driven-development` durante a implementação.
6. `requesting-code-review` / `receiving-code-review` em marcos e antes de merge.
7. `finishing-a-development-branch` ao final.
8. `systematic-debugging` e `verification-before-completion` como disciplinas transversais.
9. `writing-skills` e `diagnosing-superpowers` como skills meta.

A filosofia declarada no README: TDD sempre, processo sistemático em vez de adivinhação, redução de
complexidade, evidência em vez de alegação.

## Estrutura do repositório (resumo)

```
skills/                    15 skills (cada uma com SKILL.md + recursos próprios)
.opencode/                 plugin do OpenCode + INSTALL.md
hooks/                     hooks de sessão para harnesses baseados em hook (Claude Code/Cursor/Muse/Copilot)
.claude-plugin/            manifesto/marketplace Claude Code
.codex-plugin/             manifesto Codex
.cursor-plugin/            manifesto Cursor
.devin-plugin/             manifesto Devin
.kimi-plugin/              manifesto Kimi
.antigravity-plugin/       manifesto Antigravity
.muse-plugin/              manifesto Muse
.hermes-plugin/            plugin Hermes (pre_llm_call)
.pi/                       extensão Pi
.agents/plugins/           marketplace genérico
docs/                      documentação, porting, specs, guias OpenCode/Windows
tests/                     testes de infraestrutura do plugin (opencode, hooks, brainstorm server, etc.)
scripts/                   scripts de release/lint/packaging
assets/                    ícones e logo
index.js                   entrypoint para instalação local do plugin no OpenCode V2
package.json               pacote sem dependências de runtime
```

## Inventário de skills

Todas as skills têm frontmatter YAML com apenas `name` e `description` e ficam em
`skills/<nome>/SKILL.md`.

| Nome | Caminho | Descrição (frontmatter) | Recursos auxiliares |
|------|---------|--------------------------|---------------------|
| brainstorming | `skills/brainstorming/` | You MUST use this before any creative work - creating features, building components, adding functionality, modifying behavior, or planning anything new, in software or out of it (a talk, a business, a renovation). | `builder-check-prompt.md`; `visual-companion.md`; `scripts/server.cjs` (servidor HTTP/WebSocket Node sem dependências), `start-server.sh`, `stop-server.sh`, `helper.js`, `frame-template.html` |
| diagnosing-superpowers | `skills/diagnosing-superpowers/` | Use when a superpowers session went wrong and your human partner wants to know why — repeated work, ignored plans, stumbles, poor results, a skill that didn't fire, "it took too long", "why is it so expensive", "what is it doing" — or wants to build a bug report for the superpowers maintainers, for the current session or a past one identified by id or path, on any harness. | `prompts/` (11: analyst-common, skill-timeline, plan-adherence, repeated-work, stumbles, quality-evidence, request-conflicts, cost-and-time, scrub, scrub-audit, similar-session); `references/` (4: context-safety, github-issues, redaction-policy, session-discovery); `templates/` (4: bundle-README, case, issue, report) |
| dispatching-parallel-agents | `skills/dispatching-parallel-agents/` | Use when facing 2+ independent tasks that can be worked on without shared state or sequential dependencies | Nenhum |
| executing-plans | `skills/executing-plans/` | Use when executing an implementation plan in the current session as the implementer yourself — your human partner chose inline execution, or no subagent tool is available | `scripts/task-start` e `scripts/task-done` (bash) |
| finishing-a-development-branch | `skills/finishing-a-development-branch/` | Use when implementation is complete, all tests pass, and you need to decide how to integrate the work | Nenhum |
| receiving-code-review | `skills/receiving-code-review/` | Use when receiving code review feedback, before implementing suggestions, especially if feedback seems unclear or technically questionable - requires technical rigor and verification, not performative agreement or blind implementation | Nenhum |
| requesting-code-review | `skills/requesting-code-review/` | Use when completing tasks, implementing major features, or before merging to verify work meets requirements | `code-reviewer.md` (template de prompt do revisor) |
| subagent-driven-development | `skills/subagent-driven-development/` | Use when executing implementation plans with independent tasks in the current session | `implementer-prompt.md`, `task-reviewer-prompt.md`, `re-review-prompt.md`; `references/` (8: batching, branch-guard, cannot-verify, final-review, fix-loop, handling-reports, preflight, resuming); `scripts/` (4 bash: sdd-repo, sdd-workspace, task-brief, review-package) |
| systematic-debugging | `skills/systematic-debugging/` | Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes | `root-cause-tracing.md`, `defense-in-depth.md`, `condition-based-waiting.md`, `condition-based-waiting-example.ts`, `find-polluter.sh` |
| test-driven-development | `skills/test-driven-development/` | Use when implementing any feature or bugfix, before writing implementation code | `writing-good-tests.md` |
| using-git-worktrees | `skills/using-git-worktrees/` | Use when starting feature work that needs isolation from current workspace or before executing implementation plans - ensures an isolated workspace exists via native tools or git worktree fallback | Nenhum |
| using-superpowers | `skills/using-superpowers/` | Use when starting any conversation - establishes how to find and use skills, requiring skill invocation before ANY response including clarifying questions | `references/` (7 notas de harness: claude-code-tools, codex-tools, gemini-tools, pi-tools, antigravity-tools, hermes-tools, muse-tools) |
| verification-before-completion | `skills/verification-before-completion/` | Use when about to claim work is complete, fixed, or passing, before committing or creating PRs - requires running verification commands and confirming output before making any success claims; evidence before assertions always | Nenhum |
| writing-plans | `skills/writing-plans/` | Use when you have a spec or requirements for a multi-step task, before touching code | Nenhum |
| writing-skills | `skills/writing-skills/` | Use when creating new skills, editing existing skills, or verifying skills work before deployment | `references/` (8: anthropic-best-practices, bulletproofing, CLAUDE_MD_TESTING, discovery, flowcharts, graphviz-conventions.dot, persuasion-principles, testing-skills-with-subagents); `render-graphs.js` (requer graphviz) |

Total: **15 skills**.

## Dependências

### Runtime das skills

- **Nenhuma dependência npm de runtime.** `package.json` não tem `dependencies` nem
  `devDependencies`; é `"type": "module"` e aponta `main` para `.opencode/plugins/superpowers.js`.
- **Node.js**: necessário para o plugin do OpenCode e para o servidor do companion visual de
  brainstorming (`server.cjs`, sem dependências externas).
- **bash + git**: necessários para os scripts de `subagent-driven-development` e `executing-plans`
  (`sdd-workspace`, `task-brief`, `review-package`, `task-start`, `task-done`) e para os passos de
  worktree/branch. Em Windows, isso significa Git Bash (ou equivalente) disponível no PATH.
- **Opcional**: `graphviz` (`dot`) para `writing-skills/render-graphs.js`; `gh` (GitHub CLI) para o
  fluxo de issues de `diagnosing-superpowers`; `zip`/`tar` para exportar bundles; navegador para o
  companion visual.

### Testes

- `tests/brainstorm-server/package.json` declara a dependência de teste `ws` ^8.23.0.
- Vários testes são scripts shell e exigem bash; testes do plugin OpenCode exigem `opencode`
  instalado (senão são pulados com `[SKIP]`).

### Instalação no OpenCode

Conforme `docs/README.opencode.md` e `.opencode/INSTALL.md`:

- OpenCode V1: chave `plugin` em `opencode.json` com
  `superpowers@git+https://github.com/obra/superpowers.git`.
- OpenCode V2 (2.0.4+): chave `plugins` com o mesmo spec.
- Para instalação local V2, configurar o **diretório** que contém `index.js` (o OpenCode rejeita
  caminho direto de arquivo `.js`).
- Pode-se fixar versão: `superpowers@git+https://github.com/obra/superpowers.git#v7.1.0`.
- Telemetria: o companion visual carrega o logo de `primeradiant.com` incluindo a versão. Desativável
  com `SUPERPOWERS_DISABLE_TELEMETRY` (também honra opt-outs do Claude Code).

## Funcionalidades específicas de harness e o que adaptar para OpenCode

O repositório suporta muitos harnesses. O que muda entre eles é a camada fina de entrega
(bootstrap) e o mapeamento de vocabulário de ferramentas; o corpo das skills é compartilhado.

| Recurso / ideia | Onde aparece | Harness de origem | Equivalente no OpenCode | Ação |
|---|---|---|---|---|
| Injeção automática de bootstrap no início da sessão | `hooks/hooks.json` + `hooks/session-start` | Claude Code, Cursor, Muse, Copilot | `docs/README.opencode.md`: hook de mensagens (V1) / `ctx.session.hook` em context, compaction e generate (V2) | Já resolvido pelo plugin; não recriar |
| Bootstrap como extensão/plugin | `.opencode/plugins/superpowers.js`, `.pi/extensions/superpowers.ts`, `.hermes-plugin/plugin.yaml` | OpenCode, Pi, Hermes | Plugin nativo do OpenCode (`ctx.skill.transform` + hooks) | Já instalado |
| `Skill` tool / invocação de skill | Vocabulário das skills ("invoke a skill") | Claude Code (referência) | `skill` nativo, com id sem prefixo (`superpowers:brainstorming` → `brainstorming`) | Funciona |
| Subagente `general-purpose` | Templates "Subagent (general-purpose):" | Claude Code/Codex | `subagent` com `agent: "general"` (ou `"explore"`); continuação via `sessionID` | Funciona |
| `Task` tool | Mencionada apenas como ação genérica "dispatch a subagent" | Várias gerações | `subagent` | Funciona |
| `TodoWrite` / todos | Referências legadas em `pi-tools.md`/`hermes-tools.md`; corpo das skills fala "create a todo" | Claude Code | `todowrite` quando exposto; senão plano/ledger em Markdown | **Nesta sessão não há `todowrite`** → usar fallback de Markdown/ledger |
| `apply_patch` / `patch` | Mapeado pelo plugin | OpenCode (modelos GPT) | Nesta sessão não há `patch` → `write`/`edit` | Funciona com fallback |
| `bash` | Scripts e comandos das skills | Unix/Claude Code | `shell`, mas **aqui o shell é PowerShell** | **Adaptar**: rodar scripts POSIX via `bash` (Git Bash) |
| `EnterWorktree` / `create_worktree` | `using-git-worktrees` Step 1a | Claude Code / Codex | Ferramentas nativas `worktree_create`, `worktree_list`, `worktree_remove` (namespace opencode) | Funciona: a skill manda detectar ferramenta nativa antes de `git worktree` |
| Hooks de sessão | `hooks/`, `.hermes-plugin` | Claude Code/Cursor/Muse/Hermes | OpenCode não usa `hooks/`; usa o plugin | Não portar hooks do repo |
| Slash commands | — | — | — | **Não existem** no repositório (não há diretório `commands/`); nada a portar |
| Referências por plataforma | `using-superpowers/references/*.md` | Claude Code, Codex, Gemini, Pi, Antigravity, Hermes, Muse | **Não há `opencode-tools.md`**; o mapeamento do OpenCode é injetado pelo plugin | Usar o plugin; se instalar manualmente, criar o mapeamento |

Observação do próprio repositório (`docs/porting-to-a-new-harness.md`): a injeção automática do
bootstrap é requisito não negociável. Sem ela, as skills ficam no disco mas nunca disparam. Isso é
exatamente o que o plugin do OpenCode já faz.

## Análise de compatibilidade com OpenCode

Ferramentas disponíveis nesta sessão: `skill`, `subagent` (`general` e `explore`), `shell`,
`read`, `write`, `edit`, `grep`, `glob`, `webfetch`, `websearch`. Ausentes: `todowrite`, `patch`.

| Skill | Depende de | Compatibilidade |
|---|---|---|
| brainstorming | Subagente (builder check), bash+node (companion visual), navegador | Alta; companion é opcional. No Windows o server entra em foreground e precisa de `shell` com `background: true` |
| writing-plans | Nenhuma ferramenta especial | Total |
| using-git-worktrees | git, bash, ferramenta nativa de worktree | Alta; adaptar trechos bash ao PowerShell ou rodar via bash |
| executing-plans | Subagente (revisão final), bash scripts, todos | Alta com adaptação: scripts via Git Bash; sem `todowrite`, o ledger já é o registro principal |
| subagent-driven-development | Subagente, bash scripts, todos, seleção de modelo | Alta com adaptação: scripts via Git Bash; modelos no formato `provider/model` do OpenCode |
| dispatching-parallel-agents | Subagente | Total: várias chamadas de `subagent` na mesma resposta rodam em paralelo |
| requesting-code-review | Subagente | Total |
| receiving-code-review | Nenhuma | Total |
| test-driven-development | Shell para rodar testes | Total |
| systematic-debugging | Shell; `find-polluter.sh` é bash | Alta; script opcional |
| verification-before-completion | Shell para verificação | Total |
| finishing-a-development-branch | git, bash, `gh`/forge para PR | Alta com adaptação de comandos shell/PR |
| writing-skills | Subagente para testes de pressão; graphviz opcional | Alta; ajustar caminhos de skills para `~/.config/opencode/skills/` |
| using-superpowers | Bootstrap | Já injetado pelo plugin; carregá-la de novo é redundante |
| diagnosing-superpowers | Leitura de transcripts de sessão, subagentes analistas, `gh` | **Média**: não documenta o formato/armazenamento de sessões do OpenCode; precisa ser validada antes |

### Pontos de atenção no Windows/OpenCode

1. **Shell padrão é PowerShell.** As skills escrevem comandos POSIX (`cd ... && pwd -P`,
   `GIT_DIR=$(...)`, `find`, `mktemp`, `ln`). Devem ser executados com `bash` (Git Bash) ou
   reescritos para PowerShell. Git Bash vem com o Git para Windows, que está disponível.
2. **`todowrite` ausente.** O mapeamento do plugin já prevê o fallback: rastrear o plano em arquivo
   Markdown ou no ledger `.superpowers/sdd/<plano>/progress.md`.
3. **`patch` ausente.** Usar `write`/`edit`; deleção via `shell`.
4. **Caminhos híbridos.** `sdd-workspace` já trata a diferença entre `C:/...` (git) e `/c/...`
   (pwd do Git Bash). Fora desses scripts, caminhos com espaço/letra de unidade exigem cuidado.
5. **Worktrees nativos.** O OpenCode expõe `worktree_create`/`worktree_list`/`worktree_remove`;
   `using-git-worktrees` manda usar a ferramenta nativa antes do fallback git.
6. **Sessões do OpenCode.** `diagnosing-superpowers` foi escrita para ser harness-agnóstica, mas a
   descoberta depende do formato de transcript de cada harness. Para OpenCode, é preciso mapear onde
   as sessões são armazenadas (ou usar a API de sessões do OpenCode) antes de confiar no relatório.
7. **Skills em subagentes.** O plugin injeta o bootstrap apenas em sessões controladoras; subagentes
   mantêm acesso às skills, mas não recebem o bootstrap. Isso é intencional.

## Redundâncias e sobreposições

- **using-superpowers × bootstrap do plugin**: o plugin lê e injeta o próprio `using-superpowers/SKILL.md`.
  Registrar/carregar a skill novamente duplica conteúdo e é explicitamente desaconselhado pelo bootstrap.
- **subagent-driven-development × executing-plans**: são executores alternativos do mesmo plano e
  compartilham workspace/ledger; usar um por plano.
- **requesting-code-review × revisões do SDD/executing-plans**: o SDD já revisa cada tarefa e ambos os
  executores fazem a revisão final do branch; a própria skill manda não adicionar revisões extras.
- **dispatching-parallel-agents × subagent-driven-development**: ambos tratam de despachar subagentes,
  mas o primeiro é para investigações independentes em paralelo e o segundo para execução sequencial
  de plano com revisão; não são intercambiáveis.
- **test-driven-development × writing-skills**: writing-skills aplica explicitamente o ciclo TDD à
  documentação de skills ("REQUIRED BACKGROUND: test-driven-development").
- **systematic-debugging × test-driven-development**: a Fase 4 do debugging exige um teste que falha
  antes da correção, remetendo ao TDD.
- **verification-before-completion × executing-plans/SDD**: é usada como gate de conclusão por eles;
  complementar, não redundante.
- **finishing-a-development-branch × using-git-worktrees**: início e fim do mesmo ciclo de branch;
  complementares.

## Recomendação por skill

Legenda: **Instalar via plugin** = manter a instalação oficial já ativa, sem cópia solta;
**Adaptar** = funciona, mas precisa de ajuste de harness antes de confiar; **Descartar** = não
instalar como skill separada.

| Skill | Decisão | Motivo |
|---|---|---|
| brainstorming | Instalar via plugin | Totalmente útil no OpenCode; só o companion visual é opcional e depende de bash+node |
| writing-plans | Instalar via plugin | Texto puro, sem dependência de ferramenta |
| using-git-worktrees | Instalar via plugin + adaptar | Aproveitar `worktree_create` nativo; comandos bash precisam de Git Bash/PowerShell |
| executing-plans | Instalar via plugin + adaptar | Scripts `task-start`/`task-done` são bash; sem `todowrite`, o ledger já é o registro |
| subagent-driven-development | Instalar via plugin + adaptar | Excelente fit com `subagent` general/explore; adaptar seleção de modelo ao formato OpenCode e rodar scripts via bash |
| dispatching-parallel-agents | Instalar via plugin | O OpenCode executa múltiplas chamadas de subagente na mesma resposta em paralelo |
| requesting-code-review | Instalar via plugin | Template `code-reviewer.md` é genérico e funciona com `subagent` |
| receiving-code-review | Instalar via plugin | Sem dependências; pura disciplina de resposta |
| test-driven-development | Instalar via plugin | Sem dependências; shell disponível para os testes |
| systematic-debugging | Instalar via plugin | Sem dependências críticas; `find-polluter.sh` é opcional e bash |
| verification-before-completion | Instalar via plugin | Sem dependências |
| finishing-a-development-branch | Instalar via plugin + adaptar | Comandos git/bash e criação de PR dependem de forge/`gh`; ajustar ao Windows |
| writing-skills | Instalar via plugin + adaptar (leve) | Trocar menções a `~/.claude/skills` por `~/.config/opencode/skills`; render de gráficos exige graphviz |
| diagnosing-superpowers | Adaptar antes de usar | Não há descoberta de sessões do OpenCode documentada; validar armazenamento/API de sessões antes. É meta-diagnóstico, não fluxo de produto |
| using-superpowers | Descartar como skill avulsa | O plugin já injeta seu conteúdo como bootstrap; carregá-la pelo `skill` tool é redundante |

## Como manter a biblioteca local sem duplicar a instalação

1. **Deixar o plugin ser a única fonte de registro.** Manter o clone em local fora de
   `skills.paths` (por exemplo, `D:\projects\NorteEco\.opencode\_research\vendor\obra-superpowers\`
   ou o temp já usado) e não copiar `SKILL.md` para `.opencode/skills`.
2. **Fixar a versão no `opencode.json`** (ex.: `superpowers@git+https://github.com/obra/superpowers.git#v7.1.0`)
   para que a biblioteca local e o plugin instalado correspondam ao mesmo commit/tag.
3. **Atualizar o clone de referência periodicamente** (`git fetch --depth 1` / re-clone) e comparar
   com a versão instalada; usar o relatório e os docs como índice de consulta.
4. **Para customizações do projeto, criar skill nova com nome distinto** (ex.:
   `norteeco-sdd`) que referencie a skill do plugin, em vez de sombrear
   `subagent-driven-development` — nomes duplicados têm precedência ambígua entre versões do OpenCode.
5. **Não versionar artefatos de execução das skills**: `.superpowers/` (workspaces SDD, ledgers,
   sessões de brainstorm) deve ficar no `.gitignore`.
6. Se for necessário ter uma cópia offline funcional sem plugin, ela deve ser instalada como um
   plugin local (diretório com `index.js`), não como um conjunto de skills avulsas — senão o
   bootstrap não é injetado e as skills nunca disparam.

## Fontes consultadas

- `README.md`, `LICENSE`, `package.json`, `AGENTS.md`, `RELEASE-NOTES.md`
- `docs/README.opencode.md`, `.opencode/INSTALL.md`, `docs/porting-to-a-new-harness.md`
- `.opencode/plugins/superpowers.js`, `index.js`, `hooks/hooks.json`, `hooks/session-start`
- Os 15 `skills/*/SKILL.md` e os recursos citados (`references/`, `scripts/`, `prompts/`,
  `templates/`, `code-reviewer.md`, `builder-check-prompt.md`, `visual-companion.md`)
- `tests/opencode/*` (plugin, skills, prioridade, tools)
- Manifestos de harness (`.claude-plugin/`, `.codex-plugin/`, `.pi/`, `.hermes-plugin/`, etc.)
