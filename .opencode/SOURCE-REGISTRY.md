# SOURCE-REGISTRY - Fontes usadas na biblioteca de skills

Data de aquisição de todas as fontes: **2026-12-21** (sessão de montagem).
Clones de trabalho: `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\<repo>`.
Relatório detalhado de cada fonte: `D:\projects\NorteEco\.opencode\_research\<fonte>.md`.

| # | Fonte | URL | Licença | Versão / commit | Refs | Uso na biblioteca |
|---|-------|-----|---------|-----------------|------|-------------------|
| 1 | obra/superpowers | https://github.com/obra/superpowers | MIT | v7.1.0 · 522986d (2026-12-11) | repo | **Não copiada** - já ativa como plugin global oficial do OpenCode (14 skills) |
| 2 | mattpocock/skills | https://github.com/mattpocock/skills | MIT | v1.3.2 · 6634aff (2026-12-19) | repo | 35 skills instaladas (4 puladas) |
| 3 | garrytan/gstack | https://github.com/garrytan/gstack | MIT | v1.113.1.0 · fab7520 (2026-12-22) | repo | Instalação em andamento via subagente |
| 4 | vercel-labs/skills | https://github.com/vercel-labs/skills | MIT | v1.12.1 · fbf1a44 (2026-12-21) | repo | É o CLI `skills`; find-skills já instalada globalmente (b8bd983) - **não duplicada** |
| 5 | anthropics/skills | https://github.com/anthropics/skills | Apache-2.0 (LICENSE.txt por skill) | c82f95b (2026-12-04) | repo | 10 skills instaladas (8 + canvas-design + skill-creator) |
| 6 | vercel-labs/agent-skills | https://github.com/vercel-labs/agent-skills | MIT (declarada no README) | 18e8440 (2026-12-11) | repo | 7 instaladas, 2 descartadas |
| 7 | nextlevelbuilder/ui-ux-pro-max-skill | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill | MIT | v2.15.0 · 08bf7cb (2026-12-22) | repo | 7 skills instaladas - também a identificação da referência "ui/ux" |
| 8 | trailofbits/skills | https://github.com/trailofbits/skills | CC BY-SA 4.0 | c8b8821 (2026-12-10) | repo | Instalação em andamento via subagente |
| 9 | phuryn/pm-skills | https://github.com/phuryn/pm-skills | MIT (© 2026 Pawel Huryn) | marketplace 2.3.0 · 9af7bfd (2026-11-08) | repo | 69 skills instaladas, 3 descartadas, 42 comandos não portados |
| 10 | supabase/agent-skills | https://github.com/supabase/agent-skills | MIT | c9be0e9 (2026-10-02) | repo | 2 skills instaladas |
| 11 | getsentry/sentry-for-ai | https://github.com/getsentry/sentry-for-ai | MIT (repo) / Apache-2.0 (frontmatter das skills) | 0fb6147 (2026-12-18) | repo | 8 skills ativas instaladas (26 legacy não) |
| 12 | find-skills (referência do usuário) | https://github.com/vercel-labs/skills/tree/main/skills/find-skills | MIT | b8bd983 instalado (HEAD fbf1a44) | sub-repo | Já instalada em `C:\Users\Dell\.agents\skills` - **não duplicada** |
| 13 | "ui/ux" (referência do usuário) | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill | MIT | v2.15.0 · 08bf7cb | repo | Identificada com alta confiança (= fonte 7); ver `_research\uiux-ref.md` |
| 14 | pierridotite/mobile-agent-testers | https://github.com/pierridotite/mobile-agent-testers | MIT | main · c8e7132 (2026-12-22) | repo | 1 skill instalada (`mobile-agent-testers`, adaptada de plugin Claude Code) |
| 15 | vercel-labs/skills | https://github.com/vercel-labs/skills | MIT | instalada b8bd983 · HEAD fbf1a44 (v1.12.1) | sub-repo `skills/find-skills` | 1 skill instalada (`find-skills`); ver `_research\find-skills.md` |
| 16 | flutter/agent-plugins | https://github.com/flutter/agent-plugins | BSD-3-Clause | 4525385 (2026-12-22) | repo | 1 skill instalada (`flutter-build-responsive-layout`) |

## Observações
- Fonte 12 e 13 são referências ambíguas dadas pelo usuário, resolvidas para as fontes 4 e 7 - não são repos adicionais.
- Nenhum conteúdo de terceiros foi copiado sem que a licença tenha sido lida: MIT e Apache-2.0 permitem uso com atribuição; CC BY-SA 4.0 (trailofbits) exige compartilhamento sob a mesma licença - por isso as skills de trailofbits mantêm seus avisos de licença originais.
- Superpowers não foi copiada para a biblioteca local: o plugin oficial já a fornece.
