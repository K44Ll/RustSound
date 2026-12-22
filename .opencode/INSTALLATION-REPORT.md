# INSTALLATION-REPORT - Biblioteca de Skills RatioEcossystem

Data: 2026-12-21 · Host: OpenCode v2.6.6 (V2) · Windows/PowerShell · Biblioteca: `D:\projects\NorteEco\.opencode\skills`

## Entrega final (10 itens pedidos)

1. **Total de repositórios investigados**: 13 referências, correspondendo a **11 repositórios distintos** - obra/superpowers, mattpocock/skills, garrytan/gstack, vercel-labs/skills, anthropics/skills, vercel-labs/agent-skills, nextlevelbuilder/ui-ux-pro-max-skill, trailofbits/skills, phuryn/pm-skills, supabase/agent-skills, getsentry/sentry-for-ai. As referências "Skill-finder" e "ui/ux" foram resolvidas: find-skills é o subdiretório `skills/find-skills` de vercel-labs/skills, e "ui/ux" corresponde a ui-ux-pro-max-skill (identificação com alta confiança documentada em `_research/uiux-ref.md`, com ambiguidade residual registrada).
2. **Skills encontradas nas coleções**: **339 ativas** (15 superpowers + 39 mattpocock + 67 gstack + 3 vercel-labs/skills + 19 anthropics + 9 vercel agent-skills + 7 uiux + 98 trailofbits + 72 pm + 2 supabase + 8 sentry), além das variantes do gstack e das 26 legacy congeladas do Sentry.
3. **Skills instaladas**: **178** no total - 168 de terceiros + 10 próprias. Contagem por fonte no `SKILLS-INDEX.md`.
4. **Skills adaptadas**: **64 com adaptação documentada** (supabase 1, vercel 4, anthropics 3, uiux 7, pm 11, trailofbits 18, gstack 12, sentry 8) **+ 35 revisadas do mattpocock** (frontmatter e caminhos ajustados). Também 54 arquivos com `$ARGUMENTS` neutralizado.
5. **Skills próprias criadas**: **10** - ratio-architecture, ratio-auth, ratio-security, ratio-lgpd, ratio-design-system, ratio-api-contracts, ratio-product-integration, ratio-release, ratio-code-review, ratio-testing.
6. **Descartadas (com justificativa)**: **14** - react-native-skills (sem projeto React Native/Expo); vercel-cli-with-tokens (redundante e instrui ler `.env`); academy-guide (curso da Claude Academy); brand-guidelines (identidade da Anthropic); claude-api (presa à API Claude; o ecossistema usa NVIDIA NIM); doc-coauthoring e algorithmic-art (dependem de artefatos claude.ai); 3 do pm-ai-shipping (ponteiros para outro repo); claude-handoff, git-guardrails-claude-code e scaffold-exercises (mattpocock); retro (duplicata). **Adiadas por dependência**: docx, pptx, xlsx (falta LibreOffice e Poppler).
7. **Problemas de compatibilidade**: ferramentas do harness Claude (WebFetch, AskUserQuestion, TodoWrite, Task, view, present_files) mapeadas ou reescritas; hooks/gates sem equivalente no OpenCode (viram consultivos); scripts bash/POSIX no Windows; artefatos claude.ai inexistentes; `$ARGUMENTS`/`argument-hint` neutralizados; nomes MCP `mcp__server__tool` mantidos quando são apenas exemplo. Detalhes por skill em `COMPATIBILITY-MATRIX.md`.
8. **Dependências pendentes**: Sentry MCP (`https://mcp.sentry.dev/mcp`, exigido por 5 das 8 skills Sentry); LibreOffice + Poppler (para docx/pptx/xlsx); hooks e helpers do gstack; hooks/LSP do trailofbits (substituídos por notas advisory); Vercel CLI com login (deploy-to-vercel); AskOne (live-polls/live-qa); Shell bash no Windows para scripts POSIX. Já presentes na máquina: Node.js, Python 3.14, Playwright nos projetos.
9. **Resultado dos testes de descoberta/carregamento**: o OpenCode anunciou as skills instaladas como disponíveis durante a sessão (descoberta confirmada); varredura final: **178/178 com SKILL.md, frontmatter com `name` e `description` válidos, 0 nomes duplicados**; carga ponta a ponta testada com uma amostra representativa via ferramenta `skill` (ver seção abaixo).
10. **Caminho dos relatórios**: tudo em `D:\projects\NorteEco\.opencode\` - `SKILLS-INDEX.md`, `INSTALLATION-REPORT.md`, `SOURCE-REGISTRY.md`, `COMPATIBILITY-MATRIX.md`, `DUPLICATES-REPORT.md`, `GSTACK-NOTICE.md`; relatórios de pesquisa e de instalação em `D:\projects\NorteEco\.opencode\_research\`.

## Como foi feito

- **Fase 1 (pesquisa)**: 13 subagentes, um por repositório/referência, clonaram cada coleção e leram README, estrutura, SKILL.md, recursos, licenças e dependências reais. Relatórios em `_research\<repo>.md`.
- **Fase 2 (download)**: coleções completas clonadas em `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\<repo>`; nenhuma skill existente foi sobrescrita.
- **Fases 3-4 (adaptação)**: subagentes de instalação por coleção, com edições rastreadas (frontmatter, mapeamento de ferramentas, caminhos, notas Windows).
- **Fase 5 (prioridades Ratio)**: refletidas na seleção (segurança, auth/SSO, multi-tenancy, testes, review, docs) e nas 10 skills próprias.
- **Fase 6 (QA)**: varredura de frontmatter, nomes duplicados, resíduos de ferramentas Claude, referências e dependências; correções aplicadas.
- **Fase 7 (organização)**: cada skill em seu diretório; índice, matriz, registro de fontes e este relatório.

## Amostra de carregamento

- `cvss-scoring` (trailofbits, SKILL.md único) - carregada com sucesso pela ferramenta `skill`.
- `supabase` (supabase/agent-skills, com references/) - carregada com sucesso pela ferramenta `skill`.

As demais são cobertas pelos anúncios de descoberta do OpenCode e pela validação estrutural dos 178 SKILL.md.

## Notas de licença

MIT (supabase, vercel, uiux, pm, mattpocock, gstack, sentry, find-skills), Apache-2.0 por skill (anthropics), CC BY-SA 4.0 (trailofbits - avisos de atribuição preservados em cada skill), Superpowers MIT via plugin. gstack tem aviso próprio em `GSTACK-NOTICE.md`.
