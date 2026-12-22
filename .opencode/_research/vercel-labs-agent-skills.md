# Pesquisa: vercel-labs/agent-skills

## Identificação

| Item | Valor |
|---|---|
| URL | https://github.com/vercel-labs/agent-skills |
| Licença | MIT (declarada no README; não existe arquivo LICENSE no repositório; 4 SKILL.md trazem `license: MIT` no frontmatter e `packages/*/package.json` declara MIT) |
| Commit analisado | `18e8440f8e9eebe072fe1617bf19af957e942a97` |
| Data do commit | 2026-12-11 13:33:57 +0100 |
| Formato | [Agent Skills](https://agentskills.io/) (`SKILL.md` + `references/` + `scripts/` opcionais) |
| Instalação oficial | `npx skills add vercel-labs/agent-skills` (CLI do skills.sh, não é nativo do OpenCode) |

## Estrutura do repositório

```
.
├── README.md                  # catálogo das skills
├── AGENTS.md                  # guia do próprio repo (CLAUDE.md é só "AGENTS.md")
├── package.json               # dep: yaml 2.9.0 (usada só pelo build do índice)
├── skills.sh.json             # agrupamento exibido no skills.sh (React / Vercel / Design)
├── scripts/build-discovery-index.mjs   # gera index.json de descoberta + artefatos tar.gz
├── .github/workflows/         # CI de descoberta (releases) e testes do react-best-practices
├── packages/
│   ├── react-best-practices-build/     # tooling TS (tsx) para compilar REFERENCE.md e test-cases.json
│   └── vercel-optimize-tests/          # ~70 testes node:test + fixtures JSON do vercel-optimize
└── skills/
    ├── <9 skills em diretórios>
    └── <5 .zip>               # cópias empacotadas (desatualizadas, ver "Observações")
```

## Tabela de skills

| Nome (frontmatter) | Caminho | Descrição | Recursos auxiliares |
|---|---|---|---|
| `vercel-optimize` | `skills/vercel-optimize/` | Auditoria de custo/performance de projeto Vercel: coleta métricas, usage, contrato e config; aplica gates determinísticos; investiga só o que as métricas apontam; gera recomendações verificadas e ranqueadas. | SKILL.md (322 linhas), `lib/` (74 `.mjs`: gates 19, sanitizers 13, scanners 16, utilitários), `scripts/` (15 `.mjs`), `references/` (10 arquivos + 8 playbooks + 43 support-topics), README.md, REFERENCE.md, CONTRIBUTING.md, metadata.json |
| `vercel-react-best-practices` | `skills/react-best-practices/` | 70 regras de performance React/Next.js em 8 categorias priorizadas por impacto (waterfalls, bundle, servidor, client fetching, re-render, rendering, JS, advanced). | `rules/` (70 regras + `_sections.md` + `_template.md`), REFERENCE.md (112 KB, compilado), README.md, metadata.json |
| `vercel-composition-patterns` | `skills/composition-patterns/` | 8 padrões de composição React: evitar proliferação de props booleanas via compound components, elevação de estado e composição interna; inclui APIs React 19. | `rules/` (8 regras + `_sections.md` + `_template.md`), REFERENCE.md (23 KB), README.md, metadata.json |
| `vercel-react-native-skills` | `skills/react-native-skills/` | 36 regras de React Native/Expo: performance de listas, animações, navegação, UI, estado, monorepo, fontes, imports. | `rules/` (36 regras + `_sections.md` + `_template.md`), REFERENCE.md (77 KB), README.md, metadata.json |
| `vercel-react-view-transitions` | `skills/react-view-transitions/` | Guia da View Transition API do React (`<ViewTransition>`, `addTransitionType`, pseudo-elementos CSS, shared elements, integração Next.js, acessibilidade). | `references/` (5: implementation, patterns, troubleshooting, css-recipes, nextjs), REFERENCE.md (60 KB), README.md, metadata.json |
| `web-design-guidelines` | `skills/web-design-guidelines/` | Revisão de código de UI contra 100+ regras de acessibilidade, performance e UX. | `references/command.md` (8 KB, snapshot pinado de vercel-labs/web-interface-guidelines com SHA-256) |
| `writing-guidelines` | `skills/writing-guidelines/` | Revisão de prosa/docs contra o Writing Handbook da Vercel (80+ regras). | Nenhum arquivo local: busca `https://raw.githubusercontent.com/vercel-labs/writing-guidelines/main/command.md` a cada uso |
| `deploy-to-vercel` | `skills/deploy-to-vercel/` | Deploy de apps/sites na Vercel: prefere git-push em projeto linkado, cai para Vercel CLI e usa `vercel deploy --temporary` quando não há login. | Nenhum |
| `vercel-cli-with-tokens` | `skills/vercel-cli-with-tokens/` | Deploy/gestão via Vercel CLI autenticado por token (`VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID`), sem `vercel login`. | Nenhum |

Contagem de regras verificada no clone: 70 (React), 36 (React Native), 8 (composition). O README diz "40+" para React e "16" para RN; os próprios SKILL.md dizem 70 e 36+; os números do SKILL.md batem com os arquivos.

## Dependências

- **Nível repositório:** Node.js (o build de descoberta usa `yaml@2.9.0` do `package.json`; os pacotes internos usam pnpm/tsx). Nenhuma dependência de runtime nas skills em si.
- **vercel-optimize:** Node.js 20+, Vercel CLI v53+ (`vercel metrics`, `usage`, `contract`, `api`), sessão autenticada (`vercel login`) e diretório linkado (`vercel link`) com escopo de time correto, Observability Plus para métricas por rota, `jq` (um passo do fluxo), shell bash (`mktemp`, variáveis `$RUN_DIR`, heredocs). `CONTRIBUTING.md` confirma: "No runtime dependencies. Scripts use Node.js 20+ built-ins and the Vercel CLI."
- **deploy-to-vercel:** `git`, Vercel CLI (`npm install -g vercel` ou `npx vercel@latest`), rede para `*.vercel.com`/`registry.npmjs.org`, aprovação explícita do usuário antes de push/deploy.
- **vercel-cli-with-tokens:** Vercel CLI + variáveis de ambiente de token; instrui procurar token em arquivos `.env`.
- **writing-guidelines:** rede (`raw.githubusercontent.com`) a cada revisão.
- **web-design-guidelines:** nenhuma (regras embutidas).
- **React/RN/composition/view-transitions:** nenhuma dependência externa; são conteúdo de referência.

## Funcionalidades específicas de agentes

Levantamento por grep em todo o repo (`Claude Code|Codex|Cursor|TodoWrite|Task tool|hooks|slash command|$ARGUMENTS|argument-hint|WebFetch|subagent`):

- **`$ARGUMENTS` + `argument-hint` (convenção de slash command do Claude Code):**
  - `web-design-guidelines`: frontmatter `argument-hint: <file-or-pattern>` e o SKILL.md diz "Where it says `$ARGUMENTS`, use the files or pattern the user asked to review"; o `references/command.md` embutido é literalmente um arquivo de comando (`$ARGUMENTS`, frontmatter próprio).
  - `writing-guidelines`: também usa `argument-hint`.
- **Subagents:** apenas `vercel-optimize` ("spawn one sub-agent per brief when the host supports it"; "Hosts without sub-agents: run inline serially"). Não há definições de subagent, `Task` ou `TodoWrite` em lugar nenhum.
- **Ferramentas nomeadas:** `WebFetch` em `writing-guidelines`; "structured question tool"/`questionPayload` em `vercel-optimize` (`SKILL.md` §2.1 e `references/observability-plus.md`); nenhuma referência a Bash/Read/Write/Edit/Grep/Glob como ferramentas nomeadas.
- **Notas específicas de Codex/claude.ai:** `deploy-to-vercel` cita `sandbox_permissions=require_escalated` (Codex), "Sandboxed environments (claude.ai, Codex)" e a página `claude.ai/settings/capabilities` para liberar domínios.
- **Hooks, slash commands próprios, plugins, `.claude/`:** não existem. `CLAUDE.md` é só um ponteiro ("AGENTS.md"). O formato é Agent Skills puro (agentskills.io), por isso é portável.

## Análise de compatibilidade com OpenCode

Compatível por design (formato Agent Skills = `SKILL.md` com `name`/`description`), com ajustes pontuais:

| Ponto | Situação no OpenCode | Impacto |
|---|---|---|
| `SKILL.md` + `references/` + `rules/` | A skill tool nativa carrega o SKILL.md; referências são lidas sob demanda com `read`/`grep`/`glob` | Totalmente compatível |
| Frontmatter extra (`license`, `metadata`, `argument-hint`) | Campos além de nome/descrição tendem a ser ignorados | Inofensivo; `argument-hint` não tem efeito |
| `$ARGUMENTS` | A skill tool do OpenCode recebe apenas o id da skill, sem argumentos | `web-design-guidelines` e `writing-guidelines` precisam ser reescritas para pedir arquivos/pattern ao usuário |
| Subagents (`vercel-optimize`) | Existem `general` e `explore` via tool `subagent`; o brief inteiro pode ser o prompt do subagent `general` | Compatível; mapear "sub-agent" → `subagent general` |
| Structured question (`vercel-optimize`) | Não há tool de pergunta estruturada nesta sessão | Usar o template em texto (o próprio arquivo já prevê "if the host supports") |
| Shell | OpenCode roda PowerShell no Windows | Muitos skills assumem bash (`$VAR`, `mktemp`, `mkdir -p`, `jq`, heredoc, `grep`, `sleep`). `vercel-optimize` é o mais afetado; `deploy-to-vercel`/`vercel-cli-with-tokens` usam comandos bash mas simples de traduzir. Alternativa: git-bash/WSL |
| `WebFetch` | OpenCode tem `webfetch` | `writing-guidelines` funciona mecanicamente, mas busca conteúdo não pinado a cada uso |
| `.env` | Regra local: nunca ler `.env` nem expor segredos | `vercel-cli-with-tokens` instrui `grep VERCEL_TOKEN .env`; precisa ser adaptado para pedir token via variável de ambiente ao usuário |
| Notas Codex/claude.ai | Sem efeito no OpenCode | Remover ao adaptar |
| Instalação | `npx skills add` é do ecossistema skills.sh | Copiar as pastas manualmente para o diretório de skills do OpenCode (centralização posterior) |

Nenhuma skill depende de hooks, slash commands próprios, TodoWrite ou ferramentas exclusivas de um agente; a portabilidade é alta, exceto pela ergonomia de argumentos e pelo bash.

## Redundâncias

- **deploy-to-vercel × vercel-cli-with-tokens:** ambos cobrem link + deploy preview/produção + variáveis de ambiente + inspeção; a diferença é autenticação interativa vs token. Manter os dois duplica instruções.
- **vercel-optimize × deploy-to-vercel/vercel-cli-with-tokens:** vercel-optimize repete pré-requisitos de link/auth/escopo dos outros dois.
- **REFERENCE.md × rules/*.md:** cada skill de regras tem o conteúdo compilado duas vezes (REFERENCE.md é gerado dos rules). Útil só como leitura "tudo de uma vez"; o SKILL.md deve continuar apontando para `rules/` para disclosure progressivo.
- **skills/*.zip × pastas:** os zips são cópias empacotadas para o skills.sh e estão desatualizados (ver abaixo).
- **react-best-practices × composition-patterns × react-view-transitions × react-native-skills:** não são redundantes entre si (performance geral, design de API, animação de transição, mobile), mas todos consomem contexto e devem ser instalados só onde o tema existe.

## Recomendação por skill

| Skill | Decisão | Motivo |
|---|---|---|
| `vercel-react-best-practices` | **Instalar** | Conteúdo puro de referência, sem dependências, 70 regras detalhadas; OpenCode lê `rules/` sob demanda. Alta relação valor/tamanho. |
| `vercel-composition-patterns` | **Instalar** | Pequena (8 regras), útil em qualquer projeto React; sem adaptação. |
| `vercel-react-native-skills` | **Instalar se houver projeto RN/Expo**; senão descartar | Boas regras, mas inúteis fora de mobile e ocupam catálogo de skills. |
| `vercel-react-view-transitions` | **Instalar se houver React 19.3+/Next.js** | Guia completo com 5 referências; nota: API só existe em React 19.3+ estável e navegadores modernos. |
| `web-design-guidelines` | **Adaptar** | Regras embutidas e pinadas (bom), mas depende de `$ARGUMENTS`/`argument-hint`; reescrever o passo 1 para "peça arquivos ou pattern ao usuário". |
| `writing-guidelines` | **Adaptar com pin local** (ou descartar) | Busca conteúdo remoto não pinado a cada revisão; melhor vendorizar `command.md` localmente. Além disso `argument-hint` não funciona no OpenCode. |
| `deploy-to-vercel` | **Adaptar** | Fluxo útil e genérico, mas com notas Codex/claude.ai e comandos bash; requer Vercel CLI, rede e confirmação do usuário. Adaptar para PowerShell e remover seções de sandbox alheias. |
| `vercel-cli-with-tokens` | **Adaptar ou descartar** | Redundante com deploy-to-vercel; só vale se deploy por token for requisito. A instrução de ler `.env` conflita com as regras locais de segredos. |
| `vercel-optimize` | **Adaptar e instalar só se auditoria Vercel for caso de uso real** | Muito poderosa, mas pesada: bash/jq/CLI/auth/projeto linkado/Observability Plus; no Windows precisa de git-bash ou tradução; question tool estruturada não existe (usar texto); fan-out mapeia para `subagent general`. Grande superfície de manutenção. |

## Observações

- **Zips desatualizados:** comparação zip × pasta mostra que `react-best-practices.zip` e `react-view-transitions.zip` contêm um `AGENTS.md` antigo e não têm `REFERENCE.md` nem os arquivos mais novos (`rules/bundle-analyzable-paths.md`, `references/troubleshooting.md`). Para instalar, usar as pastas, nunca os zips.
- **Nomes inconsistentes:** diretórios sem prefixo (`react-best-practices`) vs nome do frontmatter com prefixo (`vercel-react-best-practices`); o README chama a skill de RN de "react-native-guidelines" enquanto o nome é `vercel-react-native-skills`. Ao instalar no OpenCode, decidir um id único por skill.
- **Contagens divergentes:** README (40+ regras React, 16 RN) vs SKILL.md (70, 36) vs arquivos reais (70, 36).
- **Licença:** MIT apenas declarada em prosa/README/frontmatter de 4 skills; não há LICENSE formal no repo. Para redistribuição, vale registrar a atribuição no README do catálogo central.
- Nada do repositório foi executado; scripts apenas inspecionados. Nenhum `.env` foi lido.
