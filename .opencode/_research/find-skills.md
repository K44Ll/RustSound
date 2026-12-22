# Pesquisa: skill "find-skills"

Data da pesquisa: 2026-12-21
Clone de levantamento: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\skill-finder`

## Conclusão

**Identificado.** A origem é o repositório **`vercel-labs/skills`** (https://github.com/vercel-labs/skills), que contém a skill **`find-skills`** em `skills/find-skills/SKILL.md`. A referência anterior a "Skill-finder" era ambígua; com o nome exato `find-skills`, a evidência de conteúdo e a de instalação local apontam ambas para esse repositório.

## Candidatos avaliados

| Candidato | URL | Evidência encontrada | Resultado |
| --- | --- | --- | --- |
| vercel-labs/skills (`find-skills`) | https://github.com/vercel-labs/skills | Skill `find-skills` presente em `skills/find-skills/SKILL.md`; descrição idêntica à da skill instalada; página no catálogo skills.sh; lock file local registra repo e commit | **Selecionado** |
| milad-ahmd/skill-finder | https://github.com/milad-ahmd/skill-finder | Descrição: "Describe a task, get the right existing skill with why it fits, installed only on your OK"; usa `scripts/find_skill.py` + `index.json`, mira `~/.claude/skills`, `~/.cursor/skills` etc. | Descartado: nome parecido, conteúdo diferente |
| dangogit/skill-finder | https://github.com/dangogit/skill-finder | `SKILL.md`: "Find and install the best skill for your current task...", fluxo próprio de 9 passos, instala com `npx skills add ... -y` | Descartado: nome parecido, conteúdo diferente |
| yfge/skill-finder | https://github.com/yfge/skill-finder | `SKILL.md`: "Search, discover, and install OpenClaw agent skills from multiple registries" (ClawHub + AgentSkill.work) | Descartado: específico de OpenClaw/ClawHub |
| aktsmm/agent-skills (`skill-finder`) | https://github.com/aktsmm/agent-skills | Descrição: "Search, install, and manage Agent Skills locally and from GitHub..." | Descartado: nome parecido, descrição diferente |

Nenhum desses candidatos se chama `find-skills`; são variações de "skill-finder" que surgiram da referência ambígua original.

## Evidências da escolha

1. **Skill instalada localmente**: `C:\Users\Dell\.agents\skills\find-skills\SKILL.md` contém exatamente:
   > "Helps users discover and install agent skills when they ask questions like "how do I do X", "find a skill for X", "is there a skill that can...", or express interest in extending capabilities. This skill should be used when the user is looking for functionality that might exist as an installable skill."
2. **Lock file do instalador** (`C:\Users\Dell\.agents\.skill-lock.json`), entrada `find-skills`:
   - `"source": "vercel-labs/skills"`
   - `"sourceUrl": "https://github.com/vercel-labs/skills.git"`
   - `"sourceType": "github"`
   - `"skillPath": "skills/find-skills/SKILL.md"`
   - `"commit": "b8bd9835b665fc434c9ed54247a5f320a4208707"`
   - `"installedAt": "2026-12-10T00:41:18.129Z"`
3. **Catálogo skills.sh**: https://skills.sh/vercel-labs/skills/find%20skills lista `find-skills` sob `vercel-labs/skills` (4,9M instalações; repo com ~44,5K estrelas; primeira aparição em 2026-01-26), com o comando `npx skills add https://github.com/vercel-labs/skills --skill find-skills`.
4. **Texto espelhado**: a mesma descrição longa aparece atribuída à `find-skills` de `vercel-labs` em índices de terceiros (skillexplorer.dev, ClaudePluginHub, majiayu000/claude-skill-registry), reforçando a autoria.
5. **Busca GitHub por "find-skills"**: retorna `vercel-labs/skills` como fonte principal da skill; os repos "skill-finder" não aparecem com esse nome.

## Dados do repositório

- **URL**: https://github.com/vercel-labs/skills
- **Licença**: MIT (`LICENSE`, Copyright (c) 2026 Vercel, Inc.)
- **HEAD clonado**: `fbf1a44bbc4ba991ba6efdba08580f82dbbb8c75`, tag `v1.12.1`, data 2026-12-21 03:04:27 +0000
- **Commit da cópia instalada localmente**: `b8bd9835b665fc434c9ed54247a5f320a4208707`, data 2026-12-09 06:25:51 UTC (autor Anthony Fu; mensagem "refactor: simplify and deduplicate src/ ... (#3014)")
- **Pacote**: `skills` v1.12.1 (npm), CLI `npx skills`
- **Tamanho do checkout**: 331 arquivos (excluindo `.git`)

## Estrutura do repositório

- `skills/find-skills/SKILL.md` — única skill no HEAD atual
- `src/`, `bin/` — código e entrypoint da CLI (TypeScript)
- `docs/` — referência da CLI, agentes suportados, criação de skills, API
- `schema/`, `tests/`, `e2e/`, `scripts/`, `cli-preview/`
- `README.md`, `AGENTS.md`, `LICENSE`, `package.json`, `pnpm-lock.yaml`

Observação: a página do catálogo skills.sh do repo lista 3 skills (`find-skills`, `pr-labeling`, `triage`), mas o checkout atual (v1.12.1) contém apenas `find-skills` em `skills/`.

## Skills encontradas

| Nome | Caminho | Descrição | Recursos |
| --- | --- | --- | --- |
| find-skills | `skills/find-skills/SKILL.md` | Ajuda a descobrir e instalar agent skills do ecossistema; orienta a usar `npx skills find/add/update`, verificar qualidade e fonte antes de recomendar e nunca instalar sem confirmação | Apenas o `SKILL.md` (documentação); sem scripts ou assets próprios |

## Dependências

- **Da skill**: nenhuma dependência própria; ela instrui o uso da CLI `npx skills` e do site skills.sh.
- **Da CLI `skills`**: Node.js >= 22.20.0; dependências de runtime `nostics`, `tar`, `yaml`; build/test com pnpm, TypeScript, vitest e obuild.

## Compatibilidade com OpenCode

- **Suportado oficialmente**: `docs/agents.md` lista OpenCode; diretório de skills do projeto `.agents/skills/` e global `~/.agents/skills/` (é exatamente onde a cópia local está instalada).
- **Skill tool nativa**: sim — a skill já aparece carregada na sessão (`find-skills` em `<available_skills>`).
- **Shell**: necessário para executar `npx skills ...` (disponível neste ambiente).
- **webfetch/websearch**: usados para consultar skills.sh (disponíveis).
- **read/write/edit/grep/glob**: não são exigidos pela skill em si; a instalação de outras skills é feita pela CLI.
- **subagent general/explore** e **todowrite**: não são usados por esta skill.
- **Ressalva**: a página da skill em skills.sh informa que ela ainda não passou por varredura de segurança ("This skill has not been security scanned yet").

## Recomendação

Adotar `vercel-labs/skills` como a origem canônica da skill `find-skills`. A cópia instalada é do commit de 2026-12-09; o HEAD atual é `v1.12.1` (2026-12-21), então `npx skills update find-skills` (ou `npx skills add vercel-labs/skills --skill find-skills`) atualizaria a instalação. Nada foi instalado em `D:\projects\NorteEco\.opencode\skills` durante esta pesquisa.
