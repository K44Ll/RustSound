# Progresso da missão - Biblioteca de Skills RatioEcossystem

Atualizado: 2026-12-21 (estado final)
Destino: D:\projects\NorteEco\.opencode\skills

## Repositórios e estado

| # | Repositório | Pesquisa | Instalação |
|---|-------------|----------|------------|
| 1 | obra/superpowers | CONCLUÍDA (15 skills, MIT, 522986d, v7.1.0) | via plugin oficial (já ativo no OpenCode global); registrar, não duplicar; pinar #v7.1.0 |
| 2 | mattpocock/skills | CONCLUÍDA (39 skills, MIT, 6634aff, v1.3.2) | 35 INSTALADAS (frontmatter/caminhos revisados); 4 não instaladas: retro (duplicata), claude-handoff, git-guardrails-claude-code, scaffold-exercises |
| 3 | garrytan/gstack | CONCLUÍDA (67 skills topo, MIT, fab7520, v1.113.1.0) | 12 INSTALADAS (parciais - sem hooks no OpenCode, gates consultivos); subconjunto curado; aviso em GSTACK-NOTICE.md |
| 4 | vercel-labs/skills | CONCLUÍDA (CLI `skills` v1.12.1, fbf1a44, MIT) | find-skills já instalada na biblioteca pessoal global; não duplicar |
| 5 | anthropics/skills | CONCLUÍDA (19 skills, Apache-2.0, c82f95b) | 10 INSTALADAS (3 adaptadas: mcp-builder, webapp-testing, skill-creator); docx/pptx/xlsx adiadas (LibreOffice/Poppler ausentes); claude-api, doc-coauthoring, algorithmic-art, academy-guide, brand-guidelines não instaladas |
| 6 | vercel-labs/agent-skills | CONCLUÍDA (18e8440, MIT) | 7 INSTALADAS (4 adaptadas); 2 descartadas (react-native-skills, vercel-cli-with-tokens) |
| 7 | nextlevelbuilder/ui-ux-pro-max-skill | CONCLUÍDA (7 skills, MIT, 08bf7cb, v2.15.0) | 7 INSTALADAS (adaptadas) |
| 8 | trailofbits/skills | CONCLUÍDA (98 skills, CC BY-SA 4.0, c8b8821) | 18 INSTALADAS (adaptadas; subconjunto curado de segurança); atribuição preservada |
| 9 | phuryn/pm-skills | CONCLUÍDA (72 skills, MIT, 9af7bfd) | 69 INSTALADAS (11 adaptadas); 3 descartadas; 42 comandos não portados |
| 10 | find-skills (ref. ambígua) | CONCLUÍDA - origem: vercel-labs/skills (MIT) | não duplicar (já global em C:\Users\Dell\.agents\skills) |
| 11 | ui/ux (ref. ambígua) | CONCLUÍDA - identificada como nextlevelbuilder/ui-ux-pro-max-skill (alta confiança; ver uiux-ref.md) | 7 INSTALADAS |
| 12 | supabase/agent-skills | CONCLUÍDA (c9be0e9, 2026-10-02, MIT) | INSTALADAS: supabase (adaptada), supabase-postgres-best-practices (nativa) |
| 13 | getsentry/sentry-for-ai | CONCLUÍDA (0fb6147, 2026-12-18; frontmatter Apache-2.0) | 8 INSTALADAS (adaptadas, referências hidratadas sem rede); Sentry MCP pendente |

## Adaptações feitas

- supabase/SKILL.md: `.mcp.json` -> config MCP do OpenCode; nota de curl no Windows (NUL em vez de /dev/null).
- web-design-guidelines: removido `argument-hint`; `$ARGUMENTS` -> pedir arquivos ao usuário.
- writing-guidelines: command.md vendorizado em references/ (sem fetch de rede); removido `$ARGUMENTS`/`argument-hint` do snapshot; SKILL.md reescrito.
- deploy-to-vercel: nota PowerShell (2>$null, Get-Content, Start-Sleep); removidas notas de sandbox Codex/claude.ai.
- vercel-optimize: `questionPayload` -> pergunta em texto simples; nota Windows (bash/jq; sub-agent -> `subagent` general).
- pm-skills (11): bloco "Inputs" no lugar de `$VAR` (user-stories, job-stories, wwas, test-scenarios, dummy-dataset, live-qa, review-resume, draft-nda, privacy-policy, grammar-check); live-polls intacta. dummy-dataset também corrigiu o template Python.
- Neutralização de `$ARGUMENTS`: 54 arquivos (skills PM -> "the provided input"; web-design-guidelines -> "the files the user names"). Restam 2 menções explicativas intencionais (brand, slides).
- anthropics: mcp-builder (WebFetch -> webfetch, 4x); webapp-testing (/tmp -> caminho relativo); skill-creator (/tmp -> pasta temp com nota Windows; present_files -> relatar caminho; CLI `claude` marcada indisponível; staging local).
- uiux (7): 6 argument-hint removidos; AskUserQuestion -> ferramenta `question`; `$ARGUMENTS` -> instrução de pedir ao usuário.
- mattpocock (35): frontmatter limpo, CLAUDE.md -> AGENTS.md (3), /clear e /compact reescritos, notas Windows e de subagentes.
- trailofbits (18): hooks/LSP/Workflow JS/allowed-tools -> notas advisory; mapeamento todowrite/question/webfetch; caminhos relativos; avisos CC BY-SA preservados.
- gstack (12): resíduos de host Claude documentados; gates consultivos; diagram sem render SVG/PNG.
- sentry (8): AskUserQuestion -> question; WebFetch -> webfetch; notas PowerShell; links validados (0 quebrados).
- plan-devex-review/dx-hall-of-fame.md: "AskUserQuestion design" -> "Question-tool design" (ferramenta `question` do OpenCode).

## Evidências locais

- OpenCode v2.6.6 (V2).
- Superpowers já instalado via plugin (`opencode.jsonc` global, spec git+https) com 14 skills.
- Biblioteca pessoal global: C:\Users\Dell\.config\opencode\skills (~75 skills de vídeo/cinema/wiki/negócios).
- find-skills já existe em C:\Users\Dell\.agents\skills\find-skills (registrada em .skill-lock.json; NÃO fica em .config\opencode\skills).

## Estado final

- 178 skills em D:\projects\NorteEco\.opencode\skills (168 de terceiros + 10 próprias Ratio).
- Distribuição: Supabase 2, Vercel 7, Anthropic 10, UI-UX 7, PM 69, Matt Pocock 35, Trail of Bits 18, gstack 12, Sentry 8, Ratio 10.
- QA final: 178/178 com SKILL.md e frontmatter válido (name + description), 0 nomes duplicados; amostra de carregamento OK (cvss-scoring e supabase).
- Relatórios finais em D:\projects\NorteEco\.opencode: SKILLS-INDEX.md, INSTALLATION-REPORT.md, SOURCE-REGISTRY.md, COMPATIBILITY-MATRIX.md, DUPLICATES-REPORT.md, GSTACK-NOTICE.md; detalhes por fonte em _research\.
