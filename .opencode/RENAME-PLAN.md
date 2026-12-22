# Plano de rebrand - OrçaBase -> Talha e NorteSoftware -> Ratio

Data: 2026-12-22
Fonte: 16 inventários de subagentes (armazenados no histórico da sessão) cobrindo os dois projetos, o vault, as skills, os relatórios e identificadores.

## Decisões

- **Norte Conta NÃO renomeia**: é o produto de identidade, nome distinto de NorteSoftware. Decisão separada.
- **"norte" como substantivo comum NÃO muda**: "O norte é uma direção, não um lugar.", "Sem norte.", direções da bússola.
- **Homônimos de terceiros NÃO mudam**: "CX NORTE SOFTWARE LTDA", "Norte Software (Tucumán, AR)", "Norte Software S.A. de C.V.".
- **Wordmark**: palavra única - `ratio` e `talha` (semibold), mantendo as marcas gráficas (bússola 4 pontas da Norte, losango/estrela do OrçaBase).
- **Taglines existentes ficam** ("Software com direção", "Orçamentos com direção") até o usuário decidir outra.
- **Estágio 1 (agora)**: só TEXTO HUMANO - copy de UI, títulos, metadata, comentários, docs, vault, skills, relatórios.
- **Estágio 2 (depois, com coordenação de deploy)**: identificadores técnicos (env vars, cookies, tabelas, RPCs, provider, client id, artefatos), com compatibilidade dupla e migração.
- **Estágio 3 (ação externa)**: domínios, caixas postais, nomes de projeto Vercel/Supabase, repos GitHub e pastas raiz.

## Regras do estágio 1 (texto humano)

Substituir:

- `OrçaBase`, `Orçabase`, `OrcaBase`, `Orcabase` (palavra de marca) -> `Talha`
- `NorteSoftware`, `Norte Software` (quando a empresa) -> `Ratio`
- `norte` isolado quando claramente marca em prosa (ex.: "família Norte", "editorial Norte", "ecossistema Norte", "Assistente Norte", "cofre NorteSoftware", "paleta Norte") -> `Ratio`
- Grafias minúsculas `orcabase`/`nortesoftware` SOMENTE quando forem prosa em texto livre (ex.: título de doc "no OrçaBase" é capitalizado; `orcabase/lib/...` é caminho -> NÃO)
- `Norte Conta` NUNCA (a menos que esteja colado em "Software": "conta Norte Software" -> "conta Ratio")
- `@conta.invalida` e e-mails institucionais: NÃO (estágio 3)
- Wordmark nos componentes de logo: `norte`+`software` -> `ratio`; `orça`+`base` -> `talha` (um span único, mesmo estilo).

NÃO substituir (identificadores - estágio 2):

- env vars: `NORTE_SSO_*`, `SSO_ORCABASE_*`, `ORCABASE_SUPABASE_*`, `ORCABASE_DATA_DIR`, `NEXT_PUBLIC_SITE_URL`
- cookies/localStorage: `orcabase-session`, `norte-sso-state`, `norte-recovery`, `norte-tos`, `norte-auth-confirm`, `norte-theme`, `norte-theme-change`
- tabelas/RPCs/colunas: `sso_codes`, `sso_issue_code`, `sso_consume_code`, `orcabase_store`, `orcabase_store_touch_updated_at`
- valores persistidos: `provider: "norte"`, client id `orcabase`, e-mail sintético `norte-...@conta.invalida`
- nomes de pacote (`package.json` name), slugs (`orcabase`, `norte-conta` em products.ts), rotas (`/auth/norte/*`, `/produtos/orcabase`), nomes de arquivo/pasta (`norte-sso.ts`, `norte-account-button.tsx`, `norte.css`, `norte-*` skills), classes CSS (`prose-norte`), tags do vault (`nortesoftware/...`), URLs e domínios
- migrações SQL aplicadas: NUNCA renomear; só comentários de cabeça podem ser reescritos

Regra prática: se o token não tem espaços (snake_case, kebab-case, camelCase, caminho, URL, e-mail), NÃO é estágio 1.

## Fatos-bússola dos inventários (para conferência)

- `nortesoftware`/`NorteSoftware`: 422 refs em nomes (216 grafia capitalizada + 206 minúsculas).
- `orcabase`: 105 refs em nomes; 0 `OrcaBase` camelCase no conteúdo.
- Skills: só as 10 `norte-*` citam as marcas (0 fora delas em 178).
- Docs do NorteSoftware: 154 entradas em 149 linhas (BRAND-COPY 45, IDENTIFIER 13, PATH 43, URL 44, EMAIL 9).
- orcabase/docs: 99 ocorrências (PATH 42 - links internos entre repos).
- Caminhos críticos: diretórios raiz, `app/auth/norte`, `norte-sso.ts`, `.vault\NorteSoftware`, `SSO-NORTE-CONTA.md`, `nortesoftware.spec.ts`, `QA-OrcaBase-Rodada-1.md`.

## Estágio 1 - divisão de execução (subagentes de edição)

| Fatia | Escopo | Observações |
|---|---|---|
| S1 | nortesoftware\app | copy, títulos, metadata, og image, comentários |
| S2 | nortesoftware\components | wordmark `brand/logo.tsx`, footer, chat-widget, forms |
| S3 | nortesoftware\lib + tests + supabase comments + ci.yml | só texto; nada de NORTE_SSO_*/SSO_ORCABASE_*/paths; migrações: apenas comentários |
| S4 | nortesoftware\docs + README.md + AGENTS.md | docs |
| S5 | vault .vault\NorteSoftware (todas as notas) | Norte Conta fica; tags/prefixos ficam |
| S6 | orcabase\app + components | wordmark `brand/logo.tsx`, layout metadata, proposal sheet |
| S7 | orcabase\lib + tests + scripts | comentários/títulos; não tocar em env/cookies/tabelas/provider |
| S8 | orcabase\docs | títulos e prosa; links de arquivo podem ser atualizados no estágio de renomeação |
| S9 | .opencode (skills norte-* conteúdo + relatórios) | sem renomear pastas `norte-*` ainda |

Renomeações de ARQUIVOS/PASTAS e atualização de links: passo final consolidado (depois de todas as fatias), porque cruzam fatias:
`.vault\NorteSoftware` -> `.vault\Ratio`; `NorteSoftware.md` -> `Ratio.md`; `norte.css` -> `ratio.css`; `SSO-NORTE-CONTA.md` (2 repos) -> `SSO-RATIO-CONTA.md`; `nortesoftware.spec.ts` -> `ratio.spec.ts`; `norte-sso.ts`/`norte-sso.test.ts` -> `talha-sso.*`; `norte-account-button.tsx` -> `talha-account-button.tsx`; skills `norte-*` -> `ratio-*`; `QA-OrcaBase-Rodada-1.md` -> `QA-Talha-Rodada-1.md`; `SSO-Norte-Conta.md` do vault fica (Norte Conta).

## Estágio 2 - identificadores (depois; requer Vercel)

Renomear com leitura dupla transitória (novo nome primeiro, antigo como fallback) e atualizar os dois deploys:

- `NORTE_SSO_*` -> `RATIO_SSO_*`; `SSO_ORCABASE_*` -> `SSO_TALHA_*`; `ORCABASE_SUPABASE_*`/`ORCABASE_DATA_DIR` -> `TALHA_*`
- cookies: `orcabase-session` -> `talha-session` (2 literais juntos; desloga todos), `norte-sso-state` -> `ratio-sso-state`, `norte-recovery` -> `ratio-recovery`, `norte-tos` -> `ratio-tos` (prova jurídica - aceitar antigo por transição), `norte-theme` -> `ratio-theme`, `norte-auth-confirm` -> `ratio-auth-confirm`
- rota `/auth/norte/*` -> `/auth/ratio/*` (redirect shim no antigo; IdP aceita as duas URIs na transição)
- `provider: "norte"` -> `"ratio"` + backfill SQL; `norte-{sub}@conta.invalida` -> backfill
- client id `orcabase` -> `talha` (troca simultânea nos dois projetos Vercel)
- `sso_codes`/RPCs -> `ratio_sso_codes`/... com migração SQL e deploy coordenado; `orcabase_store` -> `talha_store` (migração ainda NÃO aplicada - pode renomear arquivo e SQL livremente)
- `x-orcabase-path`, segredo de dev, `orcabase-export-*.json`, nomes de pacote -> renomear direto (baixo risco)

## Estágio 3 - externo (usuário)

- Domínios novos (Ratio e Talha) + DNS + caixas postais; só então trocar e-mails institucionais (~20 pontos) e `NEXT_PUBLIC_SITE_URL`.
- Renomear repositórios no GitHub, remotes, projetos Vercel e projeto Supabase; pastas raiz locais.
- `.env.local`/Vercel: valores de env não são lidos por mim - atualização por você/console.

## Verificação de cada estágio

- Estágio 1: `npm run verify` nos dois projetos + grep de resíduos de copy + build quando fizer sentido.
- Estágio 2: testes SSO dos dois lados, `sso_codes` migrada, login E2E nos dois deploys.
- Nunca imprimir segredos; nunca ler .env.

## Perguntas abertas para o usuário

1. Fica "Norte Conta"? (assumo que sim)
2. Ficam as taglines "O norte é uma direção, não um lugar." e "Software com direção"?
3. Os novos domínios/e-mails da Ratio e do Talha já existem? (bloqueia estágio 3)
4. Renomeamos os repositórios/projetos na Vercel e no GitHub? (você executa)
