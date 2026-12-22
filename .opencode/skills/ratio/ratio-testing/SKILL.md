---
name: ratio-testing
description: Use when writing or running tests in a Ratio project - the testing stack and strategy across the ecosystem (vitest unit, Playwright E2E, SSO and tenant-isolation coverage) and the commands used to verify.
---

# Ratio Testing

## Stack

- **Unit/integration**: Vitest (orcabase: `npm run verify` runs lint + typecheck + vitest + build; ~96 tests in 7 files).
- **E2E**: Playwright (nortesoftware: Chromium + WebKit; destructive suites gated by `E2E_ALLOW_DESTRUCTIVE=1`).
- TypeScript strict everywhere; Zod schemas double as test fixtures.

## What must be tested

- **Auth/SSO**: start ↔ callback state validation (tamper, expiry, replay), code exchange failures, JWT validation (bad signature/iss/aud/exp), local-account email conflict path (`?norte=conta-local`).
- **Tenant isolation**: user/org A cannot read or mutate B's records (expect 404).
- **RLS policies**: at least one negative test per new table.
- **Money**: cents arithmetic, totals, rounding at display.
- **Public links**: expired/revoked share token rejected; only hash stored.
- **Privacy**: account deletion removes personal rows and avatar, archives legal proof.
- **Rate limits**: the limited endpoint rejects after the quota.

## Rules

- Test behavior at seams (actions/routes/repos), not implementation details.
- Prefer real temp storage over mocks for repositories; mock only external services (AI provider, email).
- Never use real customer data; generate synthetic fixtures.
- Destructive E2E only against disposable envs and only with the explicit flag.
- A fix isn't done until there's a regression test and the suite output was seen green.
- Keep tests fast; slow suites get split, not ignored.

## Commands

- orcabase: `npm run verify`
- nortesoftware: `npm run lint`, `npm run typecheck`, `npm run build`, Playwright via its config (check `AGENTS.md` for current script names).
