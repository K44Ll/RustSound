---
name: ratio-api-contracts
description: Use when adding or changing server actions, route handlers, RPCs or shared APIs in Ratio products - the contract conventions that keep Norte Conta and its products interoperable.
---

# Ratio API Contracts

## Shape of a server endpoint

1. **Authenticate**: Supabase session (Norte Conta), product session cookie, or HMAC marker - never trust the body.
2. **Authorize**: membership/role (`can(role)`), org scope. Cross-tenant → 404.
3. **Validate**: Zod schema at the boundary; reject unknown shapes; money in integer cents; dates ISO-8601.
4. **Execute**: repository/function with `OrgScope` (or equivalent) as first argument; never raw string-concatenated SQL.
5. **Respond**: typed result or `{ error: string }` with a stable code; no stack traces or secrets in errors.

## Conventions

- Money: integer cents everywhere; format only at the edge.
- IDs: opaque; sequential human numbers (e.g. `ORC-AAAA-NNNN`) are presentation, not security.
- Pagination/filters: explicit query params, validated like any input.
- Public links: tokens are 32 random bytes, base64url in the URL, only SHA-256 stored, expiry ≤ 30 days, revocable.
- Rate limits on costly endpoints (chat: 20 msg / 10 min per user).
- SSO endpoints: `/conta/sso/authorize`, `POST /api/sso/token` - opaque code, PKCE verifier, client secret, constant-time checks.
- Every route that mutates data is server-side; client components only call actions/routes.

## Error codes

- `400` invalid input · `401` no session · `403` authenticated but forbidden · `404` not found *or* not yours · `429` rate limited · `500` unexpected (log server-side).

## Compatibility

Changing a contract? Check every consumer first (products share Norte Conta). Prefer additive changes; document breaking ones in the product's `docs/` and `AGENTS.md`.
