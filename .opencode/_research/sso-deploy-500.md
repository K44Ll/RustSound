# SSO Norte Conta → Talha: diagnóstico do HTTP 500 e checklist de deploy

> Investigação somente-leitura de código (nenhum `.env` lido). Alvos novos:
> IdP Ratio `https://ratio-pearl.vercel.app` (nortesoftware) e Talha
> `https://talha-theta.vercel.app` (orcabase). Documentação antiga dos repos
> ainda cita `nortesoftware.vercel.app` / `orcabase-pearl.vercel.app`: são os
> domínios antigos, não os atuais.

## 1. Resumo

O 500 do `GET /auth/norte/start` **não** vem do botão nem do `NEXT_PUBLIC_SITE_URL`.
Com `NORTE_SSO_*` presentes, `isNorteSsoConfigured` é `true` e o handler segue;
logo depois ele assina o cookie de `state` com `SESSION_SECRET`
(`createStateToken` → `signState` → `sessionSecret()` em
`orcabase/lib/auth/session-token.ts:21-29`). Em produção, sem `SESSION_SECRET`,
essa função **lança exceção de propósito** ("falha fechada") e o handler não a
captura → HTTP 500 sem corpo.

Candidato secundário de 500 no start: `NORTE_SSO_ISSUER` presente mas malformado
(sem `https://`, por exemplo). `new URL("/conta/sso/authorize", issuer)` em
`app/auth/norte/start/route.ts:32` lança `TypeError` antes de qualquer redirect.

O `og:url` em `http://localhost:3000` é outro sintoma, independente: falta
`NEXT_PUBLIC_SITE_URL`, e `app/layout.tsx:30-33` cai no fallback
`http://localhost:3000` para `metadataBase` (idem `sitemap.ts` e `robots.ts`).
`NEXT_PUBLIC_*` é inlinado em build: corrigir exige **novo build**, não só env.

Observação extra: o mesmo `SESSION_SECRET` ausente também derruba o callback com
500, porque `verifyStateToken` é chamado fora de `try/catch` em
`app/auth/norte/callback/route.ts:20-22`.

## 2. Tabela sintoma → causa

| Sintoma | Causa provável (código) | Onde confirmar |
| --- | --- | --- |
| `GET /auth/norte/start` → HTTP 500 corpo vazio | `SESSION_SECRET` ausente em produção ao assinar o cookie de state (`session-token.ts:24-27` via `talha-sso.ts:49`). Alternativa: `NORTE_SSO_ISSUER` inválido em `new URL(...)` (`start/route.ts:32`). | Log de função na Vercel; `curl -I` sem seguir redirect; conferir env do deployment. |
| Botão "Entrar com conta Ratio" desabilitado | `isNorteSsoConfigured` falso no runtime do servidor: falta ao menos um de `NORTE_SSO_ISSUER`, `NORTE_SSO_CLIENT_ID`, `NORTE_SSO_CLIENT_SECRET`, `NORTE_SSO_REDIRECT_URI`, `NORTE_SSO_PUBLIC_KEY` (`talha-sso.ts:21-29`), lidos no escopo do módulo. Env adicionada só em Preview/Development, ou deploy antigo. | `app/(auth)/entrar/page.tsx:48-51`; env do deployment em produção. |
| Redireciona `/entrar?norte=indisponivel` | Mesmo conjunto de env ausente: no start (`start/route.ts:17-21`) ou no callback (`callback/route.ts:40`). | Env do deployment que atende a URL. |
| `/entrar?norte=expirado` | Cookie `norte-sso-state` ausente/inválido/expirado: `SESSION_SECRET` diferente entre start e callback (deploy distinto ou env alterada), callback em host diferente do start (cookie host-only), path do redirect ≠ `/auth/norte`, mais de 10 min, outro navegador, `state` não bate (`callback/route.ts:20-46`). | Cookie no DevTools; `SESSION_SECRET` do deployment. |
| `/entrar?norte=erro` | Falha genérica do callback: troca do token respondeu não-ok, resposta sem `token`, JWT rejeitado (assinatura/`iss`/`aud`/`exp`/`iat`/`sub`/`jti`), ou falha ao criar sessão/gravar no store (`callback/route.ts:54-94,132-150`). Log: `norte-sso: falha na troca ou validação do token`. | Logs da Vercel do Talha; motivo interno não aparece na URL. |
| `/entrar?norte=conta-local` | O e-mail do JWT já pertence a uma conta local do Talha; não há merge silencioso (`callback/route.ts:105-110`). | Entrar uma vez com senha local para vincular. |
| IdP `/api/sso/token` → `invalid_client` (401) | `client_id` desconhecido ou `client_secret` não bate com o SHA-256 de `SSO_ORCABASE_CLIENT_SECRET` (`nortesoftware/app/api/sso/token/route.ts:64-67`). | Par cliente/segredo nos dois projetos. |
| IdP `/api/sso/token` → `invalid_client` (503) | SSO do IdP incompleto: falta `NORTE_SSO_ISSUER`, chave privada/pública ou nenhum cliente `SSO_ORCABASE_*` registrado (`config.ts:41-67`, `token/route.ts:62`). | Env do projeto Ratio. |
| IdP → `invalid_grant` (400) | Code inexistente/expirado (>60 s)/já consumido; `client_id` ou `redirect_uri` da troca diferente do authorize; PKCE verifier não bate (`token/route.ts:91-98`). | Reenviar o fluxo uma vez; comparar redirect URI dos dois lados. |
| Redirect URI rejeitado | Tela do IdP "Este pedido de acesso não é válido." (HTTP 200, não é redirect): `redirect_uri` não é **exatamente igual** ao único valor de `SSO_ORCABASE_REDIRECT_URI`, cliente desconhecido, `response_type` ≠ `code`, `state` vazio, `code_challenge_method` ≠ S256 ou challenge malformado (`nortesoftware/app/conta/sso/authorize/page.tsx:40-64`). | Comparação literal caractere a caractere. |
| JWT inválido | `NORTE_SSO_PUBLIC_KEY` do Talha não casa com a privada do IdP; `iss` diferente entre os projetos; `aud` ≠ `NORTE_SSO_CLIENT_ID`; token expirado/relógio; `sub` não-UUID; `jti` curto (`talha-sso.ts:136-219`). | Logs do Talha; decodificar o JWT (sem imprimir segredo). |
| Cookie de sessão não persiste | `SESSION_SECRET` ausente/mudando (sessão e state usam a mesma HMAC); `Secure` em produção exige HTTPS; store: na Vercel sem `ORCABASE_SUPABASE_URL/KEY` a sessão não é gravada (disco somente-leitura) e o callback devolve `?norte=erro` antes do cookie; Supabase errado/migração ausente também quebram; cookie host-only não vale em outro domínio (`session.ts:19-54`, `repositories/index.ts:12-22`). | Cookies no DevTools; logs; tabela `orcabase_store`. |

## 3. Variáveis de ambiente por projeto

### IdP: `nortesoftware` (Ratio) — `https://ratio-pearl.vercel.app`

| Variável | Forma esperada | Obrigatória | Se faltar/errar |
| --- | --- | --- | --- |
| `NORTE_SSO_ISSUER` | `https://ratio-pearl.vercel.app` — **sem barra final** (o código remove barras, mas mantenha exato), igual ao valor do Talha | Sim | `isSsoConfigured` falso → token 503; `iss` do JWT vazio/divergente → Talha rejeita |
| `NORTE_SSO_PRIVATE_KEY` | PEM Ed25519 **privada** (PKCS8), quebras de linha como `\n` literal ou reais | Sim | Sem JWT → 503; PEM inválido → 500 no token |
| `NORTE_SSO_PUBLIC_KEY` | PEM SPKI **pública** correspondente à privada | Sim (o IdP nem valida, mas entra no `isSsoConfigured`) | 503; se não casar com a do Talha, JWT inválido |
| `NORTE_SSO_KID` | opcional; default `norte-2026-01` | Não | Só informativo na fase 1 (o Talha não confere `kid`) |
| `SSO_ORCABASE_CLIENT_ID` | mesmo valor do `NORTE_SSO_CLIENT_ID` do Talha (ex.: `orcabase`) | Sim | Cliente não registrado → authorize inválido e token `invalid_client` |
| `SSO_ORCABASE_CLIENT_SECRET` | mesmo valor do `NORTE_SSO_CLIENT_SECRET` do Talha (só o hash SHA-256 fica em memória) | Sim | Cliente não registrado / `invalid_client` |
| `SSO_ORCABASE_REDIRECT_URI` | `https://talha-theta.vercel.app/auth/norte/callback` — **idêntico** ao do Talha | Sim | Cliente não registrado ou authorize inválido |

### Produto: `orcabase` (Talha) — `https://talha-theta.vercel.app`

| Variável | Forma esperada | Obrigatória | Se faltar/errar |
| --- | --- | --- | --- |
| `NORTE_SSO_ISSUER` | `https://ratio-pearl.vercel.app` — mesmo valor do IdP | Sim | Botão desabilitado/`indisponivel`; ou JWT com `iss` divergente → `?norte=erro` |
| `NORTE_SSO_CLIENT_ID` | = `SSO_ORCABASE_CLIENT_ID` | Sim | Desabilitado; `invalid_client`; `aud` inválido |
| `NORTE_SSO_CLIENT_SECRET` | = `SSO_ORCABASE_CLIENT_SECRET` | Sim | Desabilitado; `invalid_client` |
| `NORTE_SSO_REDIRECT_URI` | `https://talha-theta.vercel.app/auth/norte/callback` — **idêntico** ao IdP | Sim | Desabilitado; redirect rejeitado; `invalid_grant` |
| `NORTE_SSO_PUBLIC_KEY` | = `NORTE_SSO_PUBLIC_KEY` do IdP (SPKI PEM; `\n` literal aceito) | Sim | Desabilitado; JWT inválido → `?norte=erro` |
| `SESSION_SECRET` | alto entropia (`openssl rand -hex 32`), estável entre deployments que atendem start e callback | **Sim em produção** | **500 no start e no callback**; se mudar, `?norte=expirado` e todos deslogados |
| `NEXT_PUBLIC_SITE_URL` | `https://talha-theta.vercel.app` (sem barra final) | Não para o SSO; sim para metadata | `og:url`/sitemap/robots em `localhost:3000`; exige **novo build** |
| `ORCABASE_SUPABASE_URL` | `https://<ref>.supabase.co` | Sim na Vercel (persistência) | Store em disco somente-leitura → `?norte=erro` ao criar sessão/conta; log de aviso |
| `ORCABASE_SUPABASE_KEY` | service role key do projeto Supabase do Talha (server-only) | Sim na Vercel | Com anon/RLS deny-all: leitura vazia e escrita negada → `?norte=erro`; migração `orcabase_store` precisa existir |
| `ORCABASE_DATA_DIR` | opcional; diretório local (testes/demos) | Não | Default `./data`; na Vercel não resolve persistência (`/tmp` é efêmero) |

Indiretas no IdP: o endpoint `/api/sso/token` usa `NEXT_PUBLIC_SUPABASE_URL`/`NEXT_PUBLIC_SUPABASE_ANON_KEY` (`lib/env.ts:49-55`) para consumir o code; sem elas a troca responde 503. Isso já existe na produção do Ratio e não muda neste deploy.

### Regras de ouro

- **Issuer sem barra final** e idêntico nos dois projetos (o código normaliza barras finais, mas `https` vs `http`, host, maiúsculas e path contam).
- **Redirect URI com igualdade exata**: esquema, host, path e caixa; sem barra final, sem curinga. O mesmo string nos dois projetos.
- **PEM com `\n` literal** é aceito (`normalizePem`), mas cole a chave inteira, com cabeçalho/rodapé; sem aspas em volta.
- **Valores casam entre projetos**: issuer ↔ issuer; client id ↔ client id; secret ↔ secret; redirect ↔ redirect; public key ↔ public key.

## 4. Checklist de deploy (domínios novos)

Pré-condição: gerar uma vez o par Ed25519 e o `SESSION_SECRET`; guardar fora do repositório.

1. **Talha (Vercel → projeto orcabase → Settings → Environment Variables, escopo Production)**
   - `SESSION_SECRET` = segredo novo (`openssl rand -hex 32`).
   - `NEXT_PUBLIC_SITE_URL` = `https://talha-theta.vercel.app`.
   - `NORTE_SSO_ISSUER` = `https://ratio-pearl.vercel.app`.
   - `NORTE_SSO_CLIENT_ID` / `NORTE_SSO_CLIENT_SECRET` = os mesmos do IdP.
   - `NORTE_SSO_REDIRECT_URI` = `https://talha-theta.vercel.app/auth/norte/callback`.
   - `NORTE_SSO_PUBLIC_KEY` = chave pública do IdP.
   - `ORCABASE_SUPABASE_URL` / `ORCABASE_SUPABASE_KEY` (service role) quando a persistência estiver ligada; migração `orcabase_store` aplicada.
2. **Ratio (Vercel → projeto nortesoftware → Environment Variables, Production)**
   - `NORTE_SSO_ISSUER` = `https://ratio-pearl.vercel.app`.
   - `NORTE_SSO_PRIVATE_KEY` / `NORTE_SSO_PUBLIC_KEY` / `NORTE_SSO_KID`.
   - `SSO_ORCABASE_CLIENT_ID` / `SSO_ORCABASE_CLIENT_SECRET` = os mesmos do Talha.
   - `SSO_ORCABASE_REDIRECT_URI` = `https://talha-theta.vercel.app/auth/norte/callback`.
3. **Redeploy dos dois projetos** (Vercel → Deployments → Redeploy, sem reaproveitar build antigo). Env nova não entra em deployment existente; `NEXT_PUBLIC_*` só muda com build novo.
4. **Verificar o start**: `GET https://talha-theta.vercel.app/auth/norte/start` deve responder `307` para `https://ratio-pearl.vercel.app/conta/sso/authorize?...` com `Set-Cookie: norte-sso-state=...`, **nunca 500**.
5. **Verificar o authorize**: logar na Norte Conta e abrir a URL; deve aparecer a tela de consentimento, não "Este pedido de acesso não é válido."
6. **Verificar o callback**: aprovar; deve voltar a `https://talha-theta.vercel.app/painel` com `Set-Cookie: orcabase-session=...`; se cair em `/entrar?norte=...`, ler o motivo na tabela acima e o log da Vercel.
7. **Verificar o metadata**: `og:url` deve sair `https://talha-theta.vercel.app`.
8. **Repetir o teste no domínio exato** que o usuário usa; preview deployments têm host e env próprios e não compartilham cookie com produção.

## 5. O que NÃO mudar

- **Marca "Norte Conta"**: é o nome do produto de identidade e não faz parte deste deploy.
- **Identificadores que exigem migração coordenada** (estágio 2 do rebrand, fora deste incidente): nomes `NORTE_SSO_*`, `SSO_ORCABASE_*`, `ORCABASE_SUPABASE_*`; cookies `orcabase-session`, `norte-sso-state`; rota `/auth/norte/*`; `provider: "norte"` gravado no store; client id `orcabase`; tabelas `sso_codes` e `orcabase_store`. Trocar só um lado quebra o SSO e a sessão dos usuários existentes.
- **Norte Conta / Ratio**: não alterar chaves, segredo de cliente nem redirect URI antigo no IdP antes de o Talha novo estar validado; se precisar manter os dois domínios do Talha vivos ao mesmo tempo, registre o que o deployment ativo do IdP aceita e lembre que há **um** redirect URI exato por cliente/ambiente.
