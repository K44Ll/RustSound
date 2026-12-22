# COMPATIBILITY-MATRIX - Skills RatioEcossystem

Data: 2026-12-21. Host: OpenCode v2.6.6 (V2), Windows/PowerShell.
Legenda: **Nativo** = funciona como veio, sem edição · **Adaptada e testada** = editada para o OpenCode e revalidada · **Parcial** = funciona com limitações documentadas · **Nao compativel** = não instalada, com motivo.

## Visão geral por fonte

| Fonte | Nativo | Adaptada e testada | Parcial | Nao instalada / nao compativel |
|---|---|---|---|---|
| supabase/agent-skills | supabase-postgres-best-practices | supabase | - | - |
| vercel-labs/agent-skills | 3 | 4 | - | react-native-skills; vercel-cli-with-tokens |
| anthropics/skills | 7 | 3 | docx, pptx, xlsx (dependencias ausentes) | claude-api; doc-coauthoring; algorithmic-art; academy-guide; brand-guidelines |
| nextlevelbuilder/ui-ux-pro-max-skill | - | 7 | - | - |
| phuryn/pm-skills | 58 | 11 | - | 3 (pm-ai-shipping); 42 comandos slash |
| mattpocock/skills | maioria | 35 revisadas | - | 3 + retro (duplicata) |
| trailofbits/skills | - | 18 | - | 80 (subconjunto curado de 98) |
| garrytan/gstack | - | - | 12 | ~55 (subconjunto curado de 67+) |
| getsentry/sentry-for-ai | - | 8 | 5 dependem do Sentry MCP | 26 legacy (congeladas pelo upstream) |
| vercel-labs/skills | find-skills (já global) | - | - | pr-labeling; triage (ferramentas Factory) |
| obra/superpowers | plugin global oficial | - | diagnosing-superpowers (scripts bash) | - |
| Ratio (próprias) | 10 | - | - | - |

## Detalhe por fonte

### supabase/agent-skills (MIT)
- `supabase` - **Adaptada**: caminho de troubleshooting `.mcp.json` → configuração MCP do OpenCode (`opencode.json`/`opencode.jsonc`, seção `mcp`, ou `opencode mcp add`); nota de `curl` no Windows (`curl.exe -so NUL -w "%{http_code}"`).
- `supabase-postgres-best-practices` - **Nativo**: 31 regras SQL em 8 categorias intactas.

### vercel-labs/agent-skills (MIT)
- **Nativas (3)**: vercel-react-best-practices (70 regras), vercel-composition-patterns (8 padrões), vercel-react-view-transitions.
- **Adaptadas (4)**: web-design-guidelines (argument-hint removido; `$ARGUMENTS` → pedir arquivos ao usuário); writing-guidelines (references/command.md vendorizado localmente; SKILL.md lê o arquivo local; snapshot limpo); deploy-to-vercel (nota PowerShell; notas de sandbox Codex/claude.ai removidas; troubleshooting generalizado); vercel-optimize (questionPayload → pergunta em texto; nota Windows sobre bash/jq; mapeamento sub-agent → `subagent`).
- **Descartadas**: react-native-skills (não há projeto React Native/Expo no ecossistema); vercel-cli-with-tokens (redundante com deploy-to-vercel e instrui ler `.env`).

### anthropics/skills (Apache-2.0 por skill)
- **Nativas (7)**: frontend-design, internal-comms, discernment-nudge, theme-factory, pdf, slack-gif-creator, canvas-design.
- **Adaptadas (3)**: mcp-builder (WebFetch → webfetch, 4 ocorrências em 2 arquivos); webapp-testing (`/tmp/...` → caminho relativo); skill-creator (`/tmp` → pasta temporária com nota Windows; present_files → relatar o caminho; `claude` CLI marcado como indisponível no OpenCode; staging local).
- **Adiadas por dependência**: docx, pptx, xlsx - exigem LibreOffice e Poppler (pdftoppm), ausentes nesta máquina (Python 3.14 existe).
- **Não compatíveis**: claude-api (fortemente presa à API Claude; o ecossistema usa NVIDIA NIM); doc-coauthoring e algorithmic-art (dependem de artefatos claude.ai); academy-guide (curso da Claude Academy); brand-guidelines (identidade visual da Anthropic).

### nextlevelbuilder/ui-ux-pro-max-skill (MIT)
- **Adaptadas (7)**: banner-design, brand, design, design-system, slides, ui-styling, ui-ux-pro-max - 6 `argument-hint` removidos; AskUserQuestion → ferramenta `question` (8 pontos); `$ARGUMENTS` → instrução de pedir ao usuário (5 pontos).
- Dependências: Python stdlib, Node 18+, npx shadcn. Scripts de geração de imagem leem `.env` de `~/.claude` - **não executar**.

### phuryn/pm-skills (MIT)
- **Nativas/adaptadas (69 instaladas)**: 11 adaptadas (`$PRODUCT`/`$FEATURE`/etc. → bloco "Inputs" que pede o que faltar ao usuário): user-stories, job-stories, wwas, test-scenarios, dummy-dataset, live-qa, review-resume, draft-nda, privacy-policy, grammar-check. live-polls não precisou de mudança.
- 54 arquivos tiveram `$ARGUMENTS` neutralizado ("the provided input").
- **Não instaladas**: pm-ai-shipping (code-review, intended-vs-implemented, shipping-artifacts - apenas ponteiros para phuryn/product-engineering). Os 42 comandos slash não foram portados (específicos de Claude/Cowork; poderiam ir para `.opencode/command`).

### mattpocock/skills (MIT)
- **35 instaladas, revisadas**: frontmatter limpo (`argument-hint`, `disable-model-invocation` removidos), `agents/openai.yaml` não copiado, CLAUDE.md → AGENTS.md em 3 skills, `/clear` e `/compact` reescritos, notas de Windows e de subagentes (background no OpenCode) adicionadas.
- **Não instaladas**: retro (já existia, vinda do pm-skills), claude-handoff, git-guardrails-claude-code, scaffold-exercises.

### trailofbits/skills (CC BY-SA 4.0)
- **18 instaladas (adaptadas)**: hooks, LSP, `Workflow` JS, `allowed-tools`, `Task`/`Agent`/`SendMessage`, TodoWrite e AskUserQuestion sem equivalente → substituídos por notas advisory, mapeamento para `todowrite`/`question`/`webfetch` e caminhos relativos. 71 das 98 usam bash, que no Windows depende de um shell disponível.
- Atribuição preservada: LICENSE, UPSTREAM-README.md e seção de atribuição em cada skill (a licença CC BY-SA exige manter os avisos).

### garrytan/gstack (MIT - ver GSTACK-NOTICE.md)
- **12 instaladas (parciais)**: plan-eng-review, plan-design-review, plan-devex-review, review, spec, test-audit, digital-twin, deslop-shared-libs, document-generate, document-release, health, diagram.
- Limitações: sem os hooks do gstack no OpenCode os gates são consultivos; helpers `gstack-*` e `/gstack-ship` não existem localmente; `diagram` não renderiza SVG/PNG; trechos shell com `CLAUDECODE`/host detection não rodam no PowerShell. Dependências opcionais ausentes: Aside, Codex CLI, gbrain. O próprio gstack trata OpenCode como host experimental.

### getsentry/sentry-for-ai (MIT no repo, frontmatter Apache-2.0)
- **8 instaladas (adaptadas)**: sentry-create-alert, sentry-debug-issue, sentry-fix-stack-traces, sentry-get-started, sentry-instrument, sentry-otel-exporter-setup, sentry-setup-releases, sentry-snapshots-cocoa. AskUserQuestion → question; WebFetch → webfetch; notas PowerShell; referências hidratadas localmente (sem rede) e validadas (0 links quebrados).
- **Dependência pendente**: Sentry MCP (https://mcp.sentry.dev/mcp) não configurado - 5 das 8 dependem dele.

### vercel-labs/skills (MIT)
- find-skills já está instalada globalmente (`C:\Users\Dell\.agents\skills`) - não duplicada. pr-labeling e triage são internas e dependem de ferramentas Factory.

### obra/superpowers (MIT)
- Mantida via plugin global oficial do OpenCode (já instalado) - não copiada para a biblioteca. Recomendação: pinar `#v7.1.0`. diagnosing-superpowers é parcial no Windows (scripts bash).

### Ratio (próprias)
- **10 nativas**: ratio-architecture, ratio-auth, ratio-security, ratio-lgpd, ratio-design-system, ratio-api-contracts, ratio-product-integration, ratio-release, ratio-code-review, ratio-testing - escritas para este ecossistema a partir dos fatos reais dos dois projetos.

## Problemas de compatibilidade transversais

1. **Ferramentas do harness Claude** (WebFetch, AskUserQuestion, TodoWrite, Task, view, present_files) - mapeadas para webfetch/question/todowrite/subagent ou reescritas.
2. **Hooks e gates** (PreToolUse/PostToolUse, gstack hooks) - sem equivalente no OpenCode; viram consultivos.
3. **Scripts bash/POSIX em Windows** - dependem de shell disponível; notas PowerShell adicionadas onde aplicável.
4. **Artefatos hospedados** (claude.ai artifacts) - sem equivalente; skills dependentes não instaladas.
5. **Nomes de ferramentas MCP** no formato `mcp__server__tool` - padrão real do protocolo MCP, mantido quando é só exemplo.
6. **Substituição de argumentos** (`$ARGUMENTS`, `argument-hint`) - não existem no OpenCode; neutralizados.
7. **Dependências externas** - Sentry MCP, LibreOffice, Poppler, AskOne, Vercel CLI (login), hooks gstack.
