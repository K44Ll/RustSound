---
name: ratio-security
description: Use when reviewing or writing code that handles auth, sessions, tenants, RLS, secrets or user data in the Ratio ecosystem - the security posture and non-negotiable rules for Ratio products.
---

# Ratio Security

## Baseline

- **Supabase RLS everywhere**: every table holding user/tenant data has Row Level Security enabled with explicit policies. Service-role keys are server-only and never reach the client.
- **Tenant isolation is authorization, not filtering**: cross-tenant access must be impossible at the query *and* the permission layer. In orcabase the pipeline is `requireUser → membership → can(role) → Zod → repo(orgId)`; data from another org returns **404**, not 403.
- **Defense in depth**: validate input at the boundary (Zod), authorize in the server action/route, scope in the repository. Do not rely on UI hiding.

## Secrets

- Never read, print or commit `.env*` values; document variable *names* only.
- Server-only secrets (`SUPABASE_SERVICE_ROLE_KEY`, `NORTE_SSO_PRIVATE_KEY`, `SESSION_SECRET`, API keys like the chat provider) must never be imported into client components.
- Do not trust caller-supplied IP/user-agent in audit logging when the service role is unavailable - record what is verifiable and say so.

## Sessions and tokens

- HMAC-signed cookies (`norte-recovery` ~20 min, `norte-tos` ~7 days, `norte-sso-state` ~10 min, product session ~7 days) - httpOnly, SameSite=Lax, Secure in production, narrow Path.
- Constant-time comparison for MACs and `state`.
- SSO codes: opaque, single-use, ~60 s, stored hashed (SHA-256). JWTs: EdDSA, ~5 min, validated fully (iss/aud/exp/signature).

## Data access

- Security-definer RPCs must pin `search_path` and re-check ownership inside the function.
- Storage: policies scoped by folder = `auth.uid()` (e.g. `avatars` bucket, 2 MB, PNG/JPEG/WebP).
- Rate-limit expensive endpoints (the Ratio chat API allows 20 messages / 10 min per user).
- Log events, not personal payloads; redact emails/tokens in errors.

## Review checklist

1. Does every new table have RLS + policies + tests?
2. Can another org/user reach this data by changing an id?
3. Are secrets server-only? Any `NEXT_PUBLIC_` leak?
4. Are inputs validated before use?
5. Are cookies/tokens short-lived, signed and constant-time checked?
6. Does an error message leak existence of other tenants' data?
