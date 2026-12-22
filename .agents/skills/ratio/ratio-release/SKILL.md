---
name: ratio-release
description: Use when preparing a release, deploy or merge in a Ratio project - the verification gates, environment variable checks and deployment discipline for the ecosystem.
---

# Ratio Release

## Before anything ships

1. **Verify**: run the project's own gates - in `orcabase` `npm run verify` (lint, typecheck, vitest, build); in `nortesoftware` lint, typecheck, build (30 routes) and Playwright E2E when touched.
2. **Tests**: never claim success without seeing the output. E2E destructive tests only with the explicit flag (`E2E_ALLOW_DESTRUCTIVE=1`) and only against disposable data.
3. **Migrations**: Supabase migrations are applied deliberately (remote project `gdgjpzemzvbuhmfpnmqz` for Ratio). Never run destructive SQL casually; check RLS/policies for new tables.
4. **Env**: every new variable documented in `.env.example` by name; set in Vercel per environment. Confirm SSO redirect URIs match the deployed origin exactly.
5. **Secrets**: never in the repo, never in logs, never in client bundles. If a secret leaked, rotate it before release.

## Git discipline

- Repos: `K44Ll/nortesoftware` and `K44Ll/orcabase`, branch `main`.
- Small, scoped commits; run the gates before committing; never force-push shared branches.
- Push only when the user asked for it.

## Deploy checklist (Vercel)

- Build passes locally with the production env shape.
- Env vars present in the target environment (preview vs production).
- Redirect URIs and issuer URLs point to the right deployment.
- After deploy: smoke-test `/` and the auth flow; check function logs for errors.
- Rollback: Vercel keeps previous deployments - prefer rollback over hotfixing blindly.

## Support channels

No privacy or security contact address is published yet (the company has no mailboxes). Do not invent addresses - point users to the product's own privacy page instead.
