# SKILLS-INDEX - Biblioteca de Skills RatioEcossystem

Indice de todas as skills instaladas em `.agents/skills` (gerado do disco em 2026-12-21). Categoria, origem, compatibilidade e dependencias estao no cabecalho de cada secao; a matriz detalhada fica em `COMPATIBILITY-MATRIX.md` e as fontes em `SOURCE-REGISTRY.md`.

Layout em disco (2026-12-22): `.agents/skills/<grupo>/<skill>/SKILL.md`, com grupos `rust`, `product`, `engineering`, `design`, `security`, `docs`, `meta`, `mobile`, `sentry`, `supabase`, `vercel`, `ratio`. O ID da skill continua sendo o nome da pasta que contem o `SKILL.md` (o agrupamento nao muda IDs).

Total: 239 skills em disco, organizadas em 12 grupos (ver nota de layout abaixo).

## Supabase - 2 skills

**Categoria:** Banco de dados / Postgres | **Origem:** github.com/supabase/agent-skills | **Licenca:** MIT | **Compatibilidade:** adaptada (1 de 2) / nativa | **Dependencias:** Supabase MCP ou CLI (opcional)

| Skill | Descricao | Situacao |
|---|---|---|
| `supabase` | Use when doing ANY task involving Supabase. Triggers: Supabase products (Database, Auth, Edge Functions, Realtime, Storage, Vectors, Cron, Queues); client libraries an... | instalada (adaptada) |
| `supabase-postgres-best-practices` | Postgres best practices maintained by Supabase, for Postgres running anywhere. Load this skill BEFORE writing or changing anything that lives in a Postgres database: c... | instalada |

## Vercel - 7 skills

**Categoria:** Frontend React / Next.js / Web | **Origem:** github.com/vercel-labs/agent-skills | **Licenca:** MIT | **Compatibilidade:** nativa (3) / adaptada (4) | **Dependencias:** Node/npm; Vercel CLI + login para deploy; Playwright p/ testes de UI

| Skill | Descricao | Situacao |
|---|---|---|
| `deploy-to-vercel` | Deploy applications and websites to Vercel. Use when the user requests deployment actions like "deploy my app", "deploy and give me the link", "push this live", or "cr... | instalada (adaptada) |
| `vercel-composition-patterns` | React composition patterns that scale. Use when refactoring components with boolean prop proliferation, building flexible component libraries, or designing reusable AP... | instalada |
| `vercel-optimize` | Use for Vercel cost and performance optimization on deployed projects, especially Next.js, SvelteKit, Nuxt, and limited Astro apps. Collect Vercel metrics, usage, proj... | instalada (adaptada) |
| `vercel-react-best-practices` | React and Next.js performance optimization guidelines from Vercel Engineering. This skill should be used when writing, reviewing, or refactoring React/Next.js code to ... | instalada |
| `vercel-react-view-transitions` | Guide for implementing smooth, native-feeling animations using React's View Transition API (`<ViewTransition>` component, `addTransitionType`, and CSS view transition ... | instalada |
| `web-design-guidelines` | Review UI code for Web Interface Guidelines compliance. Use when asked to "review my UI", "check accessibility", "audit design", "review UX", or "check my site against... | instalada (adaptada) |
| `writing-guidelines` | Review docs/prose for Writing Guidelines compliance. Use when asked to "review my docs", "check writing style", "audit prose", "review docs voice and tone", or "check ... | instalada (adaptada) |

## Anthropic - 10 skills

**Categoria:** Documentos, design e criacao de skills | **Origem:** github.com/anthropics/skills | **Licenca:** Apache-2.0 (por skill) | **Compatibilidade:** nativa (7) / adaptada (3) | **Dependencias:** Python/pip (pdf, skill-creator); Playwright (webapp-testing)

| Skill | Descricao | Situacao |
|---|---|---|
| `canvas-design` | Create beautiful visual art in .png and .pdf documents using design philosophy. You should use this skill when the user asks to create a poster, piece of art, design, ... | instalada |
| `discernment-nudge` | After you give a substantive answer or draft that the user may act on — advice or recommendations, drafted artifacts such as goals, plans, pitches, proposals, or email... | instalada |
| `frontend-design` | Guidance for distinctive, intentional visual design when building new UI or reshaping an existing one. Helps with aesthetic direction, typography, and making choices t... | instalada |
| `internal-comms` | A set of resources to help me write all kinds of internal communications, using the formats that my company likes to use. Claude should use this skill whenever asked t... | instalada |
| `mcp-builder` | Guide for creating high-quality MCP (Model Context Protocol) servers that enable LLMs to interact with external services through well-designed tools. Use when building... | instalada (adaptada) |
| `pdf` | Use this skill whenever the user wants to do anything with PDF files. This includes reading or extracting text/tables from PDFs, combining or merging multiple PDFs int... | instalada |
| `skill-creator` | Create new skills, modify and improve existing skills, and measure skill performance. Use when users want to create a skill from scratch, edit, or optimize an existing... | instalada (adaptada) |
| `slack-gif-creator` | Knowledge and utilities for creating animated GIFs optimized for Slack. Provides constraints, validation tools, and animation concepts. Use when users request animated... | instalada |
| `theme-factory` | Toolkit for styling artifacts with a theme. These artifacts can be slides, docs, reportings, HTML landing pages, etc. There are 10 pre-set themes with colors/fonts tha... | instalada |
| `webapp-testing` | Toolkit for interacting with and testing local web applications using Playwright. Supports verifying frontend functionality, debugging UI behavior, capturing browser s... | instalada (adaptada) |

## UI-UX Pro Max - 7 skills

**Categoria:** UI/UX e design system | **Origem:** github.com/nextlevelbuilder/ui-ux-pro-max-skill | **Licenca:** MIT | **Compatibilidade:** adaptada (7) | **Dependencias:** Python stdlib, Node 18+, npx shadcn; scripts de imagem leem .env de ~/.claude (NAO executar)

| Skill | Descricao | Situacao |
|---|---|---|
| `banner-design` | Design banners for social media, ads, website heroes, creative assets, and print. Multiple art direction options with optional generated or supplied visuals. Actions: ... | instalada (adaptada) |
| `brand` | Brand voice, visual identity, messaging frameworks, asset management, brand consistency. Activate for branded content, tone of voice, marketing assets, brand complianc... | instalada (adaptada) |
| `design` | Comprehensive design skill: brand identity, design tokens, UI styling, logo generation (55 styles, Gemini, Atlas Cloud, MuAPI, or MartLLM AI), corporate identity progr... | instalada (adaptada) |
| `design-system` | Token architecture, component specifications, and slide generation. Three-layer tokens (primitive→semantic→component), CSS variables, spacing/typography scales, compon... | instalada (adaptada) |
| `slides` | Create strategic HTML presentations with Chart.js, design tokens, responsive layouts, copywriting formulas, and contextual slide strategies. | instalada (adaptada) |
| `ui-styling` | Create beautiful, accessible user interfaces with shadcn/ui components (built on Radix UI + Tailwind), Tailwind CSS utility-first styling, and canvas-based visual desi... | instalada (adaptada) |
| `ui-ux-pro-max` | UI/UX design intelligence for web, mobile, and desktop. This skill should be used when designing, building, reviewing, or fixing interfaces, including pages, component... | instalada (adaptada) |

## PM (Phuryn) - 69 skills

**Categoria:** Produto / gestao / estrategia | **Origem:** github.com/phuryn/pm-skills | **Licenca:** MIT | **Compatibilidade:** nativa/adaptada (11 adaptadas); 42 comandos slash nao portados | **Dependencias:** Nenhuma (SKILL.md unico); AskOne opcional em live-polls/live-qa

| Skill | Descricao | Situacao |
|---|---|---|
| `ab-test-analysis` | Analyze A/B test results with statistical significance, sample size validation, confidence intervals, and ship/extend/stop recommendations. Use when evaluating experim... | instalada |
| `analyze-feature-requests` | Analyze and prioritize a list of feature requests by theme, strategic alignment, impact, effort, and risk. Use when reviewing customer feature requests, triaging a bac... | instalada |
| `ansoff-matrix` | Generate an Ansoff Matrix analysis mapping growth strategies across market penetration, market development, product development, and diversification. Use when consider... | instalada |
| `beachhead-segment` | Identify the first beachhead market segment for a product launch. Evaluates segments against burning pain, willingness to pay, winnable market share, and referral pote... | instalada |
| `brainstorm-experiments-existing` | Design experiments to test assumptions for an existing product — prototypes, A/B tests, spikes, and other low-effort validation methods. Use when validating assumption... | instalada |
| `brainstorm-experiments-new` | Design lean startup experiments (pretotypes) for a new product. Creates XYZ hypotheses and suggests low-effort validation methods like landing pages, explainer videos,... | instalada |
| `brainstorm-ideas-existing` | Brainstorm product ideas for an existing product using multi-perspective ideation from PM, Designer, and Engineer viewpoints. Use when generating new feature ideas, br... | instalada |
| `brainstorm-ideas-new` | Brainstorm feature ideas for a new product in initial discovery from PM, Designer, and Engineer perspectives. Use when starting product discovery for a new product, ex... | instalada |
| `brainstorm-okrs` | Brainstorm team-level OKRs aligned with company objectives — qualitative objectives with measurable key results. Use when setting quarterly OKRs, aligning team goals w... | instalada |
| `business-model` | Generate a Business Model Canvas with all 9 building blocks. Use when creating a business model, documenting how a business creates value, or analyzing an existing bus... | instalada |
| `cohort-analysis` | Perform cohort analysis on user engagement data — retention curves, feature adoption trends, and segment-level insights. Use when analyzing user retention by cohort, s... | instalada |
| `competitive-battlecard` | Create sales-ready competitive battlecards comparing your product against a specific competitor — positioning, feature comparison, objection handling, and win/loss pat... | instalada |
| `competitor-analysis` | Analyze competitors with strengths, weaknesses, and differentiation opportunities. Identifies direct competitors and maps the competitive landscape. Use when doing com... | instalada |
| `create-prd` | Create a lean, decision-ready Product Requirements Document with an 8-section template: summary, contacts, background, objective, market segments, value propositions (... | instalada |
| `customer-journey-map` | Create an end-to-end customer journey map with stages, touchpoints, emotions, pain points, and opportunities. Use when mapping the customer experience, identifying fri... | instalada |
| `draft-nda` | Draft a detailed Non-Disclosure Agreement between two parties covering information types, jurisdiction, and clauses needing legal review. Use when creating confidentia... | instalada (adaptada) |
| `dummy-dataset` | Generate realistic dummy datasets for testing with customizable columns, constraints, and output formats (CSV, JSON, SQL, Python script). Use when creating test data, ... | instalada (adaptada) |
| `grammar-check` | Identify grammar, logical, and flow errors in text and suggest targeted fixes without rewriting the entire text. Use when proofreading content, checking writing qualit... | instalada (adaptada) |
| `growth-loops` | Identify growth loops (flywheels) for sustainable traction. Evaluates 5 loop types: Viral, Usage, Collaboration, User-Generated, and Referral. Use when designing growt... | instalada |
| `gtm-motions` | Identify the best GTM motions and tools across 7 motion types: Inbound, Outbound, Paid Digital, Community, Partners, ABM, and PLG. Use when selecting marketing channel... | instalada |
| `gtm-strategy` | Create a go-to-market strategy covering marketing channels, messaging, success metrics, and launch timeline. Use when planning a product launch, creating a GTM plan fr... | instalada |
| `ideal-customer-profile` | Identify the Ideal Customer Profile (ICP) from research data with demographics, behaviors, JTBD, and needs. Use when defining your ICP, analyzing PMF survey data, or u... | instalada |
| `identify-assumptions-existing` | Identify risky assumptions for a feature idea in an existing product across Value, Usability, Viability, and Feasibility. Uses multi-perspective devil's advocate think... | instalada |
| `identify-assumptions-new` | Identify risky assumptions for a new product idea across 8 risk categories including Go-to-Market, Strategy, and Team. Use when evaluating startup risks, assessing a n... | instalada |
| `interview-script` | Create a structured customer interview script with JTBD probing questions, warm-up, core exploration, and wrap-up sections. Follows The Mom Test principles — no leadin... | instalada |
| `job-stories` | Create job stories using the 'When [situation], I want to [motivation], so I can [outcome]' format with detailed acceptance criteria. Use when writing job stories, cre... | instalada (adaptada) |
| `lean-canvas` | Generate a Lean Canvas with problem, solution, metrics, cost structure, UVP, unfair advantage, channels, segments, and revenue. Use when exploring a lean startup canva... | instalada |
| `live-polls` | A poll or vote in a meeting, workshop or training: 'run a quick poll', dot-voting, a confidence vote, a word cloud, a quiz. Ask the room before the discussion and deci... | instalada |
| `live-qa` | Running audience Q&A at an all-hands, AMA, webinar, launch, sprint review or talk, or turning a session's questions into a FAQ: collect, moderate, answer and follow up... | instalada (adaptada) |
| `marketing-ideas` | Generate 5 creative, cost-effective marketing ideas with channels, messaging, and engagement rationale. Use when brainstorming marketing campaigns, planning product pr... | instalada |
| `market-segments` | Identify 3-5 potential customer segments with demographics, JTBD, and product fit analysis. Use when exploring market segments, identifying target audiences, evaluatin... | instalada |
| `market-sizing` | Estimate market size using TAM, SAM, and SOM with top-down and bottom-up approaches. Use when sizing a market opportunity, estimating addressable market, preparing for... | instalada |
| `metrics-dashboard` | Define and design a product metrics dashboard with key metrics, data sources, visualization types, and alert thresholds. Use when creating a metrics dashboard, definin... | instalada |
| `monetization-strategy` | Brainstorm 3-5 monetization strategies with audience fit, risks, and validation experiments. Use when exploring revenue models, evaluating pricing strategies, or decid... | instalada |
| `north-star-metric` | Define a North Star Metric and 3-5 supporting input metrics that form a metrics constellation. Classify the business game (Attention, Transaction, Productivity) and va... | instalada |
| `opportunity-solution-tree` | Build an Opportunity Solution Tree (OST) to structure product discovery — map a desired outcome to opportunities, solutions, and experiments. Based on Teresa Torres' C... | instalada |
| `outcome-roadmap` | Transform an output-focused roadmap into an outcome-focused one that communicates strategic intent. Rewrites initiatives as outcome statements reflecting user and busi... | instalada |
| `pestle-analysis` | Perform a PESTLE analysis covering Political, Economic, Social, Technological, Legal, and Environmental factors. Use when assessing the macro environment, doing strate... | instalada |
| `porters-five-forces` | Perform Porter's Five Forces analysis — competitive rivalry, supplier power, buyer power, threat of substitutes, and threat of new entrants. Use when analyzing industr... | instalada |
| `positioning-ideas` | Brainstorm product positioning ideas differentiated from competitors. Identifies top competitors and generates positioning statements with rationale. Use when developi... | instalada |
| `pre-mortem` | Run a pre-mortem risk analysis on a PRD or launch plan. Categorizes risks as Tigers (real problems), Paper Tigers (overblown concerns), and Elephants (unspoken worries... | instalada |
| `pricing-strategy` | Analyze and design pricing strategies including pricing models, competitive pricing analysis, willingness-to-pay estimation, and price elasticity. Use when setting pri... | instalada |
| `prioritization-frameworks` | Reference guide to 9 prioritization frameworks with formulas, when-to-use guidance, and templates — RICE, ICE, Kano, MoSCoW, Opportunity Score, and more. Use when sele... | instalada |
| `prioritize-assumptions` | Prioritize assumptions using an Impact × Risk matrix and suggest experiments for each. Use when triaging a list of assumptions, deciding what to test first, or applyin... | instalada |
| `prioritize-features` | Prioritize a backlog of feature ideas based on impact, effort, risk, and strategic alignment with top 5 recommendations. Use when prioritizing a feature backlog, makin... | instalada |
| `privacy-policy` | Draft a detailed privacy policy covering data types, jurisdiction, GDPR and compliance considerations, and clauses needing legal review. Use when creating a privacy po... | instalada (adaptada) |
| `product-name` | Brainstorm 5 unique, memorable product names with rationale aligned to brand values and target audience. Use when naming a new product, rebranding, or exploring produc... | instalada |
| `product-strategy` | Create a comprehensive product strategy using the 9-section Product Strategy Canvas — vision, segments, costs, value propositions, trade-offs, metrics, growth, capabil... | instalada |
| `product-vision` | Brainstorm an inspiring, achievable, and emotional product vision that motivates teams and aligns stakeholders. Use when defining or refining a product vision, creatin... | instalada |
| `release-notes` | Generate user-facing release notes from tickets, PRDs, or changelogs. Creates clear, engaging summaries organized by category (new features, improvements, fixes). Use ... | instalada |
| `retro` | Facilitate a structured sprint retrospective — what went well, what didn't, and prioritized action items with owners and deadlines. Use when running a retrospective, r... | instalada |
| `review-resume` | Comprehensive PM resume review and tailoring against 10 best practices including XYZ+S formula, keyword optimization, job-specific tailoring, and structure. Use when r... | instalada (adaptada) |
| `sentiment-analysis` | Analyze user feedback data to identify segments with sentiment scores, JTBD, and product satisfaction insights. Use when analyzing user feedback at scale, running sent... | instalada |
| `sprint-plan` | Plan a sprint with capacity estimation, story selection, dependency mapping, and risk identification. Use when preparing for sprint planning, estimating team capacity,... | instalada |
| `sql-queries` | Generate SQL queries from natural language descriptions. Supports BigQuery, PostgreSQL, MySQL, and other dialects. Reads database schemas from uploaded diagrams or doc... | instalada |
| `stakeholder-map` | Build a stakeholder map using a power/interest grid, identify communication strategies per quadrant, and generate a communication plan. Use when managing stakeholders,... | instalada |
| `startup-canvas` | Generate a Startup Canvas combining Product Strategy (9 sections) and Business Model (costs + revenue) for a new product. An alternative to BMC and Lean Canvas that se... | instalada |
| `strategy-red-team` | Red-team a PRD, roadmap, or strategy by attacking its load-bearing assumptions before reality does. Steelmans then attacks each claim, ranks failure modes by impact × ... | instalada |
| `summarize-interview` | Summarize a customer interview transcript into a structured template with JTBD, satisfaction signals, and action items. Use when processing interview recordings or tra... | instalada |
| `summarize-meeting` | Summarize a meeting transcript into structured notes with date, participants, topic, key decisions, summary points, and action items. Use when processing meeting recor... | instalada |
| `survey-design` | Writing or reviewing a survey or questionnaire: customer feedback, NPS, CSAT, CES, pricing, market research, an in-app survey. Starts from the decision, asks about fac... | instalada |
| `swot-analysis` | Perform a detailed SWOT analysis — strengths, weaknesses, opportunities, and threats with actionable recommendations. Use when doing strategic assessment, competitive ... | instalada |
| `test-scenarios` | Create comprehensive test scenarios from user stories with test objectives, starting conditions, user roles, step-by-step actions, and expected outcomes. Use when writ... | instalada (adaptada) |
| `user-personas` | Create refined user personas from research data — 3 personas with JTBD, pains, gains, and unexpected insights. Use when building personas from survey data, creating us... | instalada |
| `user-segmentation` | Segment users from feedback data based on behavior, JTBD, and needs. Identifies at least 3 distinct user segments. Use when segmenting a user base, analyzing diverse u... | instalada |
| `user-stories` | Create user stories following the 3 C's (Card, Conversation, Confirmation) and INVEST criteria with descriptions, design links, and acceptance criteria. Use when writi... | instalada (adaptada) |
| `value-proposition` | Design a detailed value proposition using a 6-part JTBD template — Who, Why, What before, How, What after, Alternatives. Use when creating a value proposition, analyzi... | instalada |
| `value-prop-statements` | Generate value proposition statements for marketing, sales, and onboarding from existing value propositions. Use when writing marketing copy, creating sales messaging,... | instalada |
| `wwas` | Create product backlog items in Why-What-Acceptance format — independent, valuable, testable items with strategic context. Use when writing structured backlog items, b... | instalada (adaptada) |

## Matt Pocock - 35 skills

**Categoria:** Engenharia / escrita / produtividade | **Origem:** github.com/mattpocock/skills | **Licenca:** MIT | **Compatibilidade:** revisada (frontmatter limpo; 35 instaladas) | **Dependencias:** Git/worktrees; issue tracker p/ algumas

| Skill | Descricao | Situacao |
|---|---|---|
| `ask-matt` | Ask which skill or flow fits your situation. A router over the skills in this repo. | instalada |
| `codebase-design` | Shared vocabulary for designing deep modules. Use when the user wants to design or improve a module's interface, find deepening opportunities, decide where a seam goes... | instalada |
| `code-review` | Review the changes since a fixed point (commit, branch, tag, or merge-base) along two axes: Standards (does the code follow this repo's documented coding standards?) a... | instalada |
| `diagnosing-bugs` | Diagnosis loop for hard bugs and performance regressions. Use when the user says "diagnose"/"debug this", or reports something broken/throwing/failing/slow. | instalada |
| `domain-modeling` | Build and sharpen a project's domain model. Use when discussing codebase terminology, writing or editing a GLOSSARY.md, or recording or editing an ADR. | instalada |
| `ea` | Your executive assistant: hand it anything, it remembers what it learns, and you never manage its context. | instalada |
| `grilling` | Grill the user relentlessly about a plan, decision, or idea. Use when the user wants to stress-test their thinking, or uses any 'grill' trigger phrases. | instalada |
| `grill-me` | A relentless interview to sharpen a plan or design. | instalada |
| `grill-with-docs` | A relentless interview to sharpen a plan or design, which also creates docs (ADR's and glossary) as we go. | instalada |
| `handoff` | Compact the current conversation into a handoff document for another agent to pick up. | instalada |
| `implement` | Implement a piece of work based on a spec or set of tickets. | instalada |
| `implement-spec` | Implement the result of /to-spec and /to-tickets in code. | instalada |
| `improve-codebase-architecture` | Scan a codebase for deepening opportunities, present them as a visual HTML report, then grill through whichever one you pick. | instalada |
| `loop-me` | Grill me about specs for the workflows I want to build, within this workspace. | instalada |
| `migrate-to-shoehorn` | Migrate test files from `as` type assertions to @total-typescript/shoehorn. Use when user mentions shoehorn, wants to replace `as` in tests, or needs partial test data. | instalada |
| `perfect-docs` | The target state for a library's documentation site: quick starts, Learn, Guides and Reference, one home per fact, concepts taught in learning-graph order, every code ... | instalada |
| `pr` | Use when writing a PR body. | instalada |
| `prototype` | Build a throwaway prototype to answer a design question. Use when the user wants to sanity-check whether a state model or logic feels right, or explore what a UI shoul... | instalada |
| `research` | Investigate a question against high-trust primary sources and capture the findings as a Markdown file in the repo. Use when the user wants a topic researched, docs or ... | instalada |
| `setup-matt-pocock-skills` | Configure this repo for the engineering skills: set up its issue tracker, triage label vocabulary, and domain doc layout. Run once before first use of the other engine... | instalada |
| `setup-ts-deep-modules` | Wire dependency-cruiser into a TypeScript repo so each package is a deep module, with implementation hidden in subfolders and reachable only through its entry-point fi... | instalada |
| `software-factory` | Shared language for designing a software factory: the tasks it runs and the services it plugs into. | instalada |
| `tdd` | Test-driven development. Use when the user wants to build features or fix bugs test-first, mentions "red-green-refactor", or wants integration tests. | instalada |
| `teach` | Teach the user a new skill or concept, within this workspace. | instalada |
| `to-questionnaire` | Turn a decision you can't fully answer into a questionnaire for someone else to fill in. | instalada |
| `to-spec` | Turn the current conversation into a spec and publish it to the project issue tracker: no interview, just synthesis of what you've already discussed. | instalada |
| `to-tickets` | Break a plan, spec, or the current conversation into a set of tracer-bullet tickets, each declaring its blocking edges, published to the configured tracker (edges as t... | instalada |
| `triage` | Move issues and external PRs through a state machine of triage roles, categorise, verify, grill if needed, and write agent-ready briefs. | instalada |
| `wait-what` | Stop. That last message did not land: re-pitch it. | instalada |
| `wayfinder` | Plan a huge chunk of work (more than one agent session can hold) as a shared map of decision tickets on your issue tracker, and resolve them one at a time until the wa... | instalada |
| `wizard` | Generate an interactive bash wizard that walks a human through steps only they can perform. Use when provisioning infrastructure, setting up credentials or CI secrets,... | instalada |
| `writing-beats` | Writing, exploit; assemble raw material into a journey of beats, grounding each term before a beat leans on it. | instalada |
| `writing-for-agents` | Writing documents for agents. Use when creating or editing skills, or modifying AGENTS.md. | instalada |
| `writing-fragments` | Writing, explore: mine raw fragments, no structure yet. | instalada |
| `writing-shape` | Writing, exploit: shape raw material into an article, paragraph by paragraph. | instalada |

## Trail of Bits - 18 skills

**Categoria:** Seguranca / auditoria | **Origem:** github.com/trailofbits/skills | **Licenca:** CC BY-SA 4.0 | **Compatibilidade:** adaptada (18; hooks/LSP substituidos por notas advisory) | **Dependencias:** Semgrep/CodeQL/SARIF CLI p/ scans reais

| Skill | Descricao | Situacao |
|---|---|---|
| `agentic-actions-auditor` | Audits GitHub Actions workflows for security vulnerabilities in AI agent integrations including Claude Code Action, Gemini CLI, OpenAI Codex, and GitHub AI Inference. ... | instalada (adaptada) |
| `audit-context-building` | Understand a codebase before looking for bugs in it - what each function assumes, what it guarantees, and what it depends on elsewhere. Use when starting an audit, thr... | instalada (adaptada) |
| `burpsuite-project-parser` | Searches and explores Burp Suite project files (.burp) from the command line. Use when searching response headers or bodies with regex patterns, extracting security au... | instalada (adaptada) |
| `codeql` | Scans a codebase for security vulnerabilities using CodeQL's interprocedural data flow and taint tracking analysis. Triggers on "run codeql", "codeql scan", "build cod... | instalada (adaptada) |
| `constant-time-analysis` | Detects timing side-channel vulnerabilities in cryptographic code. Use when implementing or reviewing crypto code, encountering division on secrets, secret-dependent b... | instalada (adaptada) |
| `crypto-protocol-diagram` | Extracts protocol message flow from source code, RFCs, academic papers, pseudocode, informal prose, ProVerif (.pv), or Tamarin (.spthy) models and generates Mermaid se... | instalada (adaptada) |
| `cvss-scoring` | Produces CVSS v4.0 vector strings from plain-text vulnerability descriptions by systematically evaluating base metrics. Use when scoring a vulnerability, generating a ... | instalada (adaptada) |
| `differential-review` | Performs security-focused differential review of code changes. Adapts analysis depth to codebase size, uses git blame for context, calculates blast radius by counting ... | instalada (adaptada) |
| `fp-check` | Systematically verifies suspected security bugs to eliminate false positives, producing a TRUE POSITIVE or FALSE POSITIVE verdict with documented evidence for each. Us... | instalada (adaptada) |
| `open-sourcing` | This skill should be used when the user asks to "open source this project", "prepare this repository for public release", "make this repo public", "check open-source r... | instalada (adaptada) |
| `property-based-testing` | Writes, reviews, and debugs property-based tests — Hypothesis, fast-check, proptest, jqwik, rapid, and Echidna or Medusa for Solidity invariants. Use whenever tests sh... | instalada (adaptada) |
| `sarif-parsing` | Parses and processes SARIF files from static analysis tools like CodeQL, Semgrep, or other scanners. Triggers on "parse sarif", "read scan results", "aggregate finding... | instalada (adaptada) |
| `semgrep` | Runs a Semgrep security scan over a codebase: detects languages, selects rulesets, presents the plan for explicit approval, then runs every approved ruleset through sc... | instalada (adaptada) |
| `semgrep-rule-creator` | Creates custom Semgrep rules for detecting security vulnerabilities, bug patterns, and code patterns. Use when writing Semgrep rules or building custom static analysis... | instalada (adaptada) |
| `sharp-edges` | Identifies error-prone APIs, dangerous configurations, and footgun designs that enable security mistakes. Use when reviewing API designs, configuration schemas, crypto... | instalada (adaptada) |
| `supply-chain-risk-auditor` | Audits a project's dependencies for supply-chain risk: version-matched advisories for direct dependencies and the full lockfile tree, abandoned or archived upstreams, ... | instalada (adaptada) |
| `variant-analysis` | Hunts for the other instances of a bug already found — the variants of one root cause across a codebase. Use immediately after a vulnerability, logic bug, or bad patte... | instalada (adaptada) |
| `vulnerability-triage-brocards` | This skill should be used when the user asks to "triage a vulnerability report", "assess a CVE", "evaluate a bug bounty submission", "decide if a finding is valid", "r... | instalada (adaptada) |

## gstack - 12 skills

**Categoria:** Engenharia, review, DX e docs | **Origem:** github.com/garrytan/gstack | **Licenca:** MIT (ver GSTACK-NOTICE.md) | **Compatibilidade:** parcial (12; sem hooks no OpenCode, gates consultivos) | **Dependencias:** Hooks gstack-* e /gstack-ship ausentes; Aside, Codex CLI e gbrain opcionais

| Skill | Descricao | Situacao |
|---|---|---|
| `deslop-shared-libs` | Find duplicated utilities and deduplicate shared code in recent work (report-only). Use for: find code worth sharing. | instalada (parcial - ver matriz) |
| `diagram` | Turn English or mermaid into a diagram: Mermaid source and an editable .excalidraw scene (SVG/PNG only when a renderer is available). Use for: make a diagram, draw a d... | instalada (parcial - ver matriz) |
| `digital-twin` | Use when testing or verifying external APIs, webhooks, OAuth, billing, email, multi-service workers without live keys or mocks. Use for: digital twin. | instalada (parcial - ver matriz) |
| `document-generate` | Generate missing documentation from scratch for a feature, module, or entire project. Use for: write docs for this, generate documentation. | instalada (parcial - ver matriz) |
| `document-release` | Release documentation audit. Use for: update docs after ship, document what changed. | instalada (parcial - ver matriz) |
| `health` | Code quality dashboard: wraps typecheck, lint, tests, and dead-code checks into a weighted 0-10 score over time. Use for: code health check. | instalada (parcial - ver matriz) |
| `plan-design-review` | Designer's eye plan review. Use for: design plan review, review ux plan. | instalada (parcial - ver matriz) |
| `plan-devex-review` | Interactive developer experience plan review. Use for: developer experience review, dx plan review. | instalada (parcial - ver matriz) |
| `plan-eng-review` | Use when planning a feature or reviewing a plan: locks in architecture, data flow, edge cases, tests. Use for: plan a feature, review architecture. | instalada (parcial - ver matriz) |
| `review` | Use when you review a diff before it lands: local changes, a branch or a PR. Use for: review my changes, look over my diff, review this pr. | instalada (parcial - ver matriz) |
| `spec` | Turn vague intent into a precise, executable spec in five phases. Use for: spec this out, file an issue, write up a ticket. | instalada (parcial - ver matriz) |
| `test-audit` | Find low-value or duplicate tests and the test-only code they keep alive. Report-only unless you approve a batch. Use for: audit the test suite. | instalada (parcial - ver matriz) |

## Sentry - 8 skills

**Categoria:** Observabilidade / monitoramento | **Origem:** github.com/getsentry/sentry-for-ai | **Licenca:** MIT (frontmatter Apache-2.0) | **Compatibilidade:** adaptada (8) | **Dependencias:** Sentry MCP (https://mcp.sentry.dev/mcp) NAO configurado - 5/8 dependem dele

| Skill | Descricao | Situacao |
|---|---|---|
| `sentry-create-alert` | Create Sentry alerts using the workflow engine API. Use when asked to create alerts, set up notifications, configure issue priority alerts, or build workflow automatio... | instalada (adaptada) |
| `sentry-debug-issue` | Debug and fix a Sentry issue — find it (by link, ID, or search), pull full context (stack trace, breadcrumbs, trace, logs), optionally run Seer root-cause / autofix, a... | instalada (adaptada) |
| `sentry-fix-stack-traces` | Make Sentry stack traces readable — upload source maps for JavaScript/TypeScript, or debug files for native and mobile (dSYM, ProGuard/R8, NDK symbols, Dart obfuscatio... | instalada (adaptada) |
| `sentry-get-started` | Guided entry point for using Sentry through your agent. Orients you to your current setup and, for a new project, sets up Sentry end to end with sane defaults — provis... | instalada (adaptada) |
| `sentry-instrument` | Instrument an application with Sentry — detect the platform, install and initialize the SDK if needed, and wire up any signal — error monitoring, tracing/performance, ... | instalada (adaptada) |
| `sentry-otel-exporter-setup` | Configure the OpenTelemetry Collector with Sentry Exporter for multi-project routing and automatic project creation. Use when setting up OTel with Sentry, configuring ... | instalada (adaptada) |
| `sentry-setup-releases` | Set up Sentry releases and deploy tracking — tag events with a version and environment, create the release in CI with its commits, and wire up suspect commits and code... | instalada (adaptada) |
| `sentry-snapshots-cocoa` | Full Sentry Snapshots setup for Apple/Cocoa projects. Use when asked to "setup SnapshotPreviews", "setup Apple snapshot testing", "upload Apple snapshots to Sentry", "... | instalada (adaptada) |

## Ratio - 11 skills

**Categoria:** Conhecimento interno Ratio | **Origem:** (propria - Ratio Ecossystem) | **Licenca:** Interna | **Compatibilidade:** nativa (propria) | **Dependencias:** Nenhuma

| Skill | Descricao | Situacao |
|---|---|---|
| `ratio-api-contracts` | Use when adding or changing server actions, route handlers, RPCs or shared APIs in Ratio products - the contract conventions that keep Norte Conta and its products int... | instalada |
| `ratio-architecture` | Use when working on any Ratio product or when someone asks how the Ratio ecosystem fits together - explains the identity-first architecture (Norte Conta as the... | instalada |
| `ratio-auth` | Use when touching authentication, sessions, SSO, cookies, JWTs or account flows in the Ratio ecosystem - Norte Conta is the identity provider for every product, and th... | instalada |
| `ratio-code-review` | Use when reviewing a diff, PR or change in the Ratio ecosystem - the review checklist specific to Ratio products (tenant isolation, auth, RLS, secrets, money, ... | instalada |
| `ratio-design-system` | Use when building or reviewing UI for Ratio products - captures the Ratio visual language (ivory paper, ink, clay accent, four themes, serif/geist type pairing... | instalada |
| `ratio-lgpd` | Use when handling personal data in Ratio products - signup consent, privacy policies, retention, deletion, export or audit logs - and you need the LGPD-minded rules th... | instalada |
| `ratio-product-integration` | Use when creating a new Ratio product or connecting an existing app to Norte Conta - the checklist for SSO client config, product catalog, env vars, tenant iso... | instalada |
| `ratio-release` | Use when preparing a release, deploy or merge in a Ratio project - the verification gates, environment variable checks and deployment discipline for the ecosys... | instalada |
| `ratio-security` | Use when reviewing or writing code that handles auth, sessions, tenants, RLS, secrets or user data in the Ratio ecosystem - the security posture and non-negotiable rul... | instalada |
| `ratio-testing` | Use when writing or running tests in a Ratio project - the testing stack and strategy across the ecosystem (vitest unit, Playwright E2E, SSO and tenant-isolati... | instalada |
| `ratio-sso-troubleshooting` | Use when a Norte Conta (Ratio SSO) login fails in a Ratio product - HTTP 500 with an empty body on /auth/norte/start or the callback, redirects to... | instalada |

## Mobile Agent Testers - 1 skill

**Categoria:** QA mobile com agentes | **Origem:** github.com/pierridotite/mobile-agent-testers | **Licenca:** MIT | **Compatibilidade:** adaptada (plugin Claude Code -> skill) | **Dependencias:** `gh` CLI, GitHub Actions, personas/emuladores no repo de testers

| Skill | Descricao | Situacao |
|---|---|---|
| `mobile-agent-testers` | Set up and run parallel AI testers for an iOS/Android app - one headless agent per Simulator/emulator, each with a persona and device, on GitHub Actions, with encrypt... | instalada (adaptada) |

## Vercel Labs (skills CLI) - 1 skill

**Categoria:** Meta / descoberta de skills | **Origem:** github.com/vercel-labs/skills | **Licenca:** MIT | **Compatibilidade:** nativa | **Dependencias:** Node >= 22.20 (`npx skills`)

| Skill | Descricao | Situacao |
|---|---|---|
| `find-skills` | Helps users discover and install agent skills when they ask questions like "how do I do X", "find a skill for X", "is there a skill that can..." | instalada |

## Flutter - 1 skill

**Categoria:** Mobile Flutter | **Origem:** github.com/flutter/agent-plugins | **Licenca:** BSD-3-Clause | **Compatibilidade:** nativa | **Dependencias:** Flutter SDK

| Skill | Descricao | Situacao |
|---|---|---|
| `flutter-build-responsive-layout` | Use `LayoutBuilder`, `MediaQuery`, or `Expanded/Flexible` to create a layout that adapts to different screen sizes (mobile, tablet, desktop) | instalada |

## actionbook/rust-skills - 38 skills

**Categoria:** Rust / engenharia | **Origem:** github.com/actionbook/rust-skills | **Licenca:** ver cabecalho de cada skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `coding-guidelines` | "Use when asking about Rust code style or best practices. Keywords: naming, formatting, comment, clippy, rustfmt, lint, code style, best practice,... | instalada |
| `core-actionbook` | "Internal support skill for actionbook MCP selectors used by Rust documentation research workflows. Use only when another rust-skills workflow expl... | instalada |
| `core-agent-browser` | "Internal support skill for agent-browser CLI workflows used by rust-learner, docs-researcher, and crate-researcher. Use only when browser automati... | instalada |
| `core-dynamic-skills` | "Internal command support for dynamic Rust crate skill management. Use only when explicitly invoked by /sync-crate-skills, /clean-crate-skills, or... | instalada |
| `core-fix-skill-docs` | "Internal maintenance support for checking and fixing generated Rust skill documentation references. Use only when explicitly invoked by /fix-skill... | instalada |
| `domain-cli` | "Use when building CLI tools. Keywords: CLI, command line, terminal, clap, structopt, argument parsing, subcommand, interactive, TUI, ratatui, cros... | instalada |
| `domain-cloud-native` | "Use when building cloud-native apps. Keywords: kubernetes, k8s, docker, container, grpc, tonic, microservice, service mesh, observability, tracing... | instalada |
| `domain-embedded` | "Use when developing embedded/no_std Rust. Keywords: embedded, no_std, microcontroller, MCU, ARM, RISC-V, bare metal, firmware, HAL, PAC, RTIC, emb... | instalada |
| `domain-fintech` | "Use when building fintech apps. Keywords: fintech, trading, decimal, currency, financial, money, transaction, ledger, payment, exchange rate, prec... | instalada |
| `domain-iot` | "Use when building IoT apps. Keywords: IoT, Internet of Things, sensor, MQTT, device, edge computing, telemetry, actuator, smart home, gateway, pro... | instalada |
| `domain-ml` | "Use when building ML/AI apps in Rust. Keywords: machine learning, ML, AI, tensor, model, inference, neural network, deep learning, training, predi... | instalada |
| `domain-web` | "Use when building web services. Keywords: web server, HTTP, REST API, GraphQL, WebSocket, axum, actix, warp, rocket, tower, hyper, reqwest, middle... | instalada |
| `m01-ownership` | "CRITICAL: Use for ownership/borrow/lifetime issues. Triggers: E0382, E0597, E0506, E0507, E0515, E0716, E0106, value moved, borrowed value does no... | instalada |
| `m02-resource` | "CRITICAL: Use for smart pointers and resource management. Triggers: Box, Rc, Arc, Weak, RefCell, Cell, smart pointer, heap allocation, reference c... | instalada |
| `m03-mutability` | "CRITICAL: Use for mutability issues. Triggers: E0596, E0499, E0502, cannot borrow as mutable, already borrowed as immutable, mut, &mut, interior m... | instalada |
| `m04-zero-cost` | "CRITICAL: Use for generics, traits, zero-cost abstraction. Triggers: E0277, E0308, E0599, generic, trait, impl, dyn, where, monomorphization, stat... | instalada |
| `m05-type-driven` | "CRITICAL: Use for type-driven design. Triggers: type state, PhantomData, newtype, marker trait, builder pattern, make invalid states unrepresentab... | instalada |
| `m06-error-handling` | "CRITICAL: Use for error handling. Triggers: Result, Option, Error, ?, unwrap, expect, panic, anyhow, thiserror, when to panic vs return Result, cu... | instalada |
| `m07-concurrency` | "CRITICAL: Use for concurrency/async. Triggers: E0277 Send Sync, cannot be sent between threads, thread, spawn, channel, mpsc, Mutex, RwLock, Atomi... | instalada |
| `m09-domain` | "CRITICAL: Use for domain modeling. Triggers: domain model, DDD, domain-driven design, entity, value object, aggregate, repository pattern, busines... | instalada |
| `m10-performance` | "CRITICAL: Use for performance optimization. Triggers: performance, optimization, benchmark, profiling, flamegraph, criterion, slow, fast, allocati... | instalada |
| `m11-ecosystem` | "Use when integrating crates or ecosystem questions. Keywords: E0425, E0433, E0603, crate, cargo, dependency, feature flag, workspace, which crate... | instalada |
| `m12-lifecycle` | "Use when designing resource lifecycles. Keywords: RAII, Drop, resource lifecycle, connection pool, lazy initialization, connection pool design, re... | instalada |
| `m13-domain-error` | "Use when designing domain error handling. Keywords: domain error, error categorization, recovery strategy, retry, fallback, domain error hierarchy... | instalada |
| `m14-mental-model` | "Use when learning Rust concepts. Keywords: mental model, how to think about ownership, understanding borrow checker, visualizing memory layout, an... | instalada |
| `m15-anti-pattern` | "Use when reviewing code for anti-patterns. Keywords: anti-pattern, common mistake, pitfall, code smell, bad practice, code review, is this an anti... | instalada |
| `meta-cognition-parallel` | "EXPERIMENTAL: Three-layer parallel meta-cognition analysis. Triggers on: /meta-parallel, 三层分析, parallel analysis, 并行元认知" | instalada |
| `rust-call-graph` | "Visualize Rust function call graphs using LSP. Triggers on: /call-graph, call hierarchy, who calls, what calls, 调用图, 调用关系, 谁调用了, 调用了谁" | instalada |
| `rust-code-navigator` | "Navigate Rust code using LSP. Triggers on: /navigate, go to definition, find references, where is defined, 跳转定义, 查找引用, 定义在哪, 谁用了这个" | instalada |
| `rust-daily` | CRITICAL: Use for Rust news and daily/weekly/monthly reports. Triggers on: rust news, rust daily, rust weekly, TWIR, rust blog, Rust 日报, Rust 周报, R... | instalada |
| `rust-deps-visualizer` | "Visualize Rust project dependencies as ASCII art. Triggers on: /deps-viz, dependency graph, show dependencies, visualize deps, 依赖图, 依赖可视化, 显示依赖" | instalada |
| `rust-learner` | "Use when asking about Rust versions or crate info. Keywords: latest version, what's new, changelog, Rust 1.x, Rust release, stable, nightly, crate... | instalada |
| `rust-refactor-helper` | "Safe Rust refactoring with LSP analysis. Triggers on: /refactor, rename symbol, move function, extract, 重构, 重命名, 提取函数, 安全重构" | instalada |
| `rust-router` | CRITICAL: Use for ALL Rust questions including errors, design, and coding. HIGHEST PRIORITY for: 比较, 对比, compare, vs, versus, 区别, difference, 最佳实践,... | instalada |
| `rust-skill-creator` | "Use when creating skills for Rust crates or std library documentation. Keywords: create rust skill, create crate skill, create std skill, 创建 rust... | instalada |
| `rust-symbol-analyzer` | "Analyze Rust project structure using LSP symbols. Triggers on: /symbols, project structure, list structs, list traits, list functions, 符号分析, 项目结构,... | instalada |
| `rust-trait-explorer` | "Explore Rust trait implementations using LSP. Triggers on: /trait-impl, find implementations, who implements, trait 实现, 谁实现了, 实现了哪些trait" | instalada |
| `unsafe-checker` | "CRITICAL: Use for unsafe Rust code review and FFI. Triggers on: unsafe, raw pointer, FFI, extern, transmute, *mut, *const, union, #[repr(C)], libc... | instalada |

## gregorycarnegie/egui-agent-skills - 6 skills

**Categoria:** Rust GUI (egui/eframe) | **Origem:** github.com/gregorycarnegie/egui-agent-skills | **Licenca:** ver cabecalho de cada skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `eframe-project` | Creates or changes an eframe (egui) application project: Cargo.toml dependencies and features, wgpu or glow renderer, main.rs and the App struct, p... | instalada |
| `egui` | Applies egui and eframe best practices when writing, fixing, refactoring, or debugging Rust GUI code that uses egui. Corrects APIs removed or renam... | instalada |
| `egui-kittest` | Writes and runs egui_kittest UI tests for egui and eframe code. Use for "test this widget", "write a UI test", "kittest", "snapshot test", "update... | instalada |
| `egui-profiler` | Investigates egui and eframe performance problems: "the UI is laggy", "high CPU when idle", "frames drop", "scrolling stutters", or requests to pro... | instalada |
| `egui-review` | Reviews egui and eframe Rust code when the user asks to review, check, audit, or look over GUI code, or before committing UI changes. Runs cargo cl... | instalada |
| `egui-ui-design` | Designs and reviews what users see in egui and eframe apps. Use whenever adding or changing a screen, dialog, confirmation, form, button, error mes... | instalada |

## nledford/engineering-review-board - 7 skills

**Categoria:** Revisão de engenharia | **Origem:** github.com/nledford/engineering-review-board | **Licenca:** ver cabecalho de cada skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `performance-review` | Review performance and scalability using workload, baseline, profiling, query-plan, rendering, concurrency, and resource evidence. Use for bottlene... | instalada |
| `rust-antipatterns` | Rust anti-pattern detection and correction guidance. Use when reviewing or refactoring Rust code for generated-code smells, borrow-checker workarou... | instalada |
| `rust-code-review` | Review Rust code with Rust-specific rigor. Use with code-review when changes touch Rust ownership, lifetimes, traits, error contracts, crate bounda... | instalada |
| `rust-desktop-gui` | Native Rust desktop GUI guidance. Use when building, changing, testing, debugging, or packaging Windows, macOS, or Linux desktop applications with... | instalada |
| `rust-engineering` | Core Rust engineering guidance. Use when adding or changing Rust crates, modules, public APIs, domain logic, ownership and lifetime structure, trai... | instalada |
| `rust-testing-quality` | Rust testing and quality-gate guidance. Use when writing, updating, running, filtering, or reporting Rust unit, integration, end-to-end, property-s... | instalada |
| `systematic-debugging` | Evidence-driven debugging for active bugs, failing tests, runtime exceptions, flaky behavior, performance regressions, build/lint/type/compile fail... | instalada |

## kerryhatcher/rusty-dev - 1 skills

**Categoria:** Rust / desenvolvimento | **Origem:** github.com/kerryhatcher/rusty-dev | **Licenca:** ver cabecalho de cada skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `rust-dev` | Production Rust project setup, code quality, testing, MSRV, supply-chain security, CI/CD, and release automation using Rust Edition 2024. Use when... | instalada |

## apollographql/skills - 1 skill

**Categoria:** Rust / boas praticas | **Origem:** github.com/apollographql/skills | **Licenca:** ver cabecalho da skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `rust-best-practices` | Guide for writing idiomatic Rust code based on Apollo GraphQL's best practices handbook. Use this skill when: (1) writing new Rust code or function... | instalada |

## wshobson/agents - 1 skill

**Categoria:** Rust async (Tokio) | **Origem:** github.com/wshobson/agents | **Licenca:** ver cabecalho da skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `rust-async-patterns` | Master Rust async programming with Tokio, async traits, error handling, and concurrent patterns. Use when building async Rust applications, impleme... | instalada |

## affaan-m/ecc - 1 skill

**Categoria:** Rust / testes | **Origem:** github.com/affaan-m/ecc | **Licenca:** ver cabecalho da skill | **Compatibilidade:** nativa | **Dependencias:** Rust toolchain (cargo)

| Skill | Descricao | Situacao |
|---|---|---|
| `rust-testing` | Rust testing patterns including unit tests, integration tests, async testing, property-based testing, mocking, and coverage. Follows TDD methodolog... | instalada |

## addyosmani/web-quality-skills - 1 skill

**Categoria:** Acessibilidade web (WCAG 2.2) | **Origem:** github.com/addyosmani/web-quality-skills | **Licenca:** ver cabecalho da skill | **Compatibilidade:** nativa | **Dependencias:** Navegador / HTML

| Skill | Descricao | Situacao |
|---|---|---|
| `accessibility` | Audit and improve web accessibility following WCAG 2.2 guidelines. Use when asked to "improve accessibility", "a11y audit", "WCAG compliance", "scr... | instalada |

## ceorkm/mobile-app-ui-design - 1 skill

**Categoria:** UI/UX mobile | **Origem:** github.com/ceorkm/mobile-app-ui-design | **Licenca:** ver cabecalho da skill | **Compatibilidade:** nativa | **Dependencias:** Nenhuma

| Skill | Descricao | Situacao |
|---|---|---|
| `mobile-app-ui-design` | Design high-quality mobile app UI/UX screens, flows, and components. Use this skill whenever the user asks to design a mobile app screen, create ap... | instalada |

---

Nao incluidas: as 15 skills do plugin Superpowers (instalado globalmente como plugin oficial do OpenCode).
