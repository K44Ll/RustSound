---
name: ratio-auth
description: Use when touching authentication, sessions, SSO, cookies, JWTs or account flows in the Ratio ecosystem - Norte Conta is the identity provider for every product, and this skill records how the SSO handshake, sessions and identity binding actually work.
---

# Ratio Auth

## Norte Conta is the IdP

Every product authenticates users through **Norte Conta** (the `nortesoftware` app). Supabase Auth is the base identity store in `nortesoftware`; products never create identities of their own for Ratio users.

## SSO handshake (Authorization Code + PKCE S256)

1. Product's `/entrar` shows "Entrar com conta Ratio".
2. `GET /auth/norte/start` on the product generates `state` (32 bytes) and a PKCE `code_verifier`, stores them in an HMAC-signed httpOnly cookie (`norte-sso-state`, Path=/auth/norte, ~10 min), then redirects to the IdP consent page.
3. IdP: `GET /conta/sso/authorize` (user must be logged in to Norte Conta; shows consent) → issues an **opaque, single-use authorization code valid 60 s**. Only its SHA-256 is persisted (table `sso_codes`, security-definer RPCs).
4. IdP redirects back with `code` + `state`; the product callback validates `state` in constant time.
5. Product exchanges the code at `POST /api/sso/token` with `client_secret` + `code_verifier`; the IdP returns a short-lived **EdDSA JWT (~5 min)** with `sub = auth.users.id`, `aud`, `iss`, `exp`, `iat`, `jti`.
6. Product validates the JWT with the public key, then creates its own session cookie (HMAC, ~7 days).

## Identity binding rules

- Link accounts by `ExternalIdentity { provider: "norte", subject: auth.users.id }` - **never by email**.
- If an email already exists as a local account, do not merge silently: send the user back to `/entrar?norte=conta-local`.
- A product's session is its own; the Ratio JWT is never used as the product session.

## Configuration (names only - never log or commit values)

- IdP (`nortesoftware`): `NORTE_SSO_PRIVATE_KEY`, `NORTE_SSO_KID`, `SSO_ORCABASE_*` (client id/secret/redirect).
- Both sides: `NORTE_SSO_ISSUER`, `NORTE_SSO_CLIENT_ID`, `NORTE_SSO_CLIENT_SECRET`, `NORTE_SSO_REDIRECT_URI`, `NORTE_SSO_PUBLIC_KEY`, `SESSION_SECRET`.
- Without the `NORTE_SSO_*` variables the SSO button must stay disabled; without `SESSION_SECRET` in production, fail closed.
- Local dev: Ratio on :3000, product on :3001; redirect `http://localhost:3001/auth/norte/callback`.
- Vercel: each deployment needs its own values; `NORTE_SSO_REDIRECT_URI` must match the deployed URL exactly, and PEM keys pasted into dashboards often contain literal `\n` - check newline handling.

## Rules

- Compare `state`/tokens in constant time; never put secrets in query strings or client bundles.
- Codes are single-use and short-lived; consume only after validating the client and PKCE.
- Rotate keys per environment; never reuse production keys locally.
- Keep cookies httpOnly, SameSite=Lax, Secure in production, scoped to the narrowest path.
