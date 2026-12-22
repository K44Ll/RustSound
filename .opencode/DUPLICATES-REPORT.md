# DUPLICATES-REPORT - Skills RatioEcossystem

Data: 2026-12-21. Biblioteca: `.opencode/skills` (178 skills).

## Método

1. Extração do campo `name` do frontmatter de cada SKILL.md e comparação entre as 178 skills → **0 nomes duplicados**.
2. Comparação de nomes de diretório → nenhum duplicado.
3. Análise de sobreposição conceitual entre coleções (mesma função com nomes diferentes).

## Duplicatas reais encontradas e como foram resolvidas

| Skill | Ocorrências | Resolução |
|---|---|---|
| `retro` | pm-skills (instalada antes) e mattpocock/skills | Mantida apenas a cópia já existente (pm-skills); a do mattpocock não foi instalada. |
| `find-skills` | Já instalada globalmente em `C:\Users\Dell\.agents\skills` | Não instalada na biblioteca local - sem cópia dupla. |
| Superpowers (15 skills) | Plugin global oficial do OpenCode | Não copiadas para `.opencode/skills` - mantidas via plugin. |

Nenhum arquivo preexistente foi removido ou sobrescrito durante as instalações (checagem de existência antes de cada cópia).

## Ambiguidades de atribuição (mesmo nome em mais de um repositório de origem)

Resolvidas pelo fato de qual versão foi efetivamente instalada:
- `code-review` - existe no pm-ai-shipping (não instalado) e no mattpocock (instalado) → mattpocock.
- `retro` - pm-skills (instalada) e mattpocock (pulada) → pm-skills.
- `triage` - mattpocock (instalada) e vercel-labs/skills (interna, não instalada) → mattpocock.
- `spec` - gstack (instalada) e anthropics (não instalada) → gstack.
- `design`, `supabase`, `research` - também aparecem como diretório em mais de um clone; a atribuição do índice segue a cópia instalada.

## Sobreposições conceituais (não são duplicatas de arquivo)

- **Code review**: `code-review` (mattpocock, padrões + spec), `review` (gstack, diff antes de landar), `differential-review` (trailofbits, foco em segurança), `ratio-code-review` (própria). Cada uma ataca um eixo diferente; usar a adequada ao contexto em vez de empilhar.
- **Design/UI**: as 5 skills de UI do ui-ux-pro-max (`design`, `brand`, `design-system`, `ui-styling`, `ui-ux-pro-max`) mais `banner-design` e `slides` se sobrepõem por domínio - `ui-ux-pro-max` é a porta de entrada principal; as demais são especializadas.
- **Escrita**: `writing-guidelines` (vercel, revisão de prosa), `writing-beats`/`writing-fragments`/`writing-shape` (mattpocock, processo criativo) e `perfect-docs` (documentação de biblioteca).
- **Debug**: `diagnosing-bugs` (mattpocock), `systematic-debugging` (plugin Superpowers) e `diagnosing-superpowers` - use um por investigação para não duplicar o loop.
- **TDD**: `tdd` (mattpocock) e test-driven-development (plugin) - mesma ideia, fluxos diferentes.
- **Testes**: `test-audit` (gstack) audita a suíte; `ratio-testing` descreve o stack da casa.
- **Brainstorm**: `brainstorming` (plugin) e as `brainstorm-*` do pm-skills (ideação de produto).

## Conclusão

Sem duplicatas de nome ou diretório. As únicas duplicatas de conteúdo foram evitadas (retro, find-skills, Superpowers). As sobreposições restantes são intencionais e documentadas acima.
