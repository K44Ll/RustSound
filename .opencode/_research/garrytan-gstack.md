# Pesquisa: garrytan/gstack

- **URL:** https://github.com/garrytan/gstack
- **Licença:** MIT (LICENSE: "MIT License, Copyright (c) 2026 Garry Tan"). O README resume: "MIT. Free forever." O `NOTICE.md` lista trechos derivados de obras Apache-2.0 e MIT de terceiros (impeccable, ai-design-skills, hallmark, DESIGN.md/Google, skill-diet, tstack, pstack, ibelick/skills etc.) com os textos de licença em `licenses/`.
- **Commit pesquisado:** `fab7520ebf22c2d5fac7dbe51363b72f4098b49c` em **2026-12-22 00:08:52 +0000** (clone raso `--depth 1`).
- **Versão:** `VERSION` = `1.113.1.0`; `package.json` = `1.113.1`.
- **Tamanho do checkout:** ~114,5 MB, 6.108 arquivos.
- **O que é:** uma "stack" de engenharia de IA para agentes de código, distribuída como ~67 skills (`SKILL.md`), comandos, hooks e dezenas de binários auxiliares `gstack-*` (Bun/TypeScript). Cobre ideação, planejamento, revisão de código/design/DX, QA, browser automation, ship/PR, deploy, retros, contexto, iOS, GBrain e manutenção de evals.

## 1. Arquitetura geral

- Cada skill é um diretório na raiz com `SKILL.md` gerado a partir de `SKILL.md.tmpl` (`bun run gen:skill-docs`). O corpo é dividido em `sections/*.md` carregadas sob demanda.
- O `SKILL.md` da raiz é um **roteador** (`gstack`): mapeia o pedido do usuário para a skill certa via uma tabela de regras e "voice triggers".
- Um **preamble compartilhado** (gerado) é injetado em toda skill: executa `bin/gstack-skill-start`, imprime linhas `STATUS` (`SESSION_KIND`, `PROACTIVE`, `QUESTION_TUNING`, `REPO_MODE`, etc.), define o formato de decisão `AskUserQuestion` (brief `D<N>`, ELI10, recomendação, prós/contras, `Net:`), regras de plan mode, voz/estilo, "Claims Need Evidence", "Completion Status Protocol" e telemetria (`gstack-skill-end`).
- Estado persistente fica em `~/.gstack` (via `bin/gstack-paths`), não no repositório do usuário.
- Instalação: `./setup` (bash) ou `.\setup.ps1` no Windows; o instalador compila binários e registra skills/comandos/hooks por host. No Windows exige Git Bash/MSYS, Bun e Node.js.

## 2. Inventário

### 2.1 Contagem

- **67 skills de topo** com `SKILL.md` no checkout (o `packs/skill-packs.json` lista 68 nomes; `/claude-code` não tem diretório próprio neste checkout).
- **75 `SKILL.md` no total** fora de `test/` (67 de topo + roteador raiz + 7 variantes aninhadas).
- `docs/skills.md` fala em "all 63 gstack skills" e 47 deep dives; a contagem real do checkout difere, então trato os números do README como referência do projeto e os contados como fato desta pesquisa.
- Packs: `core` (10, default), `design` (7), `ios` (5), `browser` (6), `release` (9), `ops` (13), `dev-tools` (16), `gbrain` (2), `full` (todos).

### 2.2 Skills de topo por pack

Recursos = nº de arquivos no diretório e subpastas relevantes. Todas as skills têm `SKILL.md` (algumas também `SKILL.md.tmpl` e `sections/`).

#### Core (instalado por padrão)

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| gstack (roteador) | `SKILL.md` | Escolhe a skill gstack certa (planejamento, review, QA, ship, docs, design) | 1 arq.; roteador raiz |
| office-hours | `office-hours/` | YC Office Hours: modo Startup (produto/demanda) e modo Builder (ideia → design doc) | 26 arq.; `sections/` |
| autoplan | `autoplan/` | Pipeline de auto-review de planos/RFCs: CEO → design → DX → eng | 33 arq.; `bin/`, `sections/` |
| plan-ceo-review | `plan-ceo-review/` | Revisão de plano em modo CEO/founder; 4 modos de escopo | 10 arq.; `bin/`, `sections/` |
| plan-eng-review | `plan-eng-review/` | Trava arquitetura, fluxo de dados, edge cases e testes antes de codar | 8 arq.; `sections/` |
| review | `review/` | Revisão pré-landing de diff/branch/PR; corrige o óbvio e pergunta o resto | 34 arq.; `references/`, `sections/`, `specialists/` (12 especialistas) |
| qa | `qa/` | Testa site/API/CLI/jobs/workers/webhooks, reproduz, corrige e re-verifica | 26 arq.; `references/`, `sections/`, `templates/` |
| gstack-ship | `ship/` | Merge da base, testes, painel de review, docs, VERSION/CHANGELOG, push + PR | 44 arq.; `sections/` |
| careful | `careful/` | Guardrails para comandos destrutivos (advisory sem hooks) | 5 arq.; `bin/` |
| freeze | `freeze/` | Restringe edições a um diretório | 4 arq.; `bin/` |
| unfreeze | `unfreeze/` | Remove a fronteira do freeze | 2 arq. |
| gstack-upgrade | `gstack-upgrade/` | Atualiza a instalação gstack (sempre habilitada) | 18 arq.; `migrations/` |

#### Design

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| design-consultation | `design-consultation/` | Pesquisa o espaço e propõe sistema de design completo, preview de fontes/cores | 6 arq.; `sections/` |
| design-html | `design-html/` | Gera HTML/CSS "Pretext-native" de produção a partir de um design aprovado | 14 arq.; `sections/`, `vendor/` |
| design-motion | `design-motion/` | Anima UI em código ou transforma design aprovado em loop MP4/GIF | 12 arq.; `sections/` |
| design-review | `design-review/` | QA visual em site ao vivo, ~80 itens, corrige e re-testa | 15 arq.; `sections/`, `templates/` |
| design-shotgun | `design-shotgun/` | Gera variantes de design, abre board de comparação, itera com feedback | 9 arq.; `assets/`, `sections/` |
| design-taste | `design-taste/` | Mede URL/screenshot em espécime de tokens de design e exporta DESIGN.md | 2 arq. |
| plan-design-review | `plan-design-review/` | Revisão de plano com olhar de designer; nota 0-10 por dimensão | 8 arq.; `sections/` |

#### iOS

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| ios-qa | `ios-qa/` | QA em iPhone/iPad real via túnel USB CoreDevice + StateServer | 45 arq.; `daemon/`, `docs/`, `scripts/`, `sections/`, `templates/` |
| ios-fix | `ios-fix/` | Corrige bug iOS de forma autônoma (reproduz → corrige → rebuilda → verifica) | 3 arq.; `sections/` |
| ios-design-review | `ios-design-review/` | Auditoria visual HIG em dispositivo real | 3 arq.; `sections/` |
| ios-clean | `ios-clean/` | Remove DebugBridge SPM e fios `#if DEBUG` | 3 arq.; `sections/` |
| ios-sync | `ios-sync/` | Regenera o debug bridge/accessors contra templates upstream | 3 arq.; `sections/` |

#### Browser

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| browse | `browse/` | Dirige browser real: abre páginas, clica, screenshot, console | 367 arq.; `bin/`, `scripts/`, `sections/`, `src/`, `test/` |
| open-gstack-browser | `open-gstack-browser/` | Lança o Chromium próprio do gstack com sidebar embutida | 2 arq. |
| pair-agent | `pair-agent/` | Pareia agente remoto (OpenClaw/Codex/Cursor/Hermes) com o browser local | 3 arq.; `sections/` |
| scrape | `scrape/` | Extrai dados de página via browser (sessão real logada) | 2 arq. |
| setup-browser-cookies | `setup-browser-cookies/` | Importa cookies do Chromium real para a sessão headless | 2 arq. |
| skillify | `skillify/` | Codifica o último `/scrape` bem-sucedido em browser-skill permanente | 3 arq.; `sections/` |

#### Release

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| build-check | `build-check/` | Roda typecheck/lint/build/testes escolhidos pelo ship até ficar verde | 2 arq. |
| canary | `canary/` | Monitoramento pós-deploy no browser (erros, performance, falhas) | 3 arq.; `sections/` |
| document-release | `document-release/` | Auditoria de docs a cada ship; gaps não resolvidos são reportados | 8 arq.; `sections/` |
| land-and-deploy | `land-and-deploy/` | Merge do PR, espera CI/deploy e verifica saúde em produção | 12 arq.; `sections/` |
| landing-report | `landing-report/` | Dashboard read-only da fila de ship/versões por workspace | 3 arq.; `sections/` |
| merge-queue | `merge-queue/` | Ranqueia PRs por quem pode landar e quem desbloqueia o resto | 3 arq.; `sections/` |
| modernize | `modernize/` | Traz PR antigo para a base atual e decide MODERNIZE/REWORK/CLOSE | 3 arq.; `sections/` |
| setup-deploy | `setup-deploy/` | Configura deploy para o `/land-and-deploy` | 3 arq.; `sections/` |

#### Ops

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| benchmark | `benchmark/` | Detecta regressão de performance web (load, Core Web Vitals, recursos) | 5 arq.; `sections/` |
| benchmark-models | `benchmark-models/` | Benchmark cross-model de skills (Claude/GPT/Gemini etc.) | 2 arq. |
| captain | `captain/` | Controla uma "crew" de agentes: lanes mandam READY; controller faz merge trains, digest e flaky-fix | 21 arq.; `sections/`, `templates/` |
| ci-audit | `ci-audit/` | Audita GitHub Actions: velocidade, caminho crítico, gasto, cache, concorrência | 4 arq.; `templates/` |
| complexity-killer | `complexity-killer/` | Rankeia simplificações seguras em CI/hooks/regras/docs (read-only) | 2 arq. |
| context-restore | `context-restore/` | Restaura contexto de trabalho salvo | 5 arq.; `sections/` |
| context-save | `context-save/` | Salva checkpoint de contexto (git state, decisões, trabalho restante) | 2 arq. |
| eval-plan | `eval-plan/` | Pré-registra eval pago, dry-run grátis, piloto de 3 itens e aprovação de gasto | 3 arq.; `sections/` |
| health | `health/` | Dashboard de qualidade: typecheck, lint, testes e código morto em score 0-10 | 3 arq.; `sections/` |
| learn | `learn/` | Gerencia aprendizados de projeto e "taste" | 6 arq.; `sections/` |
| retro | `retro/` | Retrospectiva semanal de engenharia (time-aware, streaks, tendências) | 6 arq.; `sections/` |
| runaway-stopper | `runaway-stopper/` | Observa gasto/stall de threads e subagentes; para ou rotaciona com segurança | 4 arq.; `templates/` |
| ubicloud | `ubicloud/` | Roda suite/build/eval em VM efêmera Ubicloud com reaper e watchdog | 3 arq.; `sections/` |

#### Dev-tools

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| codex | `codex/` | Wrapper do OpenAI Codex CLI em 3 modos (review, challenge, consult) | 10 arq.; `sections/` |
| deslop-shared-libs | `deslop-shared-libs/` | Encontra utilitários duplicados e sugere deduplicação (report-only) | 2 arq. |
| devex-review | `devex-review/` | Auditoria ao vivo de developer experience (TTHW, atrito, docs) | 3 arq.; `sections/` |
| diagram | `diagram/` | Inglês ou mermaid → triplet: fonte, `.excalidraw` editável, SVG+PNG | 2 arq. |
| digital-twin | `digital-twin/` | Testes E2E de APIs externas/webhooks/OAuth/billing/email com fakes locais | 4 arq.; `references/` |
| document-generate | `document-generate/` | Gera documentação Diataxis ausente a partir do código | 3 arq.; `sections/` |
| guard | `guard/` | Modo segurança total: avisos destrutivos + edição restrita a diretório | 2 arq. |
| make-pdf | `make-pdf/` | Markdown → PDF de publicação (margens, TOC, capa); `--to html|docx` | 67 arq.; `src/`, `test/` |
| plan-devex-review | `plan-devex-review/` | Revisão de plano focada em DX (API/CLI/SDK, erros, onboarding) | 9 arq.; `sections/` |
| plan-tune | `plan-tune/` | Auto-ajuste da sensibilidade de perguntas + perfil do desenvolvedor | 3 arq.; `sections/` |
| port | `port/` | Planeja fatias de migração grandes, com gates de paridade e testes isolados | 8 arq.; `references/`, `templates/` |
| qa-only | `qa-only/` | Reporta bugs de browser/API/CLI/jobs/workers/webhooks sem editar código | 8 arq.; `sections/` |
| spec | `spec/` | Intento vago → spec executável em 5 fases; pode abrir issue no GitHub | 6 arq.; `sections/` |
| test-audit | `test-audit/` | Acha testes de baixo valor/duplicados e o código só-de-teste que mantêm | 3 arq.; `sections/` |
| write-skill | `write-skill/` | Escreve ou enxuga uma skill sem bloat (níveis, edit ladder, dietas) | 4 arq.; `references/`, `sections/` |

#### GBrain

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| setup-gbrain | `setup-gbrain/` | Instala CLI gbrain, inicializa brain PGLite/Supabase, registra MCP e trust | 15 arq.; `sections/` |
| sync-gbrain | `sync-gbrain/` | Mantém gbrain atualizado e atualiza a orientação de busca em CLAUDE.md/AGENTS.md | 3 arq.; `sections/` |

### 2.3 Variantes aninhadas (não fazem parte dos packs padrão)

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| gstack (roteador raiz) | `SKILL.md` | Roteia o pedido para a skill gstack certa | 1 arq. |
| hackernews-frontpage | `browser-skills/hackernews-frontpage/` | Exemplo de browser-skill: raspa a front page do HN | 1 arq. |
| gstack (Capy) | `capy/skill/gstack/` | Variante de instalação/uso em Capy e Claude Code | 1 arq. |
| gstack-openclaw-office-hours | `openclaw/skills/gstack-openclaw-office-hours/` | Office hours em OpenClaw | 1 arq. |
| gstack-openclaw-ceo-review | `openclaw/skills/gstack-openclaw-ceo-review/` | CEO review em OpenClaw | 1 arq. |
| gstack-openclaw-retro | `openclaw/skills/gstack-openclaw-retro/` | Retro em OpenClaw | 1 arq. |
| gstack-plan | `qm/sandbox/skills/gstack-plan/` | Variante "plan" para QM | 1 arq. |
| gstack-review | `qm/sandbox/skills/gstack-review/` | Variante "review" para QM | 1 arq. |

### 2.4 Comandos

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| gstack-setup | `plugins/gstack/commands/gstack-setup.md` | Instala/repara skills, binários e hooks no diretório Claude (`~/.claude/skills/gstack`), com prelúdio de resolução de `INSTALL_DIR` | Comando de plugin Claude Code; 217 linhas |
| `/gstack-<skill>` | gerado no install em `~/.config/opencode/commands/gstack-*.md` (OpenCode) | Um comando por skill instalada; frontmatter `agent: build`, `subtask: false`; corpo "Load the `<skill>` skill with the skill tool… `$ARGUMENTS`" | Escrito por `write_opencode_commands` no `setup` |
| `/<skill>` (Claude) / `$<skill>` (Codex) | derivado das skills | Slash commands do Claude Code e menções `$` no Codex | Sem arquivos de comando separados |

### 2.5 Agentes

| Nome | Caminho | Descrição | Recursos |
|---|---|---|---|
| gstack (interface Codex) | `agents/openai.yaml` | Metadados de interface (`display_name`, `short_description`, `default_prompt`, `allow_implicit_invocation`) | 1 YAML |

Não há **definições de subagentes** no repositório. Skills despacham subagentes dinamicamente (ex.: `review` com `--army` usa 12 especialistas em `review/specialists/*.md`, `ship` despacha auditorias, `plan-design-review` usa uma voz externa do Claude). Esses especialistas são arquivos de referência, não configs de agente.

### 2.6 Hooks

Claude Code (`hosts/claude/hooks/`, 11 hooks TS + shims):

| Hook | Evento | Função |
|---|---|---|
| destructive-guard-hook | PreToolUse Bash/PowerShell | Roda o check do `/careful` em toda sessão; `ask`/`deny` para comandos destrutivos |
| freeze-precheck | PreToolUse (helper) | Acelera o `check-freeze.sh` quando há fronteira de freeze |
| skill-route-hook | UserPromptSubmit | (opt-in) sugere a skill que casa com o prompt via `triggers:` |
| skill-contract-stop-hook | Stop | (opt-in) bloqueia uma vez se a skill terminou sem os outputs do contrato |
| question-preference-hook | PreToolUse AskUserQuestion | Aplica preferências never-ask/always-ask/auto-decide |
| question-log-hook | PostToolUse AskUserQuestion | Registra perguntas e escolhas para o `/plan-tune` |
| auq-error-fallback-hook | PostToolUse AskUserQuestion | Lembra o modelo do fallback em prosa quando a AUQ falha |
| ceo-review-gate | Stop/SubagentStop | (opt-in) gate do `/plan-ceo-review` |
| autoplan-stop-gate | Stop/PreToolUse Bash | (opt-in) gate de publicação de fases do `/autoplan` |
| timeline-stop-hook | Stop | Fecha entradas "started" órfãs na timeline |
| memorable-user-prompt-hook | UserPromptSubmit | Ponte mediada para o CLI de terceiros `memorable` |

Codex (`hosts/codex/hooks/`): `codex-destructive-guard-hook`, `codex-freeze-hook`, `codex-skill-contract-stop-hook`, `codex-skill-route-hook`.

O plugin Claude (`.claude-plugin/marketplace.json`, `plugins/gstack/`) registra um hook `SessionStart` (`scripts/session-start.sh`) e o comando `gstack-setup`.

### 2.7 Ferramentas/scripts auxiliares

- `bin/` com ~190 executáveis `gstack-*` (Bun/TS na maioria): `gstack-skill-start/end/load`, `gstack-paths`, `gstack-config`, `gstack-doctor`, `gstack-pr-wait`, `gstack-review-*`, `gstack-ship-*`, `gstack-brain-*`, `gstack-ios-qa-*`, `gstack-models`, `gstack-harness`, `gstack-uninstall` etc.
- `lib/` com módulos TypeScript (state-root, question-registry, design-lint, merge-train, port, pregate, repo-trap, test-impact, voice-preview etc.).
- `scripts/` com geradores/resolvers (`gen-skill-docs.ts`, `resolvers/*.ts`), runners de teste e evals.
- `browse/` (browser headless próprio em Bun + Playwright), `make-pdf/`, `design/`, `extension/`, `supabase/`.

## 3. Compatibilidade com OpenCode

**Ponto importante: o OpenCode já é um host suportado (experimental) do próprio gstack.** Existe `hosts/opencode.ts`, e `./setup --host opencode` instala skills e comandos para OpenCode. Não é um porte do zero.

### 3.1 O que o host OpenCode já faz

- `hosts/opencode.ts`: tier `experimental`; capabilities `toolExecution: true`, `questions: 'native'`, `planMode: true`, `delegation: true`, `browser: true`, `safetyHooks: 'advisory'`.
- `globalRoot`: `~/.config/opencode/skills/gstack` (no Windows desta máquina: `C:\Users\Dell\.config\opencode\skills\gstack`).
- Reescreve caminhos `~/.claude/skills/gstack` → `~/.config/opencode/skills/gstack`, `.claude/skills` → `.opencode/skills`.
- Frontmatter em modo **allowlist**: mantém apenas `name` e `description`; remove `allowed-tools`, `triggers`, `hooks`, `contract`, `preamble-tier`, `version`.
- Reescreve `AskUserQuestion` para a ferramenta `question` do OpenCode (glossário no preamble). Para `ExitPlanMode`: "tell the user the plan is ready and wait instead".
- `./setup --host opencode` escreve comandos em `~/.config/opencode/commands/gstack-*.md`, com `agent: build` e `subtask: false`, porque sem o arquivo de comando o `/<skill>` do OpenCode cai no agente `plan` e falha ("Task cancelled").
- O runtime root do OpenCode ganha links extras: `qa/templates`, `qa/references`, `design/dist`, `design/assets`, `make-pdf/dist`, `review/specialists`, `design-html/vendor`, `extension` etc.

### 3.2 Mapeamento de ferramentas

| Usado pelas skills | OpenCode equivalente | Observação |
|---|---|---|
| Bash | `shell`/`bash` | ok |
| Read / Write / Edit | `read` / `write` / `edit` | ok |
| Grep / Glob | `grep` / `glob` | ok |
| WebSearch | `websearch` | ok (12 skills usam) |
| AskUserQuestion | `question` | mapeado pelo host; em subagentes como eu não há `question`, e as skills têm fallback em prosa |
| Skill tool | `skill` | ok |
| Agent (subagente) | `subagent` (`general`/`explore`) via `task` | aproximado: não há tipos "Plan" nem "Explore" idênticos do Claude; o host marca `delegation: true` |
| WebFetch | `webfetch` | as skills não usam WebFetch |
| NotebookEdit | — | só aparece como matcher de hook, não como tool de skill |
| Bash(~/.claude/skills/...:*) | — | sintaxe de permissão do Claude; é removida do frontmatter no OpenCode |
| TodoWrite/Task/TaskCreate | `todowrite`/`task` | **não são usados pelas skills** (0 ocorrências de TodoWrite/Task tool nos SKILL.md) |

### 3.3 O que não tem equivalente no OpenCode

1. **Hooks de enforcement.** O OpenCode não recebe nenhum hook do gstack (`docs/skill-routing-and-contracts.md`: "OpenCode, Cursor and other hosts | no | no | no"). Portanto:
   - `/careful`, `/freeze`, `/guard`, `/unfreeze` são **advisory**: não bloqueiam comandos nem edições fora da fronteira. O texto renderizado diz "not enforced on OpenCode; advisory, not blocked".
   - Gates opt-in (`ceo-review-gate`, `autoplan-stop-gate`), `skill_contracts`, `skill_routing`, logging/preferência de perguntas do `/plan-tune` e fechamento de timeline não rodam.
   - O `/plan-tune` no OpenCode fica no modo observacional, sem `AUTO_DECIDE` automático.
2. **`ExitPlanMode`.** Não existe ferramenta equivalente; o host instrui a avisar que o plano está pronto e esperar o usuário.
3. **Contexto dinâmico `!`cmd`` no corpo do SKILL.md.** Em hosts que implementam esse recurso (Claude Code) a linha roda antes do modelo ler; onde não há, o próprio texto da skill manda rodar o comando manualmente ("If the line above is not the start output, run this once"). Isso aumenta o custo/atrito de cada skill no OpenCode.
4. **Plan mode semântico do Claude Code** (restrições e exceções de plano, "PLAN MODE EXCEPTION"). O OpenCode tem plan mode, mas a semântica de ferramentas difere.
5. **Variantes MCP `mcp__*__AskUserQuestion`** e ferramentas exclusivas de outros harnesses (Capy `tools.subagent.stop`, `thread.get`; Codex `spawn_agent`/`wait_agent`).
6. **Aside browser** (macOS 15+) e o Chromium empacotado do gstack: o host OpenCode tem `browser: true`, mas na prática depende de compilar/rodar o browser próprio (Bun/Playwright) ou do Aside no macOS.

### 3.4 O que precisa de adaptação

- **Caminho de instalação e estado:** o install é global (`~/.config/opencode`), não no projeto; estado em `~/.gstack`. Para um workspace como NorteEco, isso é uma decisão (global vs `--team`).
- **Modelo:** `defaultModel: 'claude'`; o preamble gera o "Model-Specific Behavioral Patch (claude)" mesmo no OpenCode. Com outro modelo, o patch é texto genérico, não um erro, mas vale revisar.
- **Tamanho:** os SKILL.md são grandes (design-review 76,6 KB; codex 30,6 KB; browse 29,9 KB; office-hours/QA/review ~10 KB). O README cita ~2.207 tokens de frontmatter passivo só no Core-10; carregar a skill inteira custa muito mais. Instalar os 67 é inviável em contexto.
- **Binários auxiliares:** as skills chamam `~/.config/opencode/skills/gstack/bin/gstack-*`; isso exige Bun e o runtime root completo no PATH/lugar certo. No Windows, o setup exige Git Bash/MSYS além de Bun e Node.

## 4. Dependências

**De sistema/instalação**
- Git.
- Bun ≥ 1.4.2 (`package.json engines`); o setup recusa Bun < 1.3.3 e pode instalar uma build pinada com `--yes`/`GSTACK_INSTALL_BUN=1`.
- Node.js no Windows.
- Git Bash/MSYS no Windows (o `setup.ps1` apenas localiza Git Bash, Bun e Node e executa `./setup`).
- `gh`/`glab` para fluxos de PR (ship, land-and-deploy, merge-queue, modernize, retro).
- `ffmpeg` para export de motion (`design-motion` checa `GSTACK_FFMPEG`/`ffmpeg`).

**npm (Bun) do repositório:** `@anthropic-ai/sdk`, `@babel/parser`, `@huggingface/transformers`, `@ngrok/ngrok`, `cross-spawn`, `diff`, `html-to-docx`, `html-to-vdom`, `image-size`, `marked`, `playwright`, `sharp`, `socks`, `xterm`, `xterm-addon-fit`. Dev: `@anthropic-ai/claude-agent-sdk`, `@types/bun`, `typescript`.

**Externas por skill/família**
- Browser: Aside (macOS 15+) ou Chromium/Playwright próprio; Chrome/Chromium/Brave/Edge/Opera para importar cookies.
- Design: binário `design/dist` + chave OpenAI (`OPENAI_API_KEY`) ou Gemini (`GEMINI_API_KEY`); OpenAI para `design-shotgun` fora do Codex.
- Segunda opinião: Codex CLI e/ou Claude Code CLI autenticados.
- Memória: gbrain (PGLite local ou Supabase), opcional.
- iOS: macOS + Xcode + iPhone/iPad físico; sem isso, as 5 skills ios-* não funcionam.
- Capy: `captain`, `runaway-stopper` (e partes de `ship`, `document-release`, `modernize`, `eval-plan`) dependem das ferramentas de thread/subagente da Capy.
- Ubicloud: conta/CLI e credenciais da Ubicloud.
- Deploy: plataforma detectada (Fly.io, Render, Vercel, Netlify, Heroku/Railway, GitHub Actions).
- Supabase para o gbrain; telemetria é opt-in.

## 5. Redundâncias e sobreposições

- **Família de review:** `review`, `qa`, `qa-only`, `build-check`, `codex`, `plan-eng-review`, `plan-design-review`, `plan-devex-review`, `design-review`, `devex-review`, `autoplan`. Há sobreposição deliberada (planejar vs. auditar ao vivo vs. corrigir vs. reportar). O `autoplan` orquestra as revisões de plano; o `review` faz o diff.
- **Browser:** `browse`, `scrape`, `skillify`, `open-gstack-browser`, `pair-agent`, `setup-browser-cookies` compartilham o mesmo driver e setup; o `browse` é a base.
- **Ship/release:** `gstack-ship`, `land-and-deploy`, `merge-queue`, `landing-report`, `modernize`, `canary`, `document-release` cobrem etapas diferentes do mesmo ciclo, com sobreposição de git/PR.
- **Segurança/escopo:** `careful` ⊂ `guard`; `freeze`/`unfreeze` ⊂ `guard`.
- **QA:** `qa` vs `qa-only` (corrige vs só reporta) é um par intencional.
- **iOS:** `ios-qa`/`ios-fix`/`ios-design-review`/`ios-sync`/`ios-clean` compartilham o DebugBridge.
- **GBrain:** `setup-gbrain` vs `sync-gbrain` (instalar vs manter).
- **Plan reviews:** `plan-ceo-review` + `plan-eng-review` + `plan-design-review` + `plan-devex-review` são reempacotados pelo `autoplan`.
- **Catálogo gigante:** 67 skills com descrições longas e "Use for:" competindo pelo roteamento do modelo; o próprio projeto criou o roteador e mediu que só 4 core valem auto-invocação por padrão.

## 6. Recomendação item a item

Contexto assumido: OpenCode no Windows, workspace NorteEco com dois apps web (Next.js/Prisma/Supabase/Vercel), sem sinais de macOS/Xcode, Capy, Ubicloud, Aside ou gbrain neste ambiente. Verdictos:

- **Instalar** = copiar/adaptar e usar já, com valor claro.
- **Adaptar** = funciona, mas depende de recurso externo ou precisa de ajuste.
- **Descartar** = específica de outro ambiente/harness ou custo/benefício ruim agora.

### Core

| Item | Recomendação | Motivo |
|---|---|---|
| office-hours | Instalar | Ideação/validação conceitual; não depende de hooks. Útil para decisões de produto. |
| autoplan | Instalar | Orquestra revisões de plano; funciona melhor se as plan-*-review estiverem presentes. |
| plan-ceo-review | Instalar | Revisão de escopo/estratégia, sem dependência externa. |
| plan-eng-review | Instalar | Arquitetura/edge cases/testes antes de codar; alta utilidade. |
| review | Adaptar | Excelente valor; `--army` usa subagente `Agent` (mapear para subagent general/explore) e `WebSearch`. O gate de contrato não roda sem hook. |
| qa | Adaptar | Depende de browser (Aside/Chromium) para a parte web; partes API/CLI/job/webhook funcionam sem. |
| gstack-ship | Adaptar | Assume convenções gstack (VERSION/CHANGELOG, `gh`, fila de workspace) e usa subagentes; ajustar ao fluxo do NorteEco antes. |
| careful | Instalar (advisory) | Útil como checklist, mas no OpenCode não bloqueia nada; complementar com permissões do OpenCode. |
| freeze / unfreeze | Adaptar | Sem hooks não restringe edição de verdade; o `freeze/bin` pode ser chamado manualmente, mas o valor é limitado. |
| gstack-upgrade | Adaptar | Só faz sentido se gstack estiver instalado de verdade e com o host OpenCode registrado. |

### Design

| Item | Recomendação | Motivo |
|---|---|---|
| design-consultation | Adaptar | Precisa do binário de design + chave OpenAI/Gemini e browser para previews. |
| design-html | Adaptar | Gera HTML/CSS; preview depende de browser; `vendor/` é parte do runtime. |
| design-motion | Adaptar | Exige ffmpeg e browser; em Windows nativo a captura pode não rodar (o texto diz que captura precisa WSL/macOS/Linux). |
| design-review | Adaptar | Muito valiosa para os apps web, mas 76 KB e browser-dependente. |
| design-shotgun | Adaptar | Precisa de chave OpenAI (ou `$imagegen` no Codex) e browser. |
| design-taste | Adaptar | Medição de URL/screenshot via design binary; útil para DESIGN.md. |
| plan-design-review | Instalar | Revisão de plano de design; browser só opcional para mockups. |

### iOS

| Item | Recomendação | Motivo |
|---|---|---|
| ios-qa | Descartar | macOS + Xcode + iPhone real; não há equivalente no ambiente. |
| ios-fix | Descartar | idem. |
| ios-design-review | Descartar | idem. |
| ios-clean | Descartar | idem. |
| ios-sync | Descartar | idem. |

### Browser

| Item | Recomendação | Motivo |
|---|---|---|
| browse | Adaptar | Núcleo de 367 arquivos; no Windows sem Aside cai no browser próprio, que precisa ser compilado com Bun/Playwright. |
| open-gstack-browser | Adaptar | Só faz sentido depois de o browser próprio estar construído. |
| pair-agent | Descartar | Ponte remota entre agentes/browser; nicho, depende do browser próprio. |
| scrape | Adaptar | Útil para pesquisa, mas depende do browse. |
| setup-browser-cookies | Adaptar | Importa cookies de Chromium no Windows; depende do browse. |
| skillify | Adaptar | Só depois de `/scrape` funcionar. |

### Release

| Item | Recomendação | Motivo |
|---|---|---|
| build-check | Instalar | Roda checks/testes até verde; sem browser obrigatório. |
| canary | Adaptar | Monitoramento pós-deploy no browser; requer deploy configurado. |
| document-release | Instalar | Auditoria de docs no ship; funciona sem hooks. |
| land-and-deploy | Adaptar | Específico de merge/deploy (gh + plataforma); configurar para o NorteEco. |
| landing-report | Adaptar | Depende da fila de ship "workspace-aware" do gstack; pode não refletir o NorteEco. |
| merge-queue | Instalar | Inventário read-only de PRs; útil com `gh`. |
| modernize | Instalar | Trabalho com PRs antigos via git/gh; pouco dependente de host. |
| setup-deploy | Adaptar | Só se o fluxo de deploy for adotado. |

### Ops

| Item | Recomendação | Motivo |
|---|---|---|
| benchmark | Adaptar | Precisa de browser para medir páginas. |
| benchmark-models | Descartar | Manutenção de modelos do gstack; exige providers/CLIs e não agrega ao dia a dia. |
| captain | Descartar | Específica de Capy (threads/subagentes, merge trains). |
| ci-audit | Instalar | Auditoria estática de GitHub Actions; útil se houver CI. |
| complexity-killer | Instalar | Auditoria read-only de simplificação; boa higiene. |
| context-restore | Instalar | Retomar trabalho entre sessões; útil no OpenCode. |
| context-save | Instalar | Checkpoint de contexto; útil no OpenCode. |
| eval-plan | Descartar | Manutenção de evals pagos do gstack; nicho. |
| health | Instalar | Dashboard de typecheck/lint/testes/código morto; genérico. |
| learn | Instalar | Aprendizados de projeto; funciona com estado local. |
| retro | Instalar | Retrospectiva via git log; útil para times. |
| runaway-stopper | Descartar | Depende das ferramentas de subagente da Capy. |
| ubicloud | Descartar | Exige conta/CLI Ubicloud; sem ganho local. |

### Dev-tools

| Item | Recomendação | Motivo |
|---|---|---|
| codex | Adaptar | Só se o Codex CLI estiver instalado/autenticado; é wrapper de segunda opinião. |
| deslop-shared-libs | Instalar | Análise de duplicação; útil em dois apps que compartilham libs. |
| devex-review | Adaptar | Auditoria ao vivo usa browser; pode rodar parcialmente. |
| diagram | Instalar | Gera excalidraw/SVG/PNG; usa o browser só para render. |
| digital-twin | Instalar | Testes E2E de APIs externas com fakes; bom para Supabase/webhooks. |
| document-generate | Instalar | Gera docs Diataxis a partir do código; sem host-specific. |
| guard | Adaptar (advisory) | Sem hooks no OpenCode, é só uma combinação em prosa de careful + freeze. |
| make-pdf | Adaptar | O binário `make-pdf` precisa ser compilado e o render exige browser; sem isso, o valor cai. |
| plan-devex-review | Instalar | Revisão de plano de DX; sem browser obrigatório. |
| plan-tune | Descartar | O valor real vem dos hooks de auto-decide/log, que não rodam no OpenCode. |
| port | Instalar | Planejamento de migração grande; útil e host-agnóstico. |
| qa-only | Adaptar | Mesma dependência de browser do qa, mas parte funcional roda. |
| spec | Instalar | Spec em 5 fases; integra com GitHub issues. |
| test-audit | Instalar | Auditoria de testes; útil. |
| write-skill | Instalar | Meta-skill para escrever skills; útil para a biblioteca do NorteEco. |

### GBrain

| Item | Recomendação | Motivo |
|---|---|---|
| setup-gbrain | Descartar (por ora) | Só se o NorteEco adotar gbrain; instala CLI/MCP e mexe em CLAUDE.md/AGENTS.md. |
| sync-gbrain | Descartar (por ora) | idem. |

### Itens de harness/instalação

| Item | Recomendação | Motivo |
|---|---|---|
| gstack (roteador) | Adaptar | Roteador útil se muitas skills forem instaladas; no OpenCode precisa que os comandos `gstack-*` existam. |
| capy/skill, openclaw/skills, qm/sandbox | Descartar | Variantes de outros harnesses; não fazem sentido no OpenCode. |
| browser-skills/hackernews-frontpage | Descartar | Exemplo de browser-skill; só serve de referência. |
| hooks (Claude/Codex) | Descartar | Sem equivalente no OpenCode; manter apenas como referência de design se um plugin OpenCode for escrito depois. |
| plugin Claude (`plugins/gstack`) | Descartar | Específico de Claude Code. |
| `setup`/`setup.ps1` | Adaptar | Instala globalmente e exige Git Bash/Bun/Node; avaliar antes de rodar.

## 7. Conclusão

gstack é uma biblioteca madura e grande (MIT) de skills de engenharia, com um host OpenCode oficial mas **experimental**. O que ele entrega bem no OpenCode são skills de raciocínio e processo (planejamento, review de plano/diff, spec, docs, testes, contexto, saúde, CI). O que ele perde no OpenCode é a camada de **enforcement** (hooks de segurança/gates/contratos) e as integrações de ambiente (Aside, Capy, iOS, Ubicloud, gbrain). Para o NorteEco, a recomendação é começar pelo subconjunto Core sem browser (`office-hours`, `autoplan`, `plan-ceo-review`, `plan-eng-review`, `review`, `build-check`, `document-release`, `context-save/restore`, `spec`, `write-skill`, `health`), manter `qa/qa-only/browse/design-*` para depois, e descartar o que é de outro ecossistema (iOS, Capy, Ubicloud, hooks).
