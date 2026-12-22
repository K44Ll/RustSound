# Instalação: mattpocock/skills adaptado para OpenCode

- **Fonte:** clone local `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\mattpocock-skills` (commit `6634aff`; sem rede)
- **Destino:** `D:\projects\NorteEco\.opencode\skills`
- **Data:** 2026-12-21
- **Resultado:** 35 skills instaladas, 4 puladas, `agents/openai.yaml` nunca copiado.

## Puladas

| Skill | Motivo |
| --- | --- |
| `retro` (engineering) | O diretório `retro` já existia no destino (skill diferente, de retrospectiva de sprint). Não sobrescrito. |
| `claude-handoff` (in-progress) | Excluída pela regra da tarefa: depende do CLI `claude --bg`; a skill `handoff` cobre a parte portátil. |
| `git-guardrails-claude-code` (misc) | Excluída pela regra da tarefa: baseada em hooks/`settings.json` do Claude Code. |
| `scaffold-exercises` (misc) | Excluída pela regra da tarefa: depende de `pnpm ai-hero-cli` e do formato de cursos do autor. |

Nenhuma outra colisão de nome no destino.

## Instaladas

**Engineering (19):** ask-matt, code-review, codebase-design, diagnosing-bugs, domain-modeling, grill-with-docs, implement, implement-spec, improve-codebase-architecture, pr, prototype, research, setup-matt-pocock-skills, tdd, to-spec, to-tickets, triage, wayfinder, wizard

**Productivity (7):** grill-me, grilling, handoff, teach, to-questionnaire, wait-what, writing-for-agents

**In-progress (8):** ea, loop-me, perfect-docs, setup-ts-deep-modules, software-factory, writing-beats, writing-fragments, writing-shape

**Misc (1):** migrate-to-shoehorn

Arquivos auxiliares preservados junto de cada SKILL.md (ex.: `PHASE-BOUNDARIES.md` do ask-matt, `DEEPENING.md`/`DESIGN-IT-TWICE.md` do codebase-design, `HTML-REPORT.md`, `tests.md`/`mocking.md` do tdd, `template.sh` do wizard, `dependency-cruiser.config.cjs`, formatos do teach/perfect-docs/software-factory).

## Adaptações por skill

| Skill | Adaptações |
| --- | --- |
| ask-matt | Removido `disable-model-invocation` do frontmatter. `/clear` → "start a new session" e `/compact` → "compact the session" em `SKILL.md` e em `PHASE-BOUNDARIES.md` (tabela, árvore de decisão e lista de opções), com ajuste gramatical nas frases afetadas. |
| code-review | Nota de subagentes no topo do corpo. |
| implement-spec | Removido `disable-model-invocation`; nota de subagentes no topo do corpo. |
| research | Nota de subagentes no topo do corpo. |
| grilling | Nota de subagentes no topo do corpo. |
| improve-codebase-architecture | Removido `disable-model-invocation`; nota de subagentes; abertura do HTML via `xdg-open`/`open`/`start` trocada por nota Windows (`start <path>`). |
| ea | Removido `disable-model-invocation`; nota de subagentes no topo do corpo. |
| handoff | Removidos `argument-hint` e `disable-model-invocation`; bloco "Inputs: OpenCode does not substitute arguments - ask the user for what is missing" no topo do corpo. |
| teach | Removidos `argument-hint` e `disable-model-invocation`; bloco "Inputs"; abertura do arquivo de lição anotada com `start <path>` (Windows). |
| loop-me | Removidos `argument-hint` e `disable-model-invocation`; bloco "Inputs". |
| setup-matt-pocock-skills | Removido `disable-model-invocation`; `CLAUDE.md` → `AGENTS.md`, colapsando menções duplicadas ("AGENTS.md e CLAUDE.md" → "AGENTS.md", escolha de arquivo reduzida a um só, seção "Never create a second agent-instructions file"). |
| setup-ts-deep-modules | Removido `disable-model-invocation`; `CLAUDE.md` → `AGENTS.md` no ponteiro de contexto e no critério de conclusão. |
| writing-for-agents | Removido `disable-model-invocation`; `CLAUDE.md` → `AGENTS.md` (description e corpo). |
| Demais 22 skills (grill-with-docs, implement, pr, prototype, tdd, to-spec, to-tickets, triage, wayfinder, wizard, grill-me, to-questionnaire, wait-what, codebase-design, diagnosing-bugs, domain-modeling, perfect-docs, software-factory, writing-beats, writing-fragments, writing-shape, migrate-to-shoehorn) | Apenas remoção de `disable-model-invocation` quando presente. Sem mudanças de corpo. |

Regras aplicadas globalmente, com zero ocorrências: `WebFetch` → `webfetch` (nenhuma skill usava) e `$ARGUMENTS` literal (nenhum arquivo continha o token; o bloco "Inputs" foi aplicado às 3 skills com `argument-hint`).

## Observações residuais

- `writing-for-agents/SKILL-MECHANICS.md` ainda descreve a mecânica de `disable-model-invocation` (model-invoked x user-invoked) do Claude Code. Não estava na lista de substituições da tarefa, então foi mantido como referência.
- `wizard/template.sh` permanece bash por design; a função `open_url` já cobre Windows (`explorer.exe`/`wslview`), então não foi alterada.
- Scripts do repositório não foram executados; nenhum `.env` foi lido; nada em `C:\Users\Dell\.config\opencode` foi alterado.
