---
name: ratio-sso-troubleshooting
description: Use when a Norte Conta (Ratio SSO) login fails in a Ratio product - HTTP 500 with an empty body on /auth/norte/start or the callback, redirects to /entrar?norte=erro|expirado|indisponivel|conta-local, invalid_client or invalid_grant from the IdP, a rejected redirect URI, an invalid JWT, a session cookie that does not persist, or a missing SESSION_SECRET / NORTE_SSO_* env var on a Vercel deployment. Complements ratio-auth, which explains the handshake itself.
---

# Norte Conta SSO troubleshooting

Companion to `ratio-auth` (handshake, identity binding, config names). This
skill is the incident playbook: symptom -> cause -> where to confirm. Full
investigations live in the repo at `.opencode/_research/sso-deploy-500.md`
(deploy checklist) and `sso-500-repro.md` (local reproduction).

Reference deployments: IdP `https://ratio-pearl.vercel.app` (nortesoftware),
product `https://talha-theta.vercel.app` (orcabase/Talha). Older docs may cite
`nortesoftware.vercel.app` / `orcabase-pearl.vercel.app`: those are the old
domains.

## Fast triage

1. `curl -I https://<product>/auth/norte/start` (no redirect following).
   - `500` with empty body -> almost always `SESSION_SECRET` missing in
     production (fail-closed throw), or a malformed `NORTE_SSO_ISSUER`
     (`new URL(...)` throws).
   - `307` to `<issuer>/conta/sso/authorize?...` + `Set-Cookie:
     norte-sso-state=...` -> start is healthy, look at the callback.
2. Read the redirect reason: `/entrar?norte=<reason>`.
3. Compare env values between the two Vercel projects before touching code.

## Symptom -> cause

| Symptom | Probable cause | Where to confirm |
| --- | --- | --- |
| `500` empty body on start | `SESSION_SECRET` absent in production while signing the state cookie (`session-token.ts` -> `signState` -> `createStateToken`); or `NORTE_SSO_ISSUER` without scheme -> `TypeError [ERR_INVALID_URL]` | Vercel function log; deployment env |
| `500` empty body on callback | `verifyStateToken` runs before any `try/catch` and hits the same missing `SESSION_SECRET` | callback route |
| Button "Entrar com conta Ratio" disabled | `isNorteSsoConfigured` false: missing one of `NORTE_SSO_ISSUER`, `CLIENT_ID`, `CLIENT_SECRET`, `REDIRECT_URI`, `PUBLIC_KEY` at server runtime | deployment env (is it only in Preview?) |
| `?norte=indisponivel` | same missing set, from start or callback | env |
| `?norte=expirado` | state cookie missing/invalid/expired: different `SESSION_SECRET` between start and callback, different host, path != `/auth/norte`, > 10 min, other browser | DevTools cookie; deployment secret |
| `?norte=erro` | token exchange not ok, no `token`, JWT rejected (signature/iss/aud/exp/iat/sub/jti), or session/store write failed | Vercel log `norte-sso: falha na troca ou validacao do token` |
| `?norte=conta-local` | JWT email already exists as a local account; no silent merge by design | sign in once with the local password to link |
| IdP `/api/sso/token` -> `invalid_client` (401) | unknown `client_id` or `client_secret` mismatch (only the SHA-256 lives in memory) | client pair in both projects |
| IdP `/api/sso/token` -> `invalid_client` (503) | IdP SSO incomplete: missing issuer, keys, or no `SSO_ORCABASE_*` client | Ratio project env |
| IdP -> `invalid_grant` (400) | code unknown/expired (>60 s)/reused, client_id or redirect_uri differs from authorize, PKCE verifier mismatch | redo the flow once; compare redirect URIs |
| Consent screen says "Este pedido de acesso nao e valido." | `redirect_uri` not EXACTLY equal to the single registered value, unknown client, `response_type` != code, empty `state`, `code_challenge_method` != S256 | literal string comparison |
| Invalid JWT | product public key != IdP private key, `iss` differs, `aud` != client id, expired/clock skew, `sub` not UUID, short `jti` | product logs; decode JWT without printing secrets |
| Session cookie not persisted | `SESSION_SECRET` missing/changing, `Secure` without HTTPS, no `ORCABASE_SUPABASE_URL/KEY` on Vercel (read-only disk), wrong Supabase key, missing migration, host-only cookie | DevTools cookies; logs; store table |

## Golden rules

- Issuer: no trailing slash, identical in both projects (`http` vs `https`,
  host, case and path all count).
- Redirect URI: exact equality (scheme, host, path, case), no wildcard, same
  string on both sides.
- PEM keys: paste the whole key with header/footer, no quotes; literal `\n` is
  accepted by `normalizePem`.
- Values pair across projects: issuer, client id, secret, redirect, public key.
- `SESSION_SECRET` must be stable across the deployments that serve start and
  callback; changing it logs everyone out (`?norte=expirado`).
- One redirect URI per client/environment: preview deployments have their own
  host and env, and do not share cookies with production.

## Deploy checklist (new domains)

Precondition: generate once an Ed25519 key pair and a `SESSION_SECRET`, store
them outside the repository.

1. Product (Vercel, Production): `SESSION_SECRET`
   (`openssl rand -hex 32`), `NEXT_PUBLIC_SITE_URL`, `NORTE_SSO_ISSUER`,
   `NORTE_SSO_CLIENT_ID/SECRET`, `NORTE_SSO_REDIRECT_URI`,
   `NORTE_SSO_PUBLIC_KEY`, and `ORCABASE_SUPABASE_URL/KEY` when persistence is
   on (migration applied).
2. IdP (Vercel, Production): `NORTE_SSO_ISSUER`, `NORTE_SSO_PRIVATE_KEY`,
   `NORTE_SSO_PUBLIC_KEY`, `NORTE_SSO_KID`, `SSO_ORCABASE_CLIENT_ID/SECRET`,
   `SSO_ORCABASE_REDIRECT_URI`.
3. Redeploy BOTH projects; new env values never enter an existing deployment,
   and `NEXT_PUBLIC_*` only changes with a new build.
4. Verify start -> `307` with `Set-Cookie`, never `500`.
5. Verify authorize -> consent screen, not the invalid-request screen.
6. Verify callback -> back to the app with a session cookie; otherwise read the
   `?norte=` reason and the log.
7. Verify metadata (`og:url`) uses the real domain.
8. Repeat on the exact domain users use.

## Local reproduction

`npm run build`, then `node node_modules/next/dist/bin/next start -p 3211`
with `NODE_ENV=production`, and `curl "http://localhost:3211/auth/norte/start"`.
Without `SESSION_SECRET` the result is `500`; with it, `307`. This isolates
config problems from IdP problems.

## Hardening (recommended, not applied in the original investigation)

- Wrap state-token creation and URL building in `try/catch` in the start route;
  on configuration errors redirect to `/entrar?norte=indisponivel` with a short
  `console.error` (no values) and keep fail-closed.
- Move `verifyStateToken` after the `fail()` helper in the callback, or wrap it.
- Add a route-handler test that imports `GET` with `SESSION_SECRET` removed.

## Do not change casually

Identifiers that require a coordinated migration: `NORTE_SSO_*` /
`SSO_ORCABASE_*` / `ORCABASE_SUPABASE_*` names, `orcabase-session` and
`norte-sso-state` cookies, `/auth/norte/*` routes, `provider: "norte"` in the
store, client id `orcabase`, tables `sso_codes` and `orcabase_store`. Changing
one side breaks SSO and existing sessions.
