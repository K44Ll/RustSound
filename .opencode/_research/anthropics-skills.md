# Pesquisa: anthropics/skills

- **URL**: https://github.com/anthropics/skills
- **Clone local**: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\anthropics-skills`
- **Commit**: `c82f95bc9d46711013adb11f692bcd915f559ce0`
- **Data do último commit**: 2026-12-04 09:28:56 -0800
- **Licença**: sem LICENSE na raiz; cada skill tem `LICENSE.txt` próprio = **Apache License 2.0** (18 arquivos; `frontend-design` com texto ligeiramente menor). `THIRD_PARTY_NOTICES.md` cobre componentes embutidos: fontes SIL OFL 1.1 (canvas-design), imageio/imageio-ffmpeg (BSD-2), FFmpeg 7.0.2 (GPLv3), Pillow (MIT-CMU/HPND).
- **Tamanho do repo**: ~12,3 MB (sem `.git`)
- **Idioma**: instruções em inglês
- **Skills**: 19 pastas com `SKILL.md` + `template/SKILL.md` (template-skill) + `spec/agent-spec.md` (aponta para agentskills.io)

## Contexto do repositório

O README descreve o repo como demonstração/educação de Skills para Claude: "folders of instructions, scripts, and resources that Claude loads dynamically". Distribuição oficial via plugin marketplace do Claude Code (`.claude-plugin/marketplace.json` cria plugins `document-skills`, `example-skills`, `claude-api`, `academy-guide`, `discernment-nudge`) ou Claude.ai/API. O formato de uma skill é apenas: pasta + `SKILL.md` com frontmatter YAML (`name`, `description` obrigatórios) + markdown. O README confirma que só `name` e `description` são obrigatórios no frontmatter.

## Inventário de skills

| Nome | Caminho | Descrição (resumo) | Recursos auxiliares |
|---|---|---|---|
| academy-guide | `skills/academy-guide/` | Recomenda cursos/tutoriais da Claude Academy em respostas sobre como usar Claude; busca catálogo JSON online | `LICENSE.txt` |
| algorithmic-art | `skills/algorithmic-art/` | Arte generativa p5.js com sementes e exploração paramétrica; cria filosofia algorítmica (.md) e HTML interativo | `templates/viewer.html` (21 KB, template obrigatório com branding Anthropic), `templates/generator_template.js`, `LICENSE.txt` |
| brand-guidelines | `skills/brand-guidelines/` | Aplica cores/tipografia oficiais da Anthropic (Poppins/Lora) a artefatos | `LICENSE.txt` |
| canvas-design | `skills/canvas-design/` | Cria arte visual em .png/.pdf a partir de uma "filosofia de design" escrita em .md | `canvas-fonts/` (81 arquivos, 54 TTF, 5,3 MB, OFL), `LICENSE.txt` |
| claude-api | `skills/claude-api/` | Referência gigante da Claude API/SDK: modelos, preços, streaming, tool use, MCP, agents, caching, migração | 111 arquivos .md (~2,4 MB): `shared/`, `python/`, `typescript/`, `java/`, `go/`, `ruby/`, `csharp/`, `php/`, `curl/`, scripts (`evals/report/*.mjs`, `latency_probe.py`, `prefix_diff.py`, `drop_block_probe.py`), `LICENSE.txt` |
| discernment-nudge | `skills/discernment-nudge/` | Comportamental: após resposta substancial, anexa 2-3 perguntas de acompanhamento específicas para o usuário checar fatos, raciocínio e contexto ausente (no máximo 1x por conversa) | `LICENSE.txt` |
| doc-coauthoring | `skills/doc-coauthoring/` | Workflow guiado de co-autoria de documentos (propostas, specs, RFCs) em 3 estágios: contexto, refinamento por seção, reader testing | nenhum (só SKILL.md) |
| docx | `skills/docx/` | Criação/edição/análise de Word (.docx/.dotx), tracked changes, comentários | `scripts/` (accept_changes, comment, merge_runs, `office/` com schemas XSD ECMA/ISO, validators, helpers, `templates/*.xml`), `LICENSE.txt` |
| frontend-design | `skills/frontend-design/` | Orientação de design visual distinto e intencional para UI (tipografia, paleta, crítica) | `LICENSE.txt` |
| internal-comms | `skills/internal-comms/` | Formatos de comunicação interna (3P updates, newsletter, FAQ) | `examples/` (4 .md), `LICENSE.txt` |
| mcp-builder | `skills/mcp-builder/` | Guia para construir servidores MCP de alta qualidade (Python/FastMCP ou Node/TS SDK v1/v2) com fases de pesquisa, implementação, teste e avaliação | `reference/` (5 .md), `scripts/` (connections.py, evaluation.py, example_evaluation.xml, requirements.txt), `LICENSE.txt` |
| pdf | `skills/pdf/` | Tudo sobre PDF: ler/extrair texto/tabelas, mesclar, dividir, rotacionar, marcar d'água, criar, formulários, criptografar, OCR | `REFERENCE.md`, `FORMS.md`, `scripts/` (10 .py: forms, bounding boxes, conversão p/ imagem), `LICENSE.txt` |
| pptx | `skills/pptx/` | Criar/editar/ler PowerPoint (.pptx/.potx): decks, templates, charts, QA visual | `scripts/` (add_slide, apply_theme.js, clean, slide_text, thumbnail, `office/` schemas/validators/helpers), `LICENSE.txt` |
| skill-creator | `skills/skill-creator/` | Criar/melhorar skills e medir performance: evals, benchmark com variância, otimização da description | `agents/` (grader, comparator, analyzer), `references/schemas.md`, `scripts/` (aggregate_benchmark, generate_report, improve_description, package_skill, quick_validate, run_eval, run_loop, utils), `eval-viewer/` (generate_review.py, viewer.html), `assets/eval_review.html`, `LICENSE.txt` |
| slack-gif-creator | `skills/slack-gif-creator/` | GIFs animados otimizados para Slack com utilitários PIL de easing, validação, composição | `core/` (easing, frame_composer, gif_builder, validators), `requirements.txt`, `LICENSE.txt` |
| theme-factory | `skills/theme-factory/` | Aplica temas (10 prontos: cores + fontes) a slides/HTML/docs ou gera tema novo | `theme-showcase.pdf`, `themes/` (10 .md), `LICENSE.txt` |
| web-artifacts-builder | `skills/web-artifacts-builder/` | Cria artefatos HTML multi-componente estilo claude.ai com React 18 + TS + Vite + Tailwind + shadcn/ui | `scripts/init-artifact.sh` (bash, instala pnpm), `scripts/bundle-artifact.sh`, `scripts/shadcn-components.tar.gz`, `LICENSE.txt` |
| webapp-testing | `skills/webapp-testing/` | Testa apps web locais com Playwright (screenshots, logs, DOM) | `scripts/with_server.py`, `examples/` (3 .py), `LICENSE.txt` |
| xlsx | `skills/xlsx/` | Criar/editar/analisar planilhas (.xlsx/.xlsm/.csv/.tsv), fórmulas, modelos financeiros, recálculo | `scripts/recalc.py`, `office/` (schemas/validators/helpers), `LICENSE.txt` |

Template: `template/SKILL.md` (template-skill, 6 linhas).

## Funcionalidades específicas de agentes (Claude Code / Claude.ai / Cowork)

O que os arquivos assumem do ambiente hospedeiro:

1. **Ferramentas do harness Claude**:
   - `Read tool` (algorithmic-art) → no OpenCode: `read`.
   - `view tool` (pptx, QA visual de imagens) → no OpenCode: `read` (aceita imagens).
   - `WebFetch` (mcp-builder, claude-api) → no OpenCode: `webfetch`.
   - "web search" (mcp-builder, claude-api) → `websearch`.
   - `AskUserQuestion` (claude-api, detecção de linguagem) → no OpenCode não existe; fazer pergunta em texto.
   - `ToolSearch` (claude-api) → não existe no OpenCode.
   - `TodoWrite`/`TodoList` (skill-creator) → no OpenCode: `todowrite`.
   - `present_files` (skill-creator, empacotar `.skill`) → não existe no OpenCode.
2. **Artefatos claude.ai**: `create_file`/`str_replace` (doc-coauthoring), entrega como "artifact" interativo (algorithmic-art, web-artifacts-builder, theme-factory). No OpenCode não há artefatos: a saída vira arquivo no disco (`write`/`edit`) e o preview é responsabilidade do usuário.
3. **Sub-agentes**: doc-coauthoring ("sub-agents ... e.g., in Claude Code"), skill-creator (spawn de subagentes para testes/baseline/grader), pptx (QA visual por subagente), claude-api (`Task tool`, subagentes analisadores). No OpenCode: tool `subagent` com agentes `general`/`explore` (sempre em background, resultado não-imediato).
4. **Claude Code CLI**: skill-creator usa `claude -p` via `scripts/run_loop.py`/`run_eval.py` para otimização da description; `run_loop.py` recebe `--model <model-id-powering-this-session>`. No OpenCode não há `claude` CLI; precisaria adaptar para `opencode run` (ou pular).
5. **Slash commands**: claude-api define subcomandos estilo `/claude-api <subcommand>` (migrate, prompt-audit, harness-audit, upgrade, api-version, cost-optimize, latency-optimize, build-eval, hillclimb, preserved-thinking-migration). No OpenCode podem virar comandos customizados ou apenas texto no prompt.
6. **Distribuição por plugin marketplace**: `.claude-plugin/marketplace.json` é específico do Claude Code; irrelevante para OpenCode (que usa `.opencode/skills/`).
7. **Plataformas nomeadas**: Claude.ai, Cowork, Claude Code (seções inteiras dedicadas no skill-creator e claude-api), Claude Agent SDK, Managed Agents.

## O que precisaria ser adaptado para OpenCode

| Item | Situação | Adaptação |
|---|---|---|
| Frontmatter `license:` | Campo extra além de `name`/`description` | Remover (ou manter; não é usado pelo skill tool) e manter `LICENSE.txt` na pasta |
| Nomes de ferramentas | `Read`, `view`, `WebFetch`, `AskUserQuestion`, `ToolSearch`, `TodoWrite`, `Task` | Reescrever para `read`, `webfetch`, `websearch`, `todowrite`, `subagent` (agents `general`/`explore`); `AskUserQuestion` → pergunta em texto |
| Artefatos | `create_file`/`str_replace`/links de artefato | `write`/`edit` em arquivos locais; sem preview interativo |
| Subagentes | Assumem spawn síncrono e paralelo | OpenCode roda subagentes em background com retorno assíncrono; fluxos do skill-creator precisam de re-desenho |
| Shell | Exemplos em bash: `zip`, `unzip`, `rm`, `ls`, `nohup`, `&`, `pdftoppm`, heredocs | Neste ambiente é PowerShell (win32); usar Git Bash/WSL ou re-commands (POSIX) em Windows |
| `/tmp` | skill-creator e webapp-testing gravam em `/tmp` | Trocar por `C:\Users\Dell\AppData\Local\Temp\opencode` |
| Dependências "preinstaladas" | docx diz `docx` npm preinstalado; pptx `pptxgenjs`, `react-icons`, `sharp`; xlsx `openpyxl`, `pandas`, `markitdown` | Nada disso está garantido no OpenCode; precisa checar/instalar |
| LibreOffice/Poppler | docx/pptx/xlsx dependem de `soffice` e `pdftoppm` | Podem não existir no Windows; verificar antes de instalar essas skills |
| Modelo da sessão | skill-creator passa `--model` da sessão | No OpenCode o equivalente seria o model ID atual (ex.: `opencode/subq-savant-1.4-free`) |
| Subcomandos `/claude-api` | Slash commands do Claude Code | Comandos customizados do OpenCode ou uso em texto |

## Dependências externas por skill

- **Sem dependências (só prosa/markdown)**: academy-guide (precisa de fetch de URL), brand-guidelines, discernment-nudge, doc-coauthoring, frontend-design, internal-comms, theme-factory (só exibição de PDF).
- **docx**: `docx` (npm), `pandoc`, LibreOffice (`soffice`), `pdftoppm` (Poppler).
- **pptx**: `pptxgenjs` (npm; opcionais `react-icons`, `react`, `react-dom`, `sharp`), `python-pptx`, `Pillow`, `defusedxml`, `lxml` (pip), LibreOffice, `pdftoppm`.
- **xlsx**: `openpyxl`, `pandas`, `markitdown` (pip), LibreOffice.
- **pdf**: `pypdf`, `pdfplumber`, `reportlab`, `pytesseract`+`pdf2image` (OCR), `pdftotext`/`pdfimages` (poppler), `qpdf`, opcional `pdftk`.
- **algorithmic-art / canvas-design**: p5.js via CDN; fontes locais para canvas-design.
- **slack-gif-creator**: `pillow>=10`, `imageio>=2.31`, `imageio-ffmpeg>=0.4.9`, `numpy>=1.24`.
- **webapp-testing**: Playwright (Python) + navegadores.
- **web-artifacts-builder**: Node 18+, `pnpm` (o script instala globalmente), bash.
- **mcp-builder**: `anthropic>=0.39.0`, `mcp>=1.1.0` (requirements.txt); rede para docs do MCP/SDK.
- **claude-api**: nenhuma para ler docs; SDKs por linguagem quando for gerar código; rede para docs ao vivo.
- **skill-creator**: Python; `claude` CLI (só para otimização de description); navegador opcional (viewer).

## Redundâncias observadas

1. **docx, pptx e xlsx** embutem cópias praticamente idênticas de `scripts/office/` (schemas XSD ECMA/ISO, `validators/{base,docx,pptx,redlining}.py`, `helpers/pptx_*.py`, `soffice.py`). Instalar as três duplica centenas de arquivos (~99% iguais). Poderia ser uma pasta compartilhada.
2. **Estética/design**: `brand-guidelines`, `frontend-design`, `theme-factory` e `canvas-design` sobrepõem orientação de estilo; `algorithmic-art` e `canvas-design` compartilham o padrão "filosofia → expressão".
3. **Comportamentais**: `academy-guide` e `discernment-nudge` não são skills de ferramenta, são instruções de comportamento anexadas ao prompt.
4. `claude-api` já contém muito do que `mcp-builder` cobre sobre MCP (mas em nível de uso da API, não de construção de servidor).

## Recomendação por skill

| Skill | Recomendação | Motivo |
|---|---|---|
| academy-guide | **Descartar** | Conteúdo de marketing/aprendizado sobre produtos Claude (academy.claude.com); inútil para um agente OpenCode e depende de catálogo JSON remoto. |
| algorithmic-art | **Adaptar** | Boa skill criativa; trocar "artifact" por arquivo HTML local, `Read tool` já mapeia para `read`. Template com branding Anthropic é opcional (pode restilizar). |
| brand-guidelines | **Descartar** | Identidade visual da Anthropic; só faria sentido se o output devesse ser "estilo Anthropic". Baixo valor. |
| canvas-design | **Instalar** | Genérica e agnóstica de harness (usa shell + arquivos); fontes OFL embutidas. Exige libs Python para gerar PDF. |
| claude-api | **Adaptar** (só se necessário) | Excelente referência, mas é 2,4 MB sobre a API da Anthropic, não sobre OpenCode; trocar WebFetch→webfetch, AskUserQuestion→texto. |
| discernment-nudge | **Instalar** | Puro prompt, sem ferramentas; 100% compatível. |
| doc-coauthoring | **Adaptar** | Workflow útil; mapear `create_file`/`str_replace` → `write`/`edit` e sub-agentes → `subagent general`. |
| docx | **Instalar** (condicional) | Alta utilidade; requer npm `docx`, pandoc, LibreOffice e Poppler no Windows. |
| frontend-design | **Instalar** | Apenas orientação textual; sem dependências. |
| internal-comms | **Instalar** | Markdown puro + exemplos; sem dependências. |
| mcp-builder | **Instalar** | Compatível; trocar WebFetch → `webfetch` e web search → `websearch`. |
| pdf | **Instalar** | Muito útil; Python libs + poppler/qpdf a instalar. |
| pptx | **Instalar** (condicional) | Muito útil; depende de `pptxgenjs`, python-pptx, LibreOffice, `pdftoppm`; "view tool" → `read`. |
| skill-creator | **Adaptar** | O guia de escrita e o viewer valem; a otimização de description depende do `claude` CLI (não existe no OpenCode) e o fluxo de subagentes precisa ser re-desenhado para o `subagent` assíncrono. |
| slack-gif-creator | **Instalar** | Python + PIL, multiplataforma; instalar pillow/imageio/numpy. |
| theme-factory | **Instalar** | Temas em markdown; o PDF de showcase pode ser lido via `read`. |
| web-artifacts-builder | **Adaptar/Descartar** | Conceito "claude.ai artifact" inexistente no OpenCode; scripts bash instalam pnpm globalmente. Só vale como scaffolding React/shadcn se reescrito para PowerShell/arquivos locais. |
| webapp-testing | **Instalar** | Playwright funciona no Windows; só requer playwright + browsers. |
| xlsx | **Instalar** (condicional) | Muito útil; requer openpyxl/pandas/markitdown e LibreOffice para recálculo. |

## Notas de qualidade observadas

- Várias skills declaram dependências "preinstaladas" (docx, pptx, xlsx) que refletem o sandbox da Anthropic, não um ambiente OpenCode.
- Scripts bash (`init-artifact.sh`, `bundle-artifact.sh`, `viewer.html` helpers) são POSIX; em Windows precisa Git Bash/WSL.
- `pptx` e `docx` foram claramente escritas e testadas contra um sandbox com LibreOffice/Poppler.
- O repo está ativo (último commit 2026-12-04) e é o repo oficial de referência da Anthropic para skills.
