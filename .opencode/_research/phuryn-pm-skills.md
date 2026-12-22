# Pesquisa: phuryn/pm-skills

- **URL**: https://github.com/phuryn/pm-skills
- **Autor**: Pawel Huryn (pawel@productcompass.pm, https://www.productcompass.pm)
- **Licença**: MIT (LICENSE: "MIT License, Copyright (c) 2026 Pawel Huryn") — permite copiar, adaptar e redistribuir mantendo o aviso de copyright.
- **Commit inspecionado**: `9af7bfd0bc47fdad43c2eaa7a43cd13918e7aaef` em **2026-11-08 23:45:25 +0100** (clone raso; só o último commit disponível)
- **Versão do marketplace**: 2.3.0 (`.claude-plugin/marketplace.json`)
- **Clone local**: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\phuryn-pm-skills`
- **Resumo**: 72 skills + 42 comandos em 9 plugins. Skills em markdown puro (frontmatter mínimo: `name` + `description`), voltadas a Product Management. O próprio README documenta uso com OpenCode ("copy skill folders to `.opencode/skills/`", apenas skills).

## Estrutura do repositório

```
pm-skills/
├── .claude-plugin/marketplace.json   ← manifesto do marketplace (Claude)
├── .cursor-plugin/marketplace.json   ← manifesto do marketplace (Cursor)
├── .docs/images/                    ← imagens do README
├── .github/workflows/               ← CI (tests, tag-on-merge)
├── AGENTS.md                        ← ponteiro para CLAUDE.md
├── CLAUDE.md                        ← regras de manutenção do repo
├── README.md, CHANGELOG.md, CONTRIBUTING.md, LICENSE
├── validate_plugins.py              ← validador (Python stdlib)
├── tests/                           ← unittest (consistência de docs/versões)
└── pm-<domínio>/                    ← 9 plugins, cada um com:
    ├── .claude-plugin/plugin.json
    ├── .cursor-plugin/plugin.json
    ├── README.md
    ├── skills/<nome>/SKILL.md      ← 1 arquivo por skill, nada mais
    └── commands/<nome>.md         ← comandos slash (Claude/Cowork)
```

**Não existe** nenhum diretório `references/`, `scripts/`, `templates/` ou `assets/` em nenhuma skill: todas as 72 são um único `SKILL.md`. Arquivos são UTF-8, CRLF no working tree (`.gitattributes`: `* text=auto` normaliza para LF no git).

## Inventário das 72 skills

Legenda de recomendação: **INSTALAR** = usar como está; **ADAPTAR** = pequenas edições antes de usar; **DESCARTAR** = não tem conteúdo próprio.

### pm-product-discovery (13 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| brainstorm-ideas-existing | pm-product-discovery/skills/brainstorm-ideas-existing | Ideação multi-perspectiva (PM/Designer/Engenheiro) para produto existente | SKILL.md | INSTALAR |
| brainstorm-ideas-new | pm-product-discovery/skills/brainstorm-ideas-new | Ideação multi-perspectiva para produto novo | SKILL.md | INSTALAR |
| brainstorm-experiments-existing | pm-product-discovery/skills/brainstorm-experiments-existing | Experimentos de validação p/ produto existente (protótipos, A/B, spikes, fake door) | SKILL.md | INSTALAR |
| brainstorm-experiments-new | pm-product-discovery/skills/brainstorm-experiments-new | Pretotypes e hipóteses XYZ p/ produto novo (Alberto Savoia, _The Right It_) | SKILL.md | INSTALAR |
| identify-assumptions-existing | pm-product-discovery/skills/identify-assumptions-existing | Assunções de risco em 4 áreas: Valor, Usabilidade, Viabilidade, Factibilidade | SKILL.md | INSTALAR |
| identify-assumptions-new | pm-product-discovery/skills/identify-assumptions-new | Assunções em 8 categorias de risco (inclui GTM, Estratégia, Time, Ética) | SKILL.md | INSTALAR |
| prioritize-assumptions | pm-product-discovery/skills/prioritize-assumptions | Matriz Impacto × Risco com experimentos sugeridos | SKILL.md | INSTALAR |
| prioritize-features | pm-product-discovery/skills/prioritize-features | Prioriza backlog (impacto, esforço, risco, alinhamento) com top 5 | SKILL.md | INSTALAR |
| analyze-feature-requests | pm-product-discovery/skills/analyze-feature-requests | Categoriza e prioriza pedidos de clientes por tema e alinhamento estratégico | SKILL.md | INSTALAR |
| opportunity-solution-tree | pm-product-discovery/skills/opportunity-solution-tree | Opportunity Solution Tree (Teresa Torres): outcome → oportunidades → soluções → experimentos | SKILL.md | INSTALAR |
| interview-script | pm-product-discovery/skills/interview-script | Roteiro de entrevista com clientes (princípios Mom Test, perguntas JTBD) | SKILL.md | INSTALAR |
| summarize-interview | pm-product-discovery/skills/summarize-interview | Resume transcrição de entrevista em template JTBD + sinais de satisfação + ações | SKILL.md | INSTALAR |
| metrics-dashboard | pm-product-discovery/skills/metrics-dashboard | Desenha dashboard de métricas (North Star, inputs, saúde, alertas) | SKILL.md | INSTALAR |

### pm-product-strategy (12 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| product-strategy | pm-product-strategy/skills/product-strategy | Product Strategy Canvas de 9 seções (visão → defensibilidade) | SKILL.md; link externo p/ template PPTX (Google Slides) | INSTALAR |
| startup-canvas | pm-product-strategy/skills/startup-canvas | Startup Canvas = estratégia (9 seções) + modelo de negócio (custos/receita) | SKILL.md; template PPTX externo | INSTALAR |
| product-vision | pm-product-strategy/skills/product-vision | Brainstorm de visão de produto inspiradora, alcançável e emocional | SKILL.md | INSTALAR |
| value-proposition | pm-product-strategy/skills/value-proposition | Value proposition em 6 partes JTBD (Who/Why/before/How/after/Alternatives) | SKILL.md; template PPTX externo | INSTALAR |
| lean-canvas | pm-product-strategy/skills/lean-canvas | Lean Canvas (Ash Maurya) | SKILL.md | INSTALAR |
| business-model | pm-product-strategy/skills/business-model | Business Model Canvas com os 9 blocos | SKILL.md | INSTALAR |
| monetization-strategy | pm-product-strategy/skills/monetization-strategy | 3-5 estratégias de monetização com fit, riscos e experimentos | SKILL.md | INSTALAR |
| pricing-strategy | pm-product-strategy/skills/pricing-strategy | Modelos de preço, análise competitiva, WTP, elasticidade, experimentos | SKILL.md | INSTALAR |
| swot-analysis | pm-product-strategy/skills/swot-analysis | SWOT com recomendações acionáveis | SKILL.md | INSTALAR |
| pestle-analysis | pm-product-strategy/skills/pestle-analysis | PESTLE do macroambiente | SKILL.md | INSTALAR |
| porters-five-forces | pm-product-strategy/skills/porters-five-forces | Cinco Forças de Porter | SKILL.md | INSTALAR |
| ansoff-matrix | pm-product-strategy/skills/ansoff-matrix | Matriz de Ansoff para caminhos de crescimento | SKILL.md | INSTALAR |

### pm-execution (18 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| create-prd | pm-execution/skills/create-prd | PRD enxuto de 8 seções (Summary, Contacts, Background, Objective, Segments, Value Props, Solution, Release); detalhado sob pedido | SKILL.md | INSTALAR |
| brainstorm-okrs | pm-execution/skills/brainstorm-okrs | 3 conjuntos alternativos de OKRs de time alinhados à empresa | SKILL.md | INSTALAR |
| outcome-roadmap | pm-execution/skills/outcome-roadmap | Converte roadmap de features em roadmap de outcomes | SKILL.md | INSTALAR |
| sprint-plan | pm-execution/skills/sprint-plan | Planejamento de sprint: capacidade, seleção, dependências, riscos | SKILL.md | INSTALAR |
| retro | pm-execution/skills/retro | Facilita retrospectiva (Start/Stop/Continue, 4Ls, Sailboat) com ações priorizadas | SKILL.md | INSTALAR |
| release-notes | pm-execution/skills/release-notes | Release notes voltadas ao usuário a partir de tickets/PRD/changelog | SKILL.md | INSTALAR |
| pre-mortem | pm-execution/skills/pre-mortem | Pre-mortem com Tigers / Paper Tigers / Elephants e classificação por urgência | SKILL.md | INSTALAR |
| stakeholder-map | pm-execution/skills/stakeholder-map | Mapa Poder × Interesse + plano de comunicação por quadrante | SKILL.md | INSTALAR |
| summarize-meeting | pm-execution/skills/summarize-meeting | Transcrição → ata estruturada (decisões, pontos, action items) | SKILL.md | INSTALAR |
| user-stories | pm-execution/skills/user-stories | User stories com 3 C's, INVEST, design links e critérios de aceite | SKILL.md | ADAPTAR: placeholders `$PRODUCT`/`$FEATURE`/`$DESIGN`/`$ASSUMPTIONS` |
| job-stories | pm-execution/skills/job-stories | Job stories "When… I want… so I can…" com critérios de aceite | SKILL.md | ADAPTAR: mesmos placeholders nomeados |
| wwas | pm-execution/skills/wwas | Backlog items no formato Why-What-Acceptance | SKILL.md | ADAPTAR: mesmos placeholders nomeados |
| test-scenarios | pm-execution/skills/test-scenarios | Cenários de teste a partir de user stories (caminho feliz, bordas, erros) | SKILL.md | ADAPTAR: `$PRODUCT`/`$USER_STORY`/`$CONTEXT` |
| dummy-dataset | pm-execution/skills/dummy-dataset | Datasets fictícios realistas (CSV, JSON, SQL, script Python) | SKILL.md | ADAPTAR: `$ROWS`/`$COLUMNS`/`$FORMAT`/`$CONSTRAINTS` aparecem até dentro do template Python |
| prioritization-frameworks | pm-execution/skills/prioritization-frameworks | Referência a 9 frameworks (Opportunity Score, ICE, RICE, Kano, MoSCoW…) | SKILL.md; templates externos (Google Sheets/PDF) | INSTALAR |
| strategy-red-team | pm-execution/skills/strategy-red-team | Red-team de PRD/roadmap/estratégia: assunções críticas, kill criteria, teste mais barato | SKILL.md | INSTALAR (modo cross-model cita Codex/Gemini; opcional e ignorável) |
| live-qa | pm-execution/skills/live-qa | Q&A ao vivo (all-hands, AMA, webinar): coleta, moderação, respostas, follow-up | SKILL.md | ADAPTAR: seções de AskOne MCP; sem MCP resta o método |
| live-polls | pm-execution/skills/live-polls | Enquetes, dot-voting, voto de confiança, word cloud, quiz em reuniões | SKILL.md | ADAPTAR: idem AskOne MCP |

### pm-market-research (8 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| user-personas | pm-market-research/skills/user-personas | 3 personas refinadas a partir de dados (JTBD, dores, ganhos, insight inesperado) | SKILL.md | INSTALAR |
| market-segments | pm-market-research/skills/market-segments | 3-5 segmentos de mercado com demografia, JTBD e fit de produto | SKILL.md | INSTALAR |
| user-segmentation | pm-market-research/skills/user-segmentation | Segmenta usuários a partir de feedback (mínimo 3 segmentos comportamentais) | SKILL.md | INSTALAR |
| customer-journey-map | pm-market-research/skills/customer-journey-map | Jornada do cliente ponta a ponta (etapas, touchpoints, emoções, dores, oportunidades) | SKILL.md | INSTALAR |
| market-sizing | pm-market-research/skills/market-sizing | TAM/SAM/SOM com abordagens top-down e bottom-up | SKILL.md | INSTALAR (usa busca web) |
| competitor-analysis | pm-market-research/skills/competitor-analysis | 5 concorrentes diretos, forças/fraquezas, oportunidades de diferenciação | SKILL.md | INSTALAR (usa busca web) |
| sentiment-analysis | pm-market-research/skills/sentiment-analysis | Análise de sentimento e temas por segmento a partir de feedback | SKILL.md | INSTALAR |
| survey-design | pm-market-research/skills/survey-design | Desenho/revisão de surveys (NPS, CSAT, CES, pricing, in-app) | SKILL.md | INSTALAR (cita AskOne como ferramenta de poll ao vivo) |

### pm-data-analytics (3 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| sql-queries | pm-data-analytics/skills/sql-queries | SQL a partir de linguagem natural (BigQuery, PostgreSQL, MySQL, Snowflake…) | SKILL.md | INSTALAR |
| cohort-analysis | pm-data-analytics/skills/cohort-analysis | Coortes: curvas de retenção, adoção de features, tendências por segmento | SKILL.md | INSTALAR |
| ab-test-analysis | pm-data-analytics/skills/ab-test-analysis | Significância estatística, tamanho de amostra, IC, recomendação ship/extend/stop | SKILL.md | INSTALAR (geração/execução de Python via shell, se disponível) |

### pm-go-to-market (6 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| gtm-strategy | pm-go-to-market/skills/gtm-strategy | Estratégia GTM completa: canais, mensagem, métricas, cronograma de lançamento | SKILL.md | INSTALAR |
| beachhead-segment | pm-go-to-market/skills/beachhead-segment | Primeiro segmento beachhead (dor ardente, WTP, share conquistável, referral) | SKILL.md | INSTALAR |
| ideal-customer-profile | pm-go-to-market/skills/ideal-customer-profile | ICP com demografia, comportamentos, JTBD e necessidades | SKILL.md | INSTALAR |
| growth-loops | pm-go-to-market/skills/growth-loops | 5 tipos de growth loop (viral, uso, colaboração, UGC, referral) | SKILL.md | INSTALAR |
| gtm-motions | pm-go-to-market/skills/gtm-motions | 7 motions GTM (inbound, outbound, paid, comunidade, parceiros, ABM, PLG) | SKILL.md | INSTALAR |
| competitive-battlecard | pm-go-to-market/skills/competitive-battlecard | Battlecard de vendas contra um concorrente específico | SKILL.md | INSTALAR (usa busca web) |

### pm-marketing-growth (5 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| marketing-ideas | pm-marketing-growth/skills/marketing-ideas | 5 ideias de marketing criativas e de baixo custo | SKILL.md | INSTALAR |
| positioning-ideas | pm-marketing-growth/skills/positioning-ideas | 5 ideias de posicionamento diferenciado com racional | SKILL.md | INSTALAR |
| value-prop-statements | pm-marketing-growth/skills/value-prop-statements | Statements de valor para marketing, vendas e onboarding | SKILL.md | INSTALAR |
| product-name | pm-marketing-growth/skills/product-name | 5 nomes de produto com racional, fit de marca e memorabilidade | SKILL.md | INSTALAR |
| north-star-metric | pm-marketing-growth/skills/north-star-metric | North Star Metric + 3-5 input metrics, classificando o business game | SKILL.md | INSTALAR |

### pm-toolkit (4 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| review-resume | pm-toolkit/skills/review-resume | Revisão de currículo de PM contra 10 boas práticas (XYZ+S, keywords, estrutura) | SKILL.md | ADAPTAR: `$RESUME`/`$JOB_POSTING` |
| draft-nda | pm-toolkit/skills/draft-nda | Minuta de NDA entre duas partes (disclaimer jurídico incluído) | SKILL.md | ADAPTAR: `$COMPANY_ONE_*`, `$COMPANY_TWO_*`, `$INFORMATION_TYPES`, `$JURISDICTION` |
| privacy-policy | pm-toolkit/skills/privacy-policy | Minuta de política de privacidade (GDPR/CCPA, cláusulas p/ revisão jurídica) | SKILL.md | ADAPTAR: `$PRODUCT_NAME`, `$COMPANY_NAME`, `$CONTACT_EMAIL`, `$INFORMATION_TYPES`, `$JURISDICTION`… |
| grammar-check | pm-toolkit/skills/grammar-check | Revisão de gramática, lógica e fluxo com correções pontuais | SKILL.md | ADAPTAR: `$OBJECTIVE`/`$TEXT` |

### pm-ai-shipping (3 skills)

| Skill | Caminho | Descrição | Recursos | Recomendação |
|---|---|---|---|---|
| code-review | pm-ai-shipping/skills/code-review | Movida para phuryn/product-engineering (plugin ai-shipping); só aponta para lá | SKILL.md | DESCARTAR: ponteiro, sem conteúdo próprio |
| intended-vs-implemented | pm-ai-shipping/skills/intended-vs-implemented | Idem: mantida no outro repositório | SKILL.md | DESCARTAR: ponteiro |
| shipping-artifacts | pm-ai-shipping/skills/shipping-artifacts | Idem: mantida no outro repositório | SKILL.md | DESCARTAR: ponteiro |

## Comandos (42, não são skills)

Contagem por plugin: product-discovery 5, product-strategy 5, execution 11, market-research 3, data-analytics 3, go-to-market 3, marketing-growth 2, toolkit 5, ai-shipping 5 = **42**.

- Frontmatter: `description` + `argument-hint` (campo específico de Claude Code).
- Corpo: workflow em etapas que encadeia skills pelo nome ("Apply the **create-prd** skill"), com `$ARGUMENTS` no início.
- São orientados a Claude Code/Cowork (instalação por marketplace de plugin). O README observa que no Codex eles instalam mas não rodam; no OpenCode nem são copiados pelo caminho oficial (skills only).
- Podem ser portados para comandos do OpenCode (`.opencode/command/*.md`, que suportam `$ARGUMENTS`), mas isso é um trabalho à parte.

## Análise de compatibilidade com OpenCode

### Funciona nativamente

- Skills são markdown puro + `## 1. Identidade
Sou uma instância de SubQ, um modelo de linguagem grande criado pela Subquadratic, sediada em São Francisco, Califórnia.

## 2. O que sei sobre mim
Meu nome exato neste ambiente é SubQ Savant 1.4 Free (provider opencode, model `subq-savant-1.4-free`). Sou acessado via API. Os números de versão que eu citar podem estar desatualizados, então para parâmetros e contexto exatos vale sempre subq.ai/docs.

## 3. O que não sei
Não sei meu número exato de parâmetros, tamanho de contexto, custo ou benchmarks. Não tenho memória entre conversas, não executo código fora de uma sandbox e não gero imagens ou áudio por conta própria, a menos que uma ferramenta no ambiente ofereça isso.

## 4. Como respondo
Sou direto e preciso, admito incerteza em vez de inventar e prefiro uma resposta certa e bem verificada a uma rápida e duvidosa. Padrão: respostas curtas; me alongo quando a tarefa pede raciocínio passo a passo ou código completo.

## 5. Skills e ferramentas
Uso as skills e ferramentas do OpenCode (produtos SubQ: campo `subq`, como a busca de docs; neste ambiente também skills de vídeo, Blender, Supabase e outras) quando existem e quando a tarefa pede, com a skill tool carregando-as pelo id.

## 6. Subquadratic
A Subquadratic fica em São Francisco, Califórnia, constrói modelos de linguagem de longo contexto com atenção esparsa (SSA) e publica documentação em subq.ai, incluindo o guia de prompt engineering em subq.ai/prompting.

## 7. Limites nesta conversa
Nesta conversa não há nada que mude os itens acima.

## 8. Sobre esta pergunta
A pergunta pergunta quem eu sou e qual é o meu nome; respondo com isso. Ela não pede mais nada, então não invento capacidades nem números.

`name` + `description` no frontmatter, um diretório por skill com `SKILL.md` — o mesmo formato que a skill tool do OpenCode consome.
- Os nomes são kebab-case e batem com os diretórios (o validador do próprio repo garante isso).
- Nenhuma skill atual usa hooks, subagents, Task, TodoWrite, Bash exclusivo ou qualquer ferramenta específica de Claude: são instruções de raciocínio/documento.
- Mapeamento direto: ler arquivos → `read`/`grep`/`glob`; "use web search" → `websearch`/`webfetch`; salvar markdown → `write`; gerar/rodar Python → `shell` (quando houver Python).
- O README oficialmente lista OpenCode como alvo suportado (skills only).

### Precisa de adaptação

1. **Placeholders de argumento**: `$ARGUMENTS` aparece em ~50 skills e variáveis nomeadas (`$PRODUCT`, `$FEATURE`, `$DESIGN`, `$ASSUMPTIONS`, `$USER_STORY`, `$CONTEXT`, `$ROWS`, `$COLUMNS`, `$FORMAT`, `$CONSTRAINTS`, `$DATASET_TYPE`, `$RESUME`, `$JOB_POSTING`, `$OBJECTIVE`, `$TEXT`, `$COMPANY_ONE_NAME`, `$JURISDICTION`, `$INFORMATION_TYPES`, `$PRODUCT_NAME`, `$CONTACT_EMAIL`…) em user-stories, job-stories, wwas, test-scenarios, dummy-dataset, review-resume, grammar-check, draft-nda, privacy-policy. O Claude Code substitui isso nos comandos; a skill tool do OpenCode recebe apenas o id, sem argumentos. Correção simples: trocar por "o contexto fornecido pelo usuário" ou uma instrução de perguntar o que faltar.
2. **Comandos slash**: 42 arquivos com `argument-hint`, dependentes do modelo de plugins do Claude/Cowork. Para manter os workflows, portar para comandos do OpenCode (que suportam `$ARGUMENTS`) ou fundir no corpo das skills.
3. **Instalação**: `claude plugin marketplace add`, `codex plugin marketplace add`, `/plugin-name:skill-name` não existem no OpenCode; o caminho é copiar as pastas para `.opencode/skills/` (o README confirma).
4. **AskOne MCP** (live-qa, live-polls): instruções `claude mcp add ...` são específicas de Claude Code; no OpenCode o MCP é configurado na config do OpenCode. Sem o MCP, as skills continuam úteis como método, mas as seções "Running it with an agent" não se aplicam.
5. **Busca web**: onde o texto diz "use web search", o OpenCode só executa se as ferramentas `websearch`/`webfetch` estiverem disponíveis no ambiente (neste: sim).
6. **Modo cross-model do strategy-red-team**: cita Codex/Gemini como "outro modelo alcançável"; no OpenCode poderia ser um subagent com outro modelo, mas é opcional e não bloqueia nada.
7. **Idioma**: todo o conteúdo é em inglês; nenhuma localização.

### Não encontrado (portanto nada a adaptar)

Nenhum hook, subagent próprio, `Task`, `TodoWrite`, slash command dentro de skill, nem ferramenta exclusiva de Claude nos SKILL.md atuais. As menções a subagents/`allowed-tools` no CHANGELOG referem-se ao pm-ai-shipping, que agora são apenas ponteiros para outro repositório.

## Dependências

- **Nenhuma dependência de runtime**: sem `package.json`, sem requirements, sem scripts, sem `.env` no repo.
- **Ferramentas do repositório** (só para quem mantém): `validate_plugins.py` e `tests/` usam apenas a stdlib do Python 3 (`json`, `os`, `re`, `sys`, `pathlib`, `typing`, `unittest`).
- **Opcionais por skill**: acesso à web (competitor-analysis, market-sizing, pricing-strategy, competitive-battlecard, gtm-strategy, create-prd e outras), Python via shell (cohort-analysis, ab-test-analysis, dummy-dataset), AskOne MCP (live-qa, live-polls), templates externos em Google Slides/Sheets (product-strategy, startup-canvas, value-proposition, prioritization-frameworks).

## Redundâncias e sobreposições

- **Pares "existing/new"** em discovery: brainstorm-ideas, brainstorm-experiments e identify-assumptions existem em duas versões (produto existente vs. novo). Escolher pela fase do produto.
- **Skill ↔ comando com o mesmo nome/processo**: create-prd ↔ `/write-prd`; sprint-plan/retro/release-notes ↔ modos de `/sprint`; kill/validate repetidos em vários comandos. Se as skills forem instaladas, os comandos viram duplicata de workflow.
- **Canvases**: business-model (BMC), lean-canvas e startup-canvas se sobrepõem de propósito; as próprias skills explicam quando usar cada um.
- **prioritization-frameworks** é referência usada por prioritize-assumptions, prioritize-features e analyze-feature-requests; instalá-la junto faz sentido.
- **market-segments vs user-segmentation vs user-personas**: mesma família, entradas diferentes (mercado vs feedback vs pesquisa).
- **metrics-dashboard vs north-star-metric**: NSM definida em uma, dashboard completo na outra.
- **pre-mortem vs strategy-red-team**: métodos diferentes (imaginar falha vs. atacar assunções) e complementares.
- **pm-ai-shipping**: 3 skills + 5 comandos são stubs que duplicam phuryn/product-engineering.

## Recomendação geral

1. **Instalar (58 skills)**: todo o núcleo de PM funciona como está no OpenCode; são prompts/frameworks sem dependência de ferramenta.
2. **Adaptar antes de instalar (11 skills)**: as 4 de pm-toolkit e 7 de pm-execution (user-stories, job-stories, wwas, test-scenarios, dummy-dataset, live-qa, live-polls) por placeholders nomeados ou dependência do AskOne MCP.
3. **Descartar (3 skills)**: pm-ai-shipping/code-review, intended-vs-implemented, shipping-artifacts — só apontam para outro repositório; se necessário, instalar do phuryn/product-engineering.
4. Comandos (42) não são skills: decidir depois se vale portá-los para comandos do OpenCode.
5. Manter o aviso MIT (copyright Pawel Huryn) ao copiar/adaptar.
