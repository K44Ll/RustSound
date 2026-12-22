# Pesquisa de origem: coleção "ui/ux" (referência sem URL)

- **Data da pesquisa:** 2026-12-21 (horário local da máquina)
- **Ambiente:** Windows 10/11, PowerShell, git 2.45.2, GitHub CLI 2.67.0 (conta autenticada `K44Ll`), Node 24.15.0 / npm 11.12.1
- **Método:** busca no catálogo skills.sh via CLI oficial (`npx skills find`), busca de repositórios na API do GitHub, inspeção de árvores de arquivos e de conteúdo real (README/SKILL.md), comparação de hashes com cópias instaladas na máquina do usuário.
- **Clone de referência:** `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\uiux-ref`

## Conclusão

**Identificado com alta confiança: [`nextlevelbuilder/ui-ux-pro-max-skill`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) ("UI/UX Pro Max"), skill `ui-ux-pro-max`.**

Não é possível provar unicidade apenas com o texto "ui/ux": o nome é genérico e existem outras coleções reais de UI/UX. Porém, a evidência converge para esse repositório:

1. É o **primeiro resultado** para todas as buscas testadas no catálogo skills.sh: `ui ux`, `ui/ux` e `design system` (526,9 mil instalações na data).
2. A máquina do usuário **já contém a coleção instalada**: `C:\Users\Dell\rustsound\.agents\skills\` tem exatamente o conjunto de 7 skills do repositório (`ui-ux-pro-max`, `design`, `design-system`, `ui-styling`, `brand`, `slides`, `banner-design`), com dezenas de arquivos idênticos por SHA-256 e os mesmos metadados (`author: claudekit`) nos SKILL.md de `design`/`design-system`.
3. O próprio projeto se identifica como "UI/UX Pro Max", nome do pacote `ui-ux-pro-max-cli`, e o repo se chama literalmente `ui-ux-pro-max-skill`.

**Ressalva:** outro agente está levantando o mesmo repositório em separado; este relatório corrobora independentemente o candidato, mas não substitui aquele levantamento. Sem a mensagem original do usuário, permanece a possibilidade de ele ter querido outra coleção (ver "Ambiguidade residual").

## Candidatos avaliados

| Candidato | Por que foi considerado | Conteúdo real verificado | Veredito |
|---|---|---|---|
| `nextlevelbuilder/ui-ux-pro-max-skill` | Nome literal "ui-ux", topo do catálogo skills.sh, instalado na máquina | Repo de 7 skills; `skill.json` "UI/UX Pro Max"; 31,4 MB no clone raso; MIT | **Selecionado** |
| `h0ds/ui-ux` | Repositório chamado literalmente `ui-ux` | README "Curated list for UI/UX Designers"; nenhum `SKILL.md` na árvore | Descartado: lista de links, não é coleção de skills |
| `hendurhance/ui-ux` | Repositório chamado literalmente `ui-ux` | README "UI/UX Design Learning Guide"; licença CC0; nenhum `SKILL.md` | Descartado: guia de aprendizado, não é coleção de skills |
| `plugin87/ux-ui-agent-skills` (XIAS) | Coleção real de UI/UX com "design-system doctrine", 26 skills | Árvore com 26 `SKILL.md` (a11y-audit, design-tokens, design-review, etc.); README próprio "UX/UI Agent Skills" | Descartado: nome invertido "UX/UI", conteúdo e skills diferentes, sem suporte a OpenCode declarado |
| `Kaivian/ui-ux-agent-skills` | Repositório "ui-ux" com skills de design | 13 `SKILL.md` (a11y-wcag-audit, ui-design-system, ux-audit-heuristics, etc.); README cita Claude Code, Cursor, Codex, Antigravity, Gemini CLI, Copilot, Windsurf e skills.sh | Descartado: conjunto diferente, sem OpenCode declarado |
| `evondev/evondevkit` → skill `ui-ux` | Skill de nome exato `ui-ux` no catálogo | `skills/ui-ux/SKILL.md` + referências de componentes; 1,6 mil instalações | Descartado: skill única dentro de um kit, não é a "coleção ui/ux" e tem pouca adoção |
| `rknall/claude-skills` → "UI/UX Design Review" | Nome de exibição literal "UI/UX Design Review" | Entrada do catálogo; skill única de revisão | Descartado: skill única de review, 630 instalações |
| `uxpilot-ai/frontend-design-skill` → `ui-design` | 255,9 mil instalações, muito citado | Uma skill `ui-design` (SKILL.md + references + agents) | Descartado: skill única de design, não coleção chamada ui/ux |
| `pbakaus/impeccable`, `uizze/uizze` | Coleções de design populares | Conjuntos de skills de design, mas não de UI/UX de interface no mesmo sentido | Descartado: adjacentes, sem correspondência de nome/conteúdo |
| `ui-ux` (npm) | Pacote npm com nome exato | "A react native design system based on clean design principles" (`cmaycumber/ui-ux`) | Descartado: design system React Native, não skills de agente |
| `bbylw/ui-ux-pro-max-skill-cn`, `ganavisk/nextlevelbuilder-ui-ux-pro-max-skill-Public`, `sickn33/agentic-awesome-skills`, `kimny1143/claude-code-template`, `openidumber/tailwind-shadcn-kit` etc. | Aparecem no catálogo com o mesmo slug `ui-ux-pro-max` | Mesmo slug/nome do skill original | Descartado como origem: são cópias/repackagings indexados; a atribuição do catálogo e do `skill.json` é de `nextlevelbuilder` |

Também foram testadas as consultas `site:skills.sh ui ux` (resultados dominados por `nextlevelbuilder/ui-ux-pro-max-skill`) e a rota `https://skills.sh/topic/ui-ux` (não existe; a categoria pública é `/topic/design`).

## Identificação selecionada

| Campo | Valor |
|---|---|
| Repositório | `nextlevelbuilder/ui-ux-pro-max-skill` |
| URL | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill |
| Site | https://uupm.cc |
| Skill/plugin | `ui-ux-pro-max` |
| Licença | **MIT** (LICENSE: "Copyright (c) 2024 Next Level Builder") |
| Versão | **2.15.0** (`skill.json`, `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json`) |
| Commit do clone raso | `08bf7cb659675b8a5a7957904bc36315f0f798fe` |
| Data do commit | `2026-12-22 09:05:36 +0800` (assunto: `feat(design): add optional WorldRouter logo provider (#622)`) |
| Tamanho do clone raso | 31.382.421 bytes (~30 MB, com `.git`) |
| Estrelas no GitHub | 166.498 (consulta de 2026-12-21) |
| Instalações no skills.sh | 526,9 mil (consulta de 2026-12-21) |

> A data do commit está em `+0800`; o relógio local da máquina marcava 2026-12-21. A data acima foi reproduzida exatamente como o git a armazena, sem conversão.

## Skills encontradas no repositório

Caminho base: `.claude/skills/` (o instalador também publica via `.agents/plugins/marketplace.json` e `.claude-plugin/marketplace.json`). Contagens do commit `08bf7cb`.

| Nome | Caminho | Descrição (resumo fiel do frontmatter) | Recursos |
|---|---|---|---|
| `ui-ux-pro-max` | `.claude/skills/ui-ux-pro-max` | Inteligência de UI/UX para web, mobile e desktop: páginas, componentes, design systems, acessibilidade, interação, layout responsivo, tipografia, cor, gráficos e implementação por stack. Base local pesquisável: 80 estilos (51 ativos), 194 paletas/perfis de produto, 74 pares de fontes, 141 diretrizes de UX, 105 ícones, 20 presets GSAP, 25 tipos de gráfico e 23 stacks. | `data/`, `references/`, `scripts/` — 92 arquivos, 3,95 MB |
| `design` | `.claude/skills/design` | Design abrangente: identidade de marca, tokens, UI styling, logo (55 estilos, Gemini/Atlas Cloud/MuAPI/MartLLM), programa de identidade corporativa (50 entregáveis), apresentações HTML (Chart.js), banners (22 estilos), ícones (15 estilos), fotos sociais. `author: claudekit`, MIT. | `data/`, `references/`, `scripts/` — 42 arquivos, 327 KB |
| `design-system` | `.claude/skills/design-system` | Arquitetura de tokens em três camadas (primitivo → semântico → componente), variáveis CSS, escalas de espaçamento/tipografia, especificações de componentes e slides estratégicos. `author: claudekit`, MIT. | `data/`, `references/`, `scripts/`, `templates/` — 34 arquivos, 211 KB |
| `ui-styling` | `.claude/skills/ui-styling` | Interfaces acessíveis com shadcn/ui (Radix + Tailwind), Tailwind utilitário e designs visuais em canvas. Inclui fontes de canvas (`canvas-fonts/` com OFL). `author: claudekit`, MIT. | `canvas-fonts/`, `references/`, `scripts/` — 98 arquivos, 5,78 MB |
| `brand` | `.claude/skills/brand` | Voz de marca, identidade visual, frameworks de mensagem, gestão de ativos e consistência. `author: claudekit`. | `references/`, `scripts/`, `templates/` — 19 arquivos, 128 KB |
| `slides` | `.claude/skills/slides` | Apresentações HTML estratégicas com Chart.js, tokens de design, layouts responsivos, fórmulas de copy e estratégias contextuais. `author: claudekit`. | `references/` — 6 arquivos, 20 KB |
| `banner-design` | `.claude/skills/banner-design` | Banners para redes sociais, anúncios, hero de site, criativos e impressão; múltiplas direções de arte; ações design/create/generate. `author: claudekit`, MIT. | `references/` — 2 arquivos, 12 KB |

## Estrutura e recursos do repositório

- `.claude/skills/` — as 7 skills acima (293 arquivos).
- `src/ui-ux-pro-max/` — fonte canônica da skill principal:
  - `data/` — 17 bases CSV/JSON (estilos, 194 produtos, paletas, tipografia, UX, gráficos, ícones, landing pages, motion, performance React, app interface) + `stacks/` (23 stacks: React, Next.js, Vue, Nuxt, Svelte, Astro, SwiftUI, React Native, Flutter, Tailwind, shadcn/ui, Jetpack Compose, Angular, Laravel, JavaFX, WPF, WinUI, Avalonia, Uno, UWP, Three.js, PySide6/Qt, HTML-Tailwind) + `catalog-summary.json`, `data-provenance.json`, `google-fonts.csv`/licenças e `phosphor-icons-upstream.json`.
  - `scripts/` — `search.py`, `core.py`, `design_system.py`, `preview.py`, `reasoning_contract.py`, `validate_data.py` + testes.
  - `templates/` — `base/` e `platforms/` com 23 JSON de plataforma, incluindo **`opencode.json`**.
- `cli/` — instalador npm `ui-ux-pro-max-cli` (bin `uipro`; dependências de runtime: `chalk`, `commander`, `ora`, `prompts`; dev: TypeScript, Bun, Playwright).
- `stack/` — projeto de demonstração "Claude Website Design Stack" (conhecimento + taste + feedback visual com Playwright/Chrome DevTools MCP; `package.json` privado, devDependency `playwright`).
- `gallery/`, `preview/`, `screenshots/`, `docs/` (`INSTALL.md`, `ime-composition.md`, journals), `projects/`, `scripts/`.
- `.claude-plugin/` e `.agents/plugins/` — manifests de marketplace/plugin.
- 13 arquivos README (inglês + 12 traduções: ar, az, fa, fr, id, ja, ko, tr, uk, vi, zh, zh-Hant; não há pt-BR).

## Dependências

- **Skill principal (busca/geração de design system):** Python 3.x, somente biblioteca padrão; nenhum pacote de terceiros e **nenhuma chamada de rede** nos scripts. No Windows o próprio README manda usar `python` em vez de `python3`.
- **Instalador CLI (opcional):** Node.js/npm para `npm install -g ui-ux-pro-max-cli` (ou `npx`). Não é necessário para copiar a skill manualmente.
- **Opcional:** as skills `design`, `banner-design`, `brand` etc. podem acionar geração de imagem/vídeo por provedores externos (Gemini, Atlas Cloud, MuAPI, MartLLM) quando o usuário quiser criar ativos visuais; isso exige credenciais/rede e está fora do núcleo offline de UI/UX.
- **Python** é o único pré-requisito real da skill `ui-ux-pro-max`.

## Compatibilidade com OpenCode

| Capacidade do harness | Situação |
|---|---|
| Skill nativa (`skill` tool) | **Sim.** SKILL.md com frontmatter YAML; `skill.json` lista `opencode`; há template dedicado `templates/platforms/opencode.json` que instala em `.opencode/skills/design/ui-ux-pro-max` |
| Instalação oficial | `uipro init --ai opencode` (README, linha 301); também `uipro init --ai universal` grava em `.agents/skills/` |
| `subagent` general/explore | Não requer |
| `todowrite` | Não requer |
| `shell` | **Necessário** para rodar `python .../search.py` (consultas, geração de design system, preview) |
| `read` / `write` / `edit` | Sim — ler as bases CSV/MD e aplicar as regras no código do projeto |
| `grep` / `glob` | Sim — útil para localizar regras e arquivos de referência |
| `webfetch` / `websearch` | Não necessários para o núcleo (scripts sem rede); úteis só para consultar documentação externa ou gerar ativos via serviços externos |
| `generate_image` | Opcional, para as skills de design/banner/logo |

Veredito de compatibilidade: **alta**. É uma skill de instruções + scripts Python locais, sem hooks, sem daemon e sem dependência de ferramentas específicas do Claude Code.

## Evidência local (máquina do usuário)

- `C:\Users\Dell\rustsound\.agents\skills\` contém as 7 skills da coleção. Comparação por SHA-256 com o clone do repositório:
  - `ui-ux-pro-max`: 40 de 68 arquivos locais idênticos (o restante difere por versão; a cópia local tem 79 estilos, o HEAD tem 80).
  - `design`: 19/35; `design-system`: 15/27; `ui-styling`: 11/16; `brand`: 8/18; `slides`: 2/6; `banner-design`: 1/2.
  - O conjunto dos 7 nomes é exatamente o conjunto do repositório, e os metadados `author: claudekit` batem.
- `C:\Users\Dell\.gemini\antigravity-cli\skills\ui-ux-pro-max\` tem uma cópia mais antiga (descrição "50+ styles, 97 palettes...") e `ui-ux-designer\` é outra skill comunitária, instalada junto de uma biblioteca grande.
- Não há nada com nome `ui/ux` ou `ui-ux` em `D:\projects\NorteEco` nem em `C:\Users\Dell\.config\opencode`.

## Ambiguidade residual

- "ui/ux" não é um identificador único: há pelo menos `plugin87/ux-ui-agent-skills` (26 skills, doutrina de design system), `Kaivian/ui-ux-agent-skills` (13 skills) e skills avulsas chamadas `ui-ux` / "UI/UX Design Review".
- A identificação se apoia no uso real da máquina e na dominância do catálogo, não em uma URL do usuário. Se a mensagem original tiver vindo de uma lista com outros itens, vale confirmar com o usuário.
- `nextlevelbuilder` empacota skills cujo SKILL.md atribui autoria a `claudekit` (ClaudeKit.cc); a coleção é do repositório, mas a linhagem de alguns arquivos é de terceiros. Os ativos embutidos (fontes Google, ícones Phosphor) têm licenças próprias (OFL/MIT) além da licença MIT do repositório.

## Recomendação

1. Se o objetivo for a coleção UI/UX: usar `nextlevelbuilder/ui-ux-pro-max-skill`, skill `ui-ux-pro-max` (MIT, offline, Python stdlib, suporte nativo a OpenCode). É a identificação mais provável e bem evidenciada.
2. Instalar **apenas a skill `ui-ux-pro-max`** em `.opencode/skills/` (ou `.agents/skills/` universal), e não o repositório inteiro: as outras 6 skills são de design/branding/slides, somam vários MB e algumas dependem de geração de imagem externa.
3. Confirmar com o usuário antes de instalar em `D:\projects\NorteEco\.opencode\skills` (nada foi instalado nesta pesquisa).
4. Se o usuário quis dizer outra coleção, pedir a URL ou um trecho da mensagem original; os candidatos `plugin87/ux-ui-agent-skills` e `Kaivian/ui-ux-agent-skills` são as alternativas reais mais próximas.
