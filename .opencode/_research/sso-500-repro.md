# SSO Norte Conta: 500 em `/auth/norte/start` no deploy Talha

Data: 22/12/2026 · Repo: `orcabase` (produto Talha) · Deploy: https://talha-theta.vercel.app

## Reprodução local

`npm run build` OK, depois `node node_modules/next/dist/bin/next start -p 3211`
(NODE_ENV=production) e `curl.exe "http://localhost:3211/auth/norte/start?proximo=%2Fpainel"`.

| Cenário | HTTP observado |
| --- | --- |
| Sem `SESSION_SECRET` | **500 Internal Server Error**, corpo vazio (0 bytes) |
| Com `SESSION_SECRET=teste-local-nao-prod` | **307 Temporary Redirect** para `<issuer>/conta/sso/authorize?...` + `set-cookie: norte-sso-state=...` |
| Com `SESSION_SECRET` e `NORTE_SSO_ISSUER=norte.example.com` (simulado, sem esquema) | **500**, log `code: 'ERR_INVALID_URL'` |

O comportamento local confirma o do deploy: o 500 acontece antes de qualquer resposta de
redirect ser montada, e o corpo vazio é a assinatura do throw não tratado no route handler.

## Causa raiz provável

1. **`SESSION_SECRET` ausente em produção** (principal): `app/auth/norte/start/route.ts:43`
   chama `createStateToken(...)` → `lib/auth/talha-sso.ts:49` (`signState`) →
   `lib/auth/session-token.ts:21-29` (`sessionSecret()`), que lança
   `"SESSION_SECRET ausente em produção"` quando a variável falta com `NODE_ENV=production`.
   O throw não é capturado no route handler → Next devolve 500 cru.
2. **`NORTE_SSO_ISSUER` malformado** (secundária): `app/auth/norte/start/route.ts:32`
   (`new URL("/conta/sso/authorize", issuer)`) lança `TypeError [ERR_INVALID_URL]` se o
   issuer não for URL absoluta válida.
3. **Config de deploy incompleta**: sem `NEXT_PUBLIC_SITE_URL`, o `og:url` sai como
   localhost. Não causa o 500 diretamente, mas indica que o ambiente da Vercel não tem
   todas as variáveis esperadas.

## Correção recomendada (NÃO aplicada)

- `app/auth/norte/start/route.ts`: envolver a criação do state token e a montagem da URL
  em `try/catch`; em erro de configuração, `NextResponse.redirect(new URL("/entrar?norte=indisponivel", request.url))`
  (aviso já existe em `app/(auth)/entrar/page.tsx:20-21`). `console.error` curto e sem
  valores. Manter fail-closed.
- `app/auth/norte/callback/route.ts:20-22`: `verifyStateToken(...)` roda **antes** de
  `fail()` existir e tem o mesmo risco de 500 com `SESSION_SECRET` ausente; recomendo
  mover para depois do `fail` ou envolver em try/catch que redirecione para
  `/entrar?norte=indisponivel`.
- Lado IdP (`D:\projects\NorteEco\nortesoftware`, `/api/sso/token`): **não avaliado** nesta
  passada (trabalho interrompido); nada foi editado lá.
- Teste: `tests/unit/talha-sso.test.ts` já cobre os tokens; falta um teste do route handler
  importando `GET` com um `NextRequest` e `SESSION_SECRET` removido. `npm run verify` não
  foi executado nesta passada.

## Recomendações para o deploy (Vercel)

- Definir `SESSION_SECRET` (ex.: `openssl rand -hex 32`) em Production/Preview.
- Definir `NEXT_PUBLIC_SITE_URL=https://talha-theta.vercel.app` (ou domínio final).
- Conferir `NORTE_SSO_ISSUER` (URL absoluta com esquema), `NORTE_SSO_REDIRECT_URI`
  (`https://<domínio>/auth/norte/callback`) e `NORTE_SSO_CLIENT_ID/SECRET/PUBLIC_KEY`.
- Redeploy após ajustar as variáveis.
