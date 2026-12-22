---
name: ratio-product-integration
description: Use when creating a new Ratio product or connecting an existing app to Norte Conta - the checklist for SSO client config, product catalog, env vars, tenant isolation and deployment in the Ratio ecosystem.
---

# Ratio Product Integration

## New product checklist

1. **Catalog**: register the product in `nortesoftware/lib/products.ts` (number, name, status, route/domain). Products 02-04 are reserved placeholders (noindex) until they exist.
2. **Identity**: integrate Norte Conta via OIDC SSO (see `ratio-auth`): `/auth/norte/start` + `/auth/norte/callback`, PKCE S256, state cookie, own session cookie. Bind `ExternalIdentity { provider: "norte", subject }` - never by email.
3. **Authorization**: implement your own membership/roles. Identity is shared; permissions are per product.
4. **Tenancy**: every record carries an org scope; repositories take `OrgScope` first; cross-org = 404.
5. **Env vars** (names): `NORTE_SSO_ISSUER`, `NORTE_SSO_CLIENT_ID`, `NORTE_SSO_CLIENT_SECRET`, `NORTE_SSO_REDIRECT_URI`, `NORTE_SSO_PUBLIC_KEY`, `SESSION_SECRET`. Register the client/redirect on the IdP side (`SSO_<PRODUCT>_*`). Keep `.env.example` updated with names + comments, never values.
6. **Docs**: product `AGENTS.md` + `docs/` with architecture, SSO integration and QA notes. If the project keeps an Obsidian vault, register the product note there.
7. **Deploy**: Vercel project, exact redirect URI per environment, secrets in the dashboard (watch literal `\n` in PEM keys).
8. **Branding**: reuse Ratio tokens (`ratio-design-system`); the product may add its own themes but keeps the visual DNA.

## Rules

- One product = one deployable app; do not add identity tables to products.
- Do not couple products directly; they talk through Norte Conta or versioned APIs.
- Local dev: Ratio `:3000`, product `:3001`.
- If SSO is not configured, the button must be disabled (no fake login).
- Keep Supabase migrations in the owning project; document shared contracts.
