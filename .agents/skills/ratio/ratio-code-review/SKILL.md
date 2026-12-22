---
name: ratio-code-review
description: Use when reviewing a diff, PR or change in the Ratio ecosystem - the review checklist specific to Ratio products (tenant isolation, auth, RLS, secrets, money, copy, tests) on top of normal code review.
---

# Ratio Code Review

Review in two axes: **standards** (does the code follow the repo's patterns?) and **spec** (does it do what was asked?). Read the app's `AGENTS.md` and surrounding code first.

## Checklist

### Correctness & domain
- Money as integer cents; rounding only at display.
- Status transitions (draft/sent/accepted/rejected/expired/archived) validated server-side.
- Human numbers (ORC-AAAA-NNNN) treated as presentation, not identity.

### Authorization & tenancy
- Every new query is scoped by org/user; no raw id from the client without ownership check.
- Cross-tenant access returns 404.
- New tables: RLS enabled + policies + tests that prove them.
- Security-definer functions re-check ownership and pin `search_path`.
- Server actions follow `requireUser → membership → can(role) → Zod → repo(orgId)`.

### Auth & sessions
- Cookies httpOnly/SameSite/Secure/Path correct; MACs compared in constant time.
- No JWT used as a long-lived session; no secret in the client.
- SSO changes: state/PKCE/code single-use behavior preserved (see `ratio-auth`).

### Privacy (LGPD)
- No personal data in logs/errors; deletion/export paths updated; retention decided (see `ratio-lgpd`).

### Product & UI
- pt-BR copy, editorial tone; error messages keep the user's input.
- Works in all themes; accessible labels/focus.
- Public proposal pages: no internal data leaked through share links.

### Engineering
- Zod at boundaries; typed errors; no `any` smuggled in.
- Tests cover the risky path (auth, tenancy, money); `npm run verify` green.
- No dead code, no secrets, no `.env` content, no debug leftovers.

## Output

Group findings by severity (blocker / should-fix / nit), each with file:line, why it matters and a concrete suggestion. State clearly what you could not verify.
