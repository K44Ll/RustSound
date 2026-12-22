# Pesquisa: supabase/agent-skills

- **URL:** https://github.com/supabase/agent-skills
- **Licença:** MIT (`LICENSE`, copyright 2026 Supabase; também declarada em `package.json` e no frontmatter da skill `supabase-postgres-best-practices`)
- **Commit analisado:** `c9be0e931b7930f7d02126d04774d904c381e7d7` (2026-10-02 14:34:48 +0200)
- **Data da pesquisa:** 2026-12-21 (clone raso em `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\supabase-agent-skills`)
- **Atividade:** um único commit no clone raso; o repositório usa Release Please e teve releases recentes (CHANGELOG da skill `supabase` até 0.1.9, de 2026-09-28; `supabase-postgres-best-practices` até 1.6.0, de 2026-07-30). Projeto mantido ativamente pela Supabase.

## Visão geral

Repositório oficial da Supabase com **2 Agent Skills** no formato aberto [Agent Skills](https://agentskills.io/): instruções em Markdown + arquivos de referência carregados sob demanda (progressive disclosure). O README afirma compatibilidade com "18+ AI agents", incluindo Claude Code, GitHub Copilot, Cursor e Cline. Não há scripts executáveis dentro das skills; todo o conteúdo útil é Markdown.

## Inventário de skills

| Nome | Caminho | Descrição (frontmatter) | Recursos auxiliares |
|------|---------|--------------------------|---------------------|
| `supabase` | `skills/supabase/SKILL.md` (155 linhas) | "Use when doing ANY task involving Supabase. Triggers: Supabase products (Database, Auth, Edge Functions, Realtime, Storage, Vectors, Cron, Queues); client libraries and SSR integrations (supabase-js, @supabase/ssr) in Next.js, React, SvelteKit, Astro, Remix; auth issues (login, logout, sessions, JWT, cookies, getSession, getUser, getClaims, RLS); Supabase CLI or MCP server; schema changes, migrations, declarative schemas, security audits, Postgres extensions (pg_graphql, pg_cron, pg_vector); debugging and troubleshooting errors or unexpected behavior on Supabase projects (HTTP errors, Postgres errors, RLS surprises, permission denied, schema cache issues, timeouts, Edge Function crashes, Realtime drops, Storage failures) and reading or querying logs (Logs Explorer, ClickHouse)." (788 caracteres) | `references/skill-feedback.md`; `assets/feedback-issue-template.md`; `CHANGELOG.md`. Depende de Supabase CLI, MCP Supabase ou psql, e acesso à web para documentação (`supabase.com/docs/...md`). |
| `supabase-postgres-best-practices` | `skills/supabase-postgres-best-practices/SKILL.md` (64 linhas) | "Postgres best practices maintained by Supabase, for Postgres running anywhere. Load this skill BEFORE writing or changing anything that lives in a Postgres database: creating or altering tables and columns (including choosing column types), schema design, migrations and declarative schema files, RLS policies and the tests that verify them, indexes, triggers, database functions, queues and scheduled jobs (pg_cron, pgmq), vector/semantic search (pgvector), and restoring dumps (pg_restore) or importing data. Also load it when diagnosing slow queries, high CPU, timeouts, EXPLAIN plans, connection exhaustion, locking, bloat, or rows visible to the wrong user or tenant. This is not just a performance guide — schema, migration, security, and SQL authoring tasks need these rules too, even for a one-column change or a single query." (851 caracteres) | `references/` com **31 regras** + 3 arquivos meta (`_sections.md`, `_template.md`, `_contributing.md`); `CHANGELOG.md`. Sem scripts. |

### Detalhe das referências de `supabase-postgres-best-practices`

8 categorias, priorizadas por impacto (prefixo → categoria):

| Prefixo | Categoria | Impacto | Arquivos |
|---------|-----------|---------|----------|
| `query-` | Query Performance | CRITICAL/HIGH | 5 (`query-missing-indexes`, `query-composite-indexes`, `query-partial-indexes`, `query-index-types`, `query-covering-indexes`) |
| `conn-` | Connection Management | CRITICAL/HIGH | 4 (`conn-limits`, `conn-pooling`, `conn-idle-timeout`, `conn-prepared-statements`) |
| `security-` | Security & RLS | CRITICAL/HIGH | 3 (`security-rls-basics`, `security-rls-performance`, `security-privileges`) |
| `schema-` | Schema Design | HIGH/MEDIUM | 6 (`schema-primary-keys`, `schema-data-types`, `schema-foreign-key-indexes`, `schema-constraints`, `schema-partitioning`, `schema-lowercase-identifiers`) |
| `lock-` | Concurrency & Locking | MEDIUM-HIGH | 4 (`lock-short-transactions`, `lock-deadlock-prevention`, `lock-skip-locked`, `lock-advisory`) |
| `data-` | Data Access Patterns | MEDIUM/MEDIUM-HIGH | 4 (`data-n-plus-one`, `data-pagination`, `data-batch-inserts`, `data-upsert`) |
| `monitor-` | Monitoring & Diagnostics | LOW-MEDIUM/MEDIUM | 3 (`monitor-explain-analyze`, `monitor-pg-stat-statements`, `monitor-vacuum-analyze`) |
| `advanced-` | Advanced Features | MEDIUM | 2 (`advanced-full-text-search`, `advanced-jsonb-indexing`) |

Cada regra tem frontmatter (`title`, `impact`, `impactDescription`, `tags`), explicação curta e exemplos SQL **Incorrect/Correct**. `_sections.md` define as categorias; `_template.md` e `_contributing.md` são para contribuidores, não regras.

## Estrutura do repositório

```
skills/{supabase,supabase-postgres-best-practices}/   # conteúdo publicável
.claude-plugin/marketplace.json                      # marketplace de plugins do Claude Code
.mcp.json                                           # config MCP estilo Claude Code (docs Supabase)
assets/og.png                                       # imagem de marketing do README
scripts/build-release.ts                            # empacota skills em tar.gz + index.json
test/sanity.test.ts                                 # valida instalação via "npx skills add ... -a claude-code"
.github/workflows/{ci,release}.yml                   # CI e Release Please
AGENTS.md / CLAUDE.md (symlink) / CONTRIBUTING.md / README.md / CHANGELOG.md
package.json / pnpm-lock.yaml / .node-version / vitest.config.ts / release-please-config.json
```

## Análise de compatibilidade com OpenCode

### Compatível nativamente

- **Formato `SKILL.md`**: frontmatter YAML com `name` (igual ao nome do diretório, minúsculas/hífens) e `description` (gatilhos ricos, 788/851 caracteres, abaixo do limite de 1024 do padrão). É exatamente o formato consumido pela ferramenta `skill` nativa do OpenCode; campos extras (`license`, `metadata.author/version/organization/date/abstract`) são informativos.
- **`references/`**: links relativos em Markdown; o agente os lê sob demanda com `read`/`grep`/`glob`. Nenhum recurso exige ferramenta proprietária.
- **Fluxo de trabalho**: as instruções usam shell (Supabase CLI, psql), leitura/escrita de arquivos e acesso à web para documentação — todos cobertos por `shell`, `read`/`write`/`edit`/`grep`/`glob`, `webfetch`/`websearch`.
- **MCP Supabase**: a skill cita ferramentas MCP (`search_docs`, `execute_sql`, `apply_migration`, `get_advisors`). O OpenCode suporta MCP (neste ambiente o servidor `supabase` já está disponível), então essas partes funcionam se o MCP estiver configurado.
- Não há **hooks, slash commands, subagents, `Task`, `TodoWrite`** nem ferramentas exclusivas dentro do conteúdo das skills (verificado por busca textual em todos os `SKILL.md`, references e assets).

### Específico de Claude Code / outros agentes (fora das skills, no repositório)

| Item | Onde | Relevância para OpenCode |
|------|------|--------------------------|
| `.claude-plugin/marketplace.json` | raiz | Instalação via `claude plugin marketplace add` / `claude plugin install` (README). Inútil no OpenCode; descartar. |
| `CLAUDE.md` → symlink de `AGENTS.md` | raiz | Convenção Claude Code; não faz parte da skill. |
| `.mcp.json` | raiz | Formato de config MCP do Claude Code; no OpenCode a config MCP fica em `opencode.json`/`opencode.jsonc` (seção `mcp`). A skill `supabase` cita `.mcp.json` no troubleshooting (passo 2) — único trecho a adaptar. |
| `npx skills add ... -a claude-code` | `test/sanity.test.ts` | O instalador multiagente do README é genérico, mas o teste usa o alvo Claude Code. |
| `README` "Claude Code Plugin" | README | Instrução de instalação específica; ignorar. |

### Mapeamento de ferramentas citadas/necessárias

| Necessidade | Claude Code / outros | Equivalente no OpenCode |
|-------------|----------------------|--------------------------|
| Ativar a skill | Skill tool | `skill` (nativa) |
| Ler referências | Read | `read`, `grep`, `glob` |
| Rodar Supabase CLI/SQL | Bash | `shell` |
| Buscar documentação | WebFetch/WebSearch | `webfetch`, `websearch` |
| Ferramentas Supabase | MCP Supabase | MCP Supabase configurado no OpenCode |
| Abrir issue de feedback | `gh`/web | `shell` (gh) ou link manual |

Adaptação mínima recomendada na skill `supabase`: trocar a menção a `.mcp.json` pela configuração MCP do OpenCode (ou remover o passo, já que o MCP Supabase está disponível no ambiente). Nada mais precisa mudar.

## Dependências

**Para usar as skills (runtime):**
- Nenhuma dependência empacotada: sem `package.json`, scripts ou binários dentro de `skills/`.
- Opcionais/recomendados: Supabase CLI (`supabase`), servidor MCP Supabase (`https://mcp.supabase.com/mcp`, OAuth 2.1 ou PAT com escopo) ou `psql`, e acesso à internet para `supabase.com/docs` e `supabase.com/changelog.md`.
- A skill de Postgres não exige nada além de um agente que saiba ler arquivos; é conhecimento estático.

**Para desenvolver/publicar no repositório (não necessário para usar):**
- pnpm 10.33.0, Node.js 22 (`.node-version`)
- devDependencies: `gray-matter`, `tar`, `tsx`, `typescript ^6`, `vitest ^4`, `@types/node ^22`

## Redundâncias e sobreposições

- **RLS/segurança**: aparece no checklist da skill `supabase` e nas referências `security-rls-basics`, `security-rls-performance`, `security-privileges` da skill de Postgres. É sobreposição complementar (visão Supabase-específica vs. regras gerais de Postgres); ambas valem a pena.
- **Arquivos meta da skill de Postgres**: `_template.md` e `_contributing.md` são guias de contribuição, não regras de agente; `_sections.md` é referenciado pelo `SKILL.md` como exemplo e pode ficar. Podem ser podados na instalação sem perda funcional.
- **`CHANGELOG.md`** em cada skill e todo o aparato de release (`package.json`, `pnpm-lock.yaml`, `scripts/`, `test/`, `.github/`, configs do Release Please): ruído para a biblioteca de skills; descartar.
- **`assets/og.png`**: imagem de marketing do README; descartar.
- **Versões divergentes**: `metadata.version` no `SKILL.md` da skill `supabase` é 0.1.2 (CHANGELOG chega a 0.1.9) e o da skill de Postgres é 1.1.1 (CHANGELOG chega a 1.6.0). É metadado informativo; ao vendorizar, considerar atualizar ou remover para evitar confusão.

## Recomendação por skill

| Skill | Recomendação | Motivo |
|-------|--------------|--------|
| `supabase` | **Instalar (com 1 pequena adaptação)** | Skill oficial, agnóstica de agente, conteúdo denso e acionável (princípios, checklist de segurança, CLI, MCP, schema/migrations, debugging, documentação). Adaptar apenas a menção a `.mcp.json` para a config MCP do OpenCode. Manter `references/skill-feedback.md` + `assets/feedback-issue-template.md` se quiser o fluxo de feedback; senão, podem ser removidos. |
| `supabase-postgres-best-practices` | **Instalar** | Conteúdo puramente estático e altamente reutilizável (31 regras SQL com exemplos Incorrect/Correct). Funciona nativamente com `read`. Opcional: podar `_contributing.md` e `_template.md`; manter `_sections.md` e todas as regras. |
| `CHANGELOG.md` de cada skill | **Descartar na instalação** | Metadado de release, sem valor para o agente. |
| `.claude-plugin/`, `CLAUDE.md`, `.mcp.json` | **Descartar** | Específicos do Claude Code / instalação via plugin. |
| `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `package.json`, `pnpm-lock.yaml`, `.node-version`, `vitest.config.ts`, `release-please-config.json`, `.release-please-manifest.json`, `scripts/`, `test/`, `.github/`, `assets/og.png` | **Descartar** | Infraestrutura de desenvolvimento, teste e publicação do repositório; não são skills. |

**Resumo:** das 2 skills do repositório, ambas são aproveitáveis no OpenCode; só a `supabase` precisa de uma adaptação pontual (config MCP) e a de Postgres pode ser instalada como está. Nenhum artefato específico do Claude Code está embutido no conteúdo das skills.
