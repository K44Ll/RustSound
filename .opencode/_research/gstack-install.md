# Instalação curada: skills do garrytan/gstack

- **Fonte:** `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\garrytan-gstack` (clone raso, commit `fab7520ebf22c2d5fac7dbe51363b72f4098b49c`, VERSION `1.113.1.0`).
- **Destino:** `D:\projects\NorteEco\.opencode\skills`.
- **Licença:** MIT, Copyright (c) 2026 Garry Tan. O texto da licença está em `.opencode/GSTACK-NOTICE.md`; o `NOTICE.md` do repositório também lista trechos derivados de obras Apache-2.0/MIT de terceiros.
- **Data da curadoria:** 2026-12-21.
- **Contexto:** foco SaaS do ecossistema Norte (arquitetura, identidade/SSO, auth, segurança, multi-tenancy, APIs, design system, banco, LGPD, observabilidade, testes, code review) e OpenCode no Windows, onde os hooks do gstack não rodam.

## 1. Critério de seleção

Uma skill entra se atende aos quatro critérios:

1. **Foco Norte:** ajuda a planejar, revisar, testar ou documentar arquitetura, auth/SSO, tenancy, APIs, banco, design system, segurança, qualidade ou docs.
2. **Não redundante:** não repete o que já está na biblioteca (`norte-*`, `code-review`, `to-spec`, `handoff`, `tdd`, `perfect-docs`, `design-system`, `ui-ux-pro-max`, `supabase`, `webapp-testing`, `writing-for-agents` etc.) nem o que vem dos plugins superpowers/mattpocock/vercel/anthropics.
3. **Funciona sem hooks:** o valor principal é raciocínio/processo textual; gates do gstack viram checklists consultivos.
4. **Vale sem o runtime:** a skill continua útil sem os binários `gstack-*`, ou o método é a parte valiosa e os helpers são só apoio.

Também evitei skills que são basicamente um invólucro de binário do gstack (`ci-audit`, `complexity-killer`, `port`, `context-save`, `context-restore`, `build-check`) e skills de browser/dispositivo (iOS, design ao vivo, QA web).

## 2. Selecionadas (12)

Todas foram copiadas de `<skill>/SKILL.md` no clone. A coluna "suporte" lista só os arquivos citados que acompanham a skill; `.tmpl`, `manifest.json`, `bin/`, testes e variantes de outros hosts ficaram de fora.

| # | Skill | Caminho original | Por que | Suporte copiado |
|---|-------|------------------|---------|-----------------|
| 1 | `plan-eng-review` | `plan-eng-review/SKILL.md` | Revisão de plano de engenharia: trava arquitetura, fluxo de dados, edge cases e testes antes de codar. É o ponto de entrada mais alinhado a arquitetura/APIs/banco/multi-tenancy. | `sections/review-sections.md` |
| 2 | `plan-design-review` | `plan-design-review/SKILL.md` | Revisão de plano com olhar de designer: completude de decisões de UI/UX, estados, acessibilidade, sistema de design. Complementa `norte-design-system` e `design-system` sem repetir tokens. | `sections/review-sections.md` |
| 3 | `plan-devex-review` | `plan-devex-review/SKILL.md` | Revisão de DX de plano: API/SDK/CLI, mensagens de erro, onboarding, TTHW. Serve a APIs e integrações do ecossistema. | `sections/review-sections.md`, `dx-hall-of-fame.md` |
| 4 | `review` | `review/SKILL.md` | Revisão pré-landing de diff/branch/PR com especialistas em segurança, contrato de API, migração de dados, testes, confiabilidade e máquinas de estado. É mais profunda que `code-review` (dois eixos) e complementa `norte-code-review`. | `checklist.md`, `design-checklist.md`, `gate-integrity.md`, `greptile-triage.md`, `TODOS-format.md`, `references/blocker-gate.md`, `references/secondary-flows.md`, `references/specialist-dispatch.md`, `sections/{plan-completion,full-workflow,review-army,edge-case-audit,shared-code-reuse}.md`, `specialists/*.md` (12) |
| 5 | `spec` | `spec/SKILL.md` | Interrogatório em 5 fases que produz spec executável com contexto, estado atual, schema/API, critérios de aceitação, plano de teste e rollback. Diferente de `to-spec` (síntese sem entrevista) e de `create-prd` (produto). | `sections/gate-and-file.md` |
| 6 | `test-audit` | `test-audit/SKILL.md` | Varredura de valor de testes: acha testes duplicados/tautológicos e o código que só existe para eles, com cartões de aposentadoria e evidência. Complementa `tdd` e `norte-testing`. | — |
| 7 | `digital-twin` | `digital-twin/SKILL.md` | E2E determinístico de APIs externas, webhooks, OAuth, billing, e-mail e workers com fakes locais contract-checked. Diretamente útil para SSO/auth/webhooks/Supabase sem chaves vivas. | `references/tool-recipes.md`, `references/contract-honesty.md` |
| 8 | `deslop-shared-libs` | `deslop-shared-libs/SKILL.md` | Acha utilitários duplicados e oportunidades de shared lib em trabalho recente. Útil para dois apps que compartilham código. | — |
| 9 | `document-generate` | `document-generate/SKILL.md` | Gera documentação Diataxis (referência, explicação, how-to, tutorial) a partir do código. Serve a docs de arquitetura e APIs. | — |
| 10 | `document-release` | `document-release/SKILL.md` | Auditoria de docs a cada release: cobertura por blast radius, CHANGELOG, consistência entre docs e TODOS. Complementa `norte-release`. | `sections/audit-scope.md`, `sections/release-body.md` |
| 11 | `health` | `health/SKILL.md` | Dashboard de qualidade: typecheck, lint, testes e código morto em score 0-10 com histórico e tendência. É observabilidade de qualidade, não de produção. | — |
| 12 | `diagram` | `diagram/SKILL.md` | Inglês/mermaid → fonte Mermaid + `.excalidraw` editável. Diagramas de arquitetura e fluxo de auth/tenancy. O render SVG/PNG original depende do browser do gstack e foi marcado como indisponível. | — |

### 2.1 Adaptações aplicadas

Mecânicas, em todas:

- Frontmatter reduzido a `name` + `description` (saíram `allowed-tools`, `triggers`, `preamble-tier`, `version`; não havia `argument-hint`, `disable-model-invocation` nem `model`). O sufixo `(gstack)` saiu das descrições; em `plan-design-review` também saiu a referência a `/design-review` (não instalada); em `diagram` a descrição não promete mais SVG/PNG.
- Removidos os blocos de preamble compartilhado (`Shared preamble`, `Preamble (run first/after scope gate)`, `Claims Need Evidence`, `Ground Rules`, `Completion Status & Questions`), a telemetria (`gstack-skill-start/end`) e as instruções de `./setup`/`/gstack-upgrade`.
- `AskUserQuestion` → `question`; `WebFetch` → `webfetch`; `TodoWrite` → `todowrite` (não havia `WebFetch`/`TodoWrite` nas selecionadas).
- Linhas `!`cmd``, quando sobravam, viraram "Run this command manually with the shell tool".
- Caminhos de arquivos de apoio que existem localmente foram reescritos para `.opencode/skills/<skill>/...`; chamadas a `bin/gstack-*` ficaram como estão, com a nota de indisponibilidade.
- Nota no topo de cada SKILL.md: hooks do gstack não rodam no OpenCode (gates consultivos), instalação local (sem marketplace/instalador), helpers indisponíveis, `ExitPlanMode` sem equivalente (avisar o plano e esperar), `CLAUDE.md` → `AGENTS.md`, e `/gstack-*` cruzados não instalados.

Específicas:

- `digital-twin`: o gate obrigatório de `gstack-e2e-receipt` foi reescrito para rodar a suíte de twins diretamente e exigir cobertura de todos os serviços, ≥1 cenário com 0 falhas e 0 violações de contrato; a linha `E2E_RECEIPT:` deixa de ser exigida.
- `document-generate`: o passo de redaction por `gstack-redact` virou um grep mínimo de padrões de segredo (com aviso de que não é um scanner completo).
- `document-release`: o parágrafo de sessão "spawned" que dependia do echo do runtime virou orientação para subagente (seguir instruções do chamador; sem `question`, escolher a opção recomendada e registrar).
- `health`: detecção do stack agora é manual (`package.json`, CI, AGENTS.md); o histórico passou para `.opencode/health/health-history.jsonl`; o campo `gbrain` fica `null` (helper ausente).
- `test-audit`: o caminho de relatório em `$GSTACK_STATE_ROOT` virou `${TMPDIR:-/tmp}/test-audit-<data>.md`; o seed plan via helper foi removido (se houver um plano de eng-review no repo, usa-se opcionalmente).
- `review`: nota para mapear `Agent` → `subagent` (general/explore) quando disponível, ou fazer o passe inline.
- `deslop-shared-libs`: nota para usar git read-only simples no lugar do `gstack-safe-git`.
- `diagram`: descrição ajustada para não prometer SVG/PNG quando o renderer não existe.

Nomes de diretório **não** colidiram com a biblioteca existente na hora da instalação, então nenhum recebeu prefixo `gstack-`. Se uma skill homônima for instalada depois, a regra é renomear para `gstack-<nome>` e ajustar o `name` do frontmatter.

## 3. Não selecionadas

As demais skills do checkout ficaram de fora. Agrupando por motivo:

| Grupo | Skills | Motivo |
|-------|--------|--------|
| iOS | `ios-qa`, `ios-fix`, `ios-design-review`, `ios-clean`, `ios-sync` | Exigem macOS + Xcode + iPhone/iPad físico; não há equivalente neste ambiente. |
| Browser | `browse`, `open-gstack-browser`, `pair-agent`, `scrape`, `setup-browser-cookies`, `skillify` | Dependem do Chromium próprio do gstack ou do Aside; `browse` sozinho tem 367 arquivos. Já existe `webapp-testing`/Playwright na biblioteca. |
| Design ao vivo | `design-consultation`, `design-html`, `design-motion`, `design-review`, `design-shotgun`, `design-taste` | Precisam do binário de design + chave OpenAI/Gemini + browser; `design-review` tem 76 KB. `plan-design-review` cobre a fase de plano sem essas dependências. |
| Release/deploy | `canary`, `land-and-deploy`, `landing-report`, `merge-queue`, `modernize`, `setup-deploy` | Específicas de plataforma de deploy, fila de ship do gstack e `gh`; `norte-release` já cobre o fluxo Norte. |
| Core/planejamento | `office-hours`, `autoplan`, `plan-ceo-review`, `qa`, `ship`, `careful`, `freeze`, `unfreeze`, `gstack-upgrade`, roteador `gstack` | Hooks/gates sem enforcement, instalador/runtime, ou sobreposição com planejamento de produto e release já cobertos. `qa` depende de browser. |
| Ops | `benchmark`, `benchmark-models`, `captain`, `ci-audit`, `complexity-killer`, `context-save`, `context-restore`, `eval-plan`, `learn`, `retro`, `runaway-stopper`, `ubicloud` | Invólucros de binários gstack (`ci-audit`, `complexity-killer`, `context-*`), dependem de Capy/Ubicloud/evals, ou são redundantes (`retro` já existe; `context-*` sobrepõe `handoff`). |
| Dev-tools | `codex`, `devex-review`, `guard`, `make-pdf`, `plan-tune`, `port`, `qa-only`, `write-skill`, `build-check` | Codex CLI externo, browser, hooks, binários, ou sobreposição (`write-skill` vs `writing-for-agents`/superpowers; `build-check` vs `norte-release`/`norte-testing`/`health`). |
| GBrain | `setup-gbrain`, `sync-gbrain` | Instalam CLI/MCP do gbrain e editam `AGENTS.md`/`CLAUDE.md`; só fazem sentido se o Norte adotar gbrain. |

## 4. Dependências externas citadas

Nas **selecionadas**:

- **Runtime do gstack** (`~/.claude/skills/gstack/bin/*`, state root `~/.gstack`): citado por todas em maior ou menor grau. Não está instalado; as skills degradam para orientação consultiva. Não rodei o instalador nem scripts do clone.
- **Aside browser / `/browse` / Chromium do gstack:** citado em `plan-design-review`, `plan-devex-review`, `spec` (ações em sites de terceiros) e `diagram` (render).
- **Codex CLI / "outside voice":** citado nas seções de `review` e das `plan-*-review` como segunda opinião. Só funciona se o Codex estiver autenticado.
- **gbrain:** citado no "Brain Context" das `plan-*-review` e no score `gbrain` do `health`. Opcional; o `health` foi adaptado para `null`.
- **`gh` / `git`:** detecção de plataforma/base, PRs e criação de issue (`spec`, `review`, `document-release`).
- **Bun:** necessário para o bundle de render do `diagram` e para alguns helpers. Existe nesta máquina, mas o bundle do gstack não está instalado.
- **`/gstack-ship`:** referência cruzada em `review`, `spec`, `test-audit`, `document-release` e `digital-twin`. Não faz parte deste subconjunto.

Nas **não selecionadas** (para referência): Xcode/macOS (iOS), Aside (browser/design), Capy (captain, runaway-stopper, partes de ship/document-release/modernize), Ubicloud (ubicloud), gbrain (setup/sync), Codex/Claude CLI (codex), ffmpeg (design-motion), chaves OpenAI/Gemini (design), plataformas de deploy Fly/Render/Vercel/Netlify/Heroku/Railway (land-and-deploy, setup-deploy).

## 5. Limitações conhecidas

- Sem hooks, os gates de `review`, `plan-*` e `document-release` são checklists; não bloqueiam comandos, edições nem publicação.
- Muitos passos ainda chamam binários `gstack-*` (state root, review log, brain cache, e2e receipt, checks, render). A nota no topo manda executar manualmente ou pular; não inventei substitutos.
- `ExitPlanMode` não existe no OpenCode: onde a skill manda chamá-lo, a orientação é avisar que o plano está pronto e esperar.
- `review` e as `plan-*-review` são grandes quando carregadas por inteiro (a de design tem ~47 KB de SKILL.md + ~49 KB de seção; a de engenharia ~121 KB de seção). Elas são on-demand por design, mas custam contexto.
- Sobreposição a monitorar: `review` vs `code-review`/`norte-code-review`; `spec` vs `to-spec`/`create-prd`; `document-generate` vs `perfect-docs`; `health` vs `norte-release`/`norte-testing`. Mantive porque cobrem estágios/diferenças distintas, mas se o agente principal julgar excesso, `spec` e `review` são os primeiros candidatos a sair.

## 6. Verificação feita

- Cada SKILL.md adaptado foi validado: frontmatter só com `name` + `description`, `name` igual ao diretório, H1 presente, nota presente, sem `AskUserQuestion`/`WebFetch`/`TodoWrite`, sem linhas `!`cmd``, sem títulos de preamble.
- Todas as referências `.opencode/skills/<skill>/<arquivo>` apontam para arquivos existentes.
- Nada do clone foi executado; nenhum script, hook ou instalador do gstack foi rodado. Nenhum `.env` foi lido.
