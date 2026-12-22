# Pesquisa: nextlevelbuilder/ui-ux-pro-max-skill

## Identificação

| Item | Valor |
|------|-------|
| URL | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill |
| Site | https://uupm.cc |
| Licença | **MIT** (`LICENSE`: "Copyright (c) 2024 Next Level Builder") |
| Commit analisado | `08bf7cb659675b8a5a7957904bc36315f0f798fe` |
| Data do commit | 2026-12-22 08:05:36 +0700 (clone raso, `--depth 1`, HEAD) |
| Versão declarada | 2.15.0 (`skill.json`, `.claude-plugin/plugin.json`); CLI `ui-ux-pro-max-cli` 2.5.0 (`cli/package.json`) |
| Tamanho do checkout | 813 arquivos (157 .md, 147 .csv, 186 .py, 117 .json, 54 .ttf, ...) |
| Pacote npm | `ui-ux-pro-max-cli` (binário `uipro`) |
| Local do clone | `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\nextlevelbuilder-uiuxpromax` |

## Estrutura do repositório

- `.claude/skills/` - as **7 skills** do projeto (fonte de desenvolvimento para Claude Code).
- `cli/assets/skills/` - cópia empacotada de 6 skills (idênticas às de `.claude/skills`, exceto `ui-styling/canvas-fonts` e `scripts/.coverage`, que existem só na cópia `.claude`). O `ui-ux-pro-max` não fica ali: é gerado de `src/ui-ux-pro-max/`.
- `src/ui-ux-pro-max/` - fonte canônica do orquestrador (`data/`, `scripts/`, `templates/base/skill-content.md`, `templates/platforms/*.json`).
- `cli/` - instalador Node/TypeScript (`uipro init|update|uninstall|versions`), com templates por plataforma.
- `stack/` - projeto-exemplo **específico de Claude Code** (`.mcp.json`, `settings.json`, subagente `design-review`, comandos `/design-plan` e `/design-review`).
- `gallery/` (app Next.js), `projects/` (3 apps de exemplo), `preview/`, `screenshots/` - material de demonstração, irrelevante para instalação.
- `README.md` + 12 traduções; `AGENTS.md` (instruções para Antigravity); `CLAUDE.md`; `SECURITY.md`; `skill.json`.

## Inventário de skills (7)

Todas estão em `.claude/skills/<nome>/SKILL.md` (o orquestrador também é gerado em `.opencode/skills/design/ui-ux-pro-max/` pelo CLI).

| # | Nome | Caminho | Descrição | Recursos auxiliares |
|---|------|---------|-----------|---------------------|
| 1 | `ui-ux-pro-max` | `.claude/skills/ui-ux-pro-max/` | Inteligência de design UI/UX: 80 estilos pesquisáveis (51 ativos), 194 paletas/produtos, 74 pares de fontes, 141 diretrizes UX, 105 ícones, 20 presets GSAP, 25 tipos de gráfico, 23 stacks | 92 arquivos / ~3,86 MB: `data/` (40 CSV/JSON, incl. 23 `stacks/*.csv`, `styles.csv`, `colors.csv`, `products.csv`, `typography.csv`, `ux-guidelines.csv`, `ui-reasoning.csv`, `charts.csv`, `landing.csv`, `icons.csv`, `motion.csv`, `app-interface.csv`, `react-performance.csv`, `google-fonts.csv`, `phosphor-icons-upstream.json`); `scripts/` (`search.py`, `core.py`, `design_system.py`, `preview.py`, `reasoning_contract.py`, `validate_data.py` + testes); `references/` (`quick-reference.md`, `pro-rules.md`) |
| 2 | `design` | `.claude/skills/design/` | Design unificado: identidade de marca, tokens, UI, logo (55 estilos, geração por IA), CIP (50 entregáveis), slides HTML, banners, fotos sociais, ícones SVG | 42 arquivos / ~319 KB: 18 `references/*.md`; `data/` (logo, cip, icon em CSV); `scripts/logo|cip|icon/*.py` (search/generate/render-html); testes |
| 3 | `design-system` | `.claude/skills/design-system/` | Arquitetura de tokens em 3 camadas (primitivo→semântico→componente), variáveis CSS, escalas, specs de componentes e geração de slides | 34 arquivos / ~206 KB: 7 `references/*.md`; 8 CSV de slides em `data/`; scripts Node `.cjs` (`generate-tokens`, `validate-tokens`, `embed-tokens`) e Python (`search-slides.py`, `slide-token-validator.py`, `html-token-validator.py`, `generate-slide.py`, `fetch-background.py`, `slide_search_core.py`); `templates/design-tokens-starter.json` |
| 4 | `ui-styling` | `.claude/skills/ui-styling/` | Interfaces acessíveis com shadcn/ui (Radix + Tailwind), Tailwind utilitário e design visual em canvas | 98 arquivos / ~5,6 MB: 7 `references/*.md`; `canvas-fonts/` (81 arquivos: 54 TTF + licenças OFL); scripts `shadcn_add.py` (chama `npx shadcn@versão`), `tailwind_config_gen.py` + testes; `LICENSE.txt` |
| 5 | `brand` | `.claude/skills/brand/` | Voz de marca, identidade visual, frameworks de mensagem, gestão/consistência de ativos | 19 arquivos / ~125 KB: 11 `references/*.md`; 4 scripts Node `.cjs` (`inject-brand-context`, `sync-brand-to-tokens`, `validate-asset`, `extract-colors`) + testes; `templates/brand-guidelines-starter.md` |
| 6 | `banner-design` | `.claude/skills/banner-design/` | Banners para redes sociais, ads, hero de site e impressão, com direção de arte | 2 arquivos / 12 KB: SKILL.md + `references/banner-sizes-and-styles.md` |
| 7 | `slides` | `.claude/skills/slides/` | Apresentações HTML estratégicas com Chart.js, tokens e fórmulas de copywriting | 6 arquivos / 20 KB: 5 `references/*.md` (`create.md`, `layout-patterns.md`, `html-template.md`, `copywriting-formulas.md`, `slide-strategies.md`) |

Total: 293 arquivos nas 7 skills. O `design` declara `brand`, `design-system` e `ui-styling` como "bundled sub-skills"; `design-system` declara dependência de `brand` e `ui-styling`.

## Dependências

- **Python 3.x (somente stdlib)**: `ui-ux-pro-max/scripts/search.py` (README: "no external dependencies"), scripts de slides/design-system, `brand`? não - brand é Node; `ui-styling` é Python stdlib (requer Node/npx só para shadcn).
- **Node.js 18+**: scripts `.cjs` de `brand` e `design-system` (usam apenas `fs`, `path`, `child_process`); `npx shadcn@latest` para `ui-styling` por projeto; o CLI instalador.
- **Design (geração de imagens, skill `design`)**: `pip install google-genai pillow`; variáveis `GEMINI_API_KEY`/`GOOGLE_API_KEY` e opcionais `ATLASCLOUD_API_KEY`, `MUAPI_API_KEY`, `UBERLLM_API_KEY`, `WORLDROUTER_API_KEY`. Os scripts carregam `.env` da pasta da skill, de `~/.claude/skills/.env` e de `~/.claude/.env` (`design/scripts/logo/generate.py`, linhas 76-91) - caminho específico de Claude que precisa ser revisto para OpenCode.
- **CLI instalador** (`cli/package.json`): `chalk`, `commander`, `ora`, `prompts` (dev: typescript, playwright, bun types).
- **Sem** `package.json` dentro das skills; nenhuma chamada de rede nos scripts de busca do orquestrador.
- **Windows**: README e SKILL.md alertam para usar `python` em vez de `python3`; `shadcn_add.py` resolve `npx.cmd`.

## Compatibilidade com OpenCode

O repositório **suporta OpenCode oficialmente**:
- `uipro init --ai opencode` instala em `.opencode/skills/design/ui-ux-pro-max/` (template `src/ui-ux-pro-max/templates/platforms/opencode.json`: `installType: full`, `skillPath: skills/ui-ux-pro-max`, `scriptPath: skills/ui-ux-pro-max/scripts/search.py`, frontmatter apenas `name` + `description` - formato nativo de skill do OpenCode).
- O CLI detecta `.opencode` (`cli/src/utils/detect.ts`) e copia o orquestrador com `data/` + `scripts/`, além das 6 sub-skills irmãs de `assets/skills/` para o diretório de skills (função `listBundledSubSkills()` em `cli/src/utils/template.ts`).
- README lista OpenCode entre os agentes suportados no "Skill Mode (Auto-activate)".

### Funcionalidades específicas de outros agentes e adaptações necessárias

| Recurso encontrado | Onde | O que é | Adaptação para OpenCode |
|---|---|---|---|
| `$ARGUMENTS` + `argument-hint` no frontmatter | 6 SKILL.md (`brand`, `slides`, `design`, `design-system`, `ui-styling`, `banner-design`) | Convenção de slash commands do Claude Code | Em skill do OpenCode não há substituição de argumentos; reescrever o "Routing" como instrução normal ("interprete o pedido do usuário..."). Se quiser comandos, criar em `.opencode/command/*.md` (onde `$ARGUMENTS` funciona) |
| `AskUserQuestion` | `design` (3x), `banner-design` (2x) | Ferramenta exclusiva do Claude Code | Substituir por pergunta em texto no chat (ou pela ferramenta `question`, se disponível na versão do OpenCode) |
| "runtime's native task list; parallel subagents" | `design` (workflow de fotos sociais) | Lista de tarefas + subagentes paralelos | Mapear para `todowrite` e subagentes `general`/`explore` do OpenCode |
| `mcp__playwright`, `mcp__chrome-devtools`, `mcp__shadcn` | `stack/.claude/agents/design-review.md`, `stack/.claude/settings.json` | Ferramentas MCP com prefixo do Claude Code | Em OpenCode os MCPs são declarados em `opencode.json` e as ferramentas têm outro nome; o subagente design-review precisaria ser reescrito como agent de OpenCode |
| `/plugin marketplace add` / `/plugin install` | README | Marketplace de plugins do Claude Code | Sem equivalente; copiar as pastas de skill manualmente |
| `.claude-plugin/` e `.agents/plugins/marketplace.json` | raiz | Manifests de marketplace de plugins | Ignorar em OpenCode |
| `/slides:create` | `design-system/SKILL.md` (linha 238) | Slash command | Reescrever como instrução ou criar comando próprio |
| "Claude Code reports it as the skill's base directory" | 5 SKILL.md (seção "Script Paths") | Suposição sobre como o caminho da skill é exposto | Em OpenCode, usar o caminho absoluto da pasta da skill (`.opencode/skills/<nome>/`) ao chamar scripts; manter o cwd na raiz do projeto |
| `.claude/settings.json` com allowlist de permissões | `stack/` | Permissões do Claude Code | Equivalente em `opencode.json` (`permission`) |
| Hooks | - | **Não há** hooks no repositório (nenhum diretório `hooks/`, nada em `plugin.json`) | Nada a adaptar |

## Redundâncias

1. **Skills duplicadas**: os 6 SKILL.md de `.claude/skills/` são byte-idênticos aos de `cli/assets/skills/` (hashes MD5 iguais, exceto `ui-styling/canvas-fonts` e `.coverage`, presentes só em `.claude`).
2. **Sobreposição entre skills**: `design` contém subsistemas de banner e slides (com os mesmos `references/banner-sizes-and-styles.md`, `slides-*.md` da skill `slides`); `design-system` contém um sistema de slides completo que duplica `slides`; `brand`/`design-system`/`ui-styling` são declaradas sub-skills de `design`.
3. **Dados do orquestrador**: `src/ui-ux-pro-max/` (fonte) e `.claude/skills/ui-ux-pro-max/` (cópia de dev, com `references/` e testes extras) divergem em hashes - usar `src/` como referência.
4. **README** em 13 idiomas e o mesmo conteúdo repetido em `skill.json`, `plugin.json`, `marketplace.json`.
5. `projects/`, `gallery/`, `preview/`, `screenshots/` são exemplos/demonstração, não skills.

## Recomendação por skill

| Skill | Recomendação | Motivo |
|-------|--------------|--------|
| `ui-ux-pro-max` | **Instalar** | Única com suporte oficial a OpenCode (`uipro init --ai opencode`); Python stdlib, offline, frontmatter já compatível; maior valor (23 stacks, UX, tokens). ~3,9 MB é aceitável |
| `design` | **Adaptar** | Referências e CSVs de logo/CIP/ícone são valiosos, mas a geração de imagens depende de APIs externas e chaves (`GEMINI_API_KEY` etc.), lê `.env` de `~/.claude`, usa `AskUserQuestion` e `$ARGUMENTS`. Instalar apenas `references/` + `data/` + scripts de busca, adaptando caminhos e env |
| `design-system` | **Adaptar** | Referências de tokens e geradores Node `.cjs` (stdlib) são portáveis; o sistema de slides sobrepõe `slides` e cita `/slides:create`; `fetch-background.py` usa `DESIGN_SYSTEM_PROJECT_ROOT` |
| `ui-styling` | **Adaptar** (instalar com cortes) | Referências shadcn/Tailwind são sólidas e os scripts são stdlib; mas exige Node/npx por projeto e os 81 arquivos de fontes (~5,6 MB) são opcionais - considerar não copiar `canvas-fonts/` |
| `brand` | **Adaptar** | Scripts `.cjs` portáveis (stdlib) e referências úteis; a seção de roteamento por `$ARGUMENTS`/subcomando precisa virar instrução normal |
| `banner-design` | **Adaptar** | Pequena e quase autossuficiente (só 1 referência); trocar `AskUserQuestion` por pergunta no chat; export PNG depende de navegador/screenshot disponível |
| `slides` | **Adaptar** (ou instalar) | Muito pequena (só referências); roteamento por `$ARGUMENTS` precisa ser reescrito; sobrepõe o sistema de slides de `design-system` - escolher uma das duas para evitar duplicação |
| `stack/` (não é skill) | **Descartar** para instalação padrão | Projeto-exemplo específico de Claude Code (`.mcp.json`, settings, subagente, comandos); só faria sentido portando manualmente para agentes/comandos/MCP de OpenCode |

## Observação sobre a referência "ui/ux"

O usuário mencionou uma referência ambígua chamada "ui/ux". Este repositório é literalmente o "UI UX Pro Max" (skill `ui-ux-pro-max`, repo `ui-ux-pro-max-skill`), o que o torna um forte candidato. Porém **não assumo** que seja o pretendido: existem outras bibliotecas de skills de UI/UX (por exemplo, skills oficiais da Anthropic como `frontend-design`, coleções da claudekit ou de terceiros). Confirmar com o usuário antes de instalar; este relatório documenta apenas este repositório.

## Notas finais

- Nada foi instalado em `D:\projects\NorteEco\.opencode\skills`.
- Nenhum script do repositório foi executado; nenhum arquivo `.env` foi lido (apenas inspeção do código-fonte que os referencia).
- O repo também traz um app `gallery/` (Next.js) e o stack de exemplo; nenhum é necessário para usar as skills.
