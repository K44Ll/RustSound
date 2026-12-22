---
name: digital-twin
description: "Use when testing or verifying external APIs, webhooks, OAuth, billing, email, multi-service workers without live keys or mocks. Use for: digital twin."
---

> **OpenCode note (advisory):** Adapted from gstack. In OpenCode, gstack hooks do not run, so this skill's gates are advisory checklists, not enforcement. This copy is installed locally at `.opencode/skills/engineering/digital-twin`; it does not use the Claude marketplace or the gstack installer. Where the skill calls helper binaries or reads runtime files under `~/.claude/skills/gstack`, treat them as unavailable: do the step manually with the tools you have, or skip it and say so. Cross-references to other `/gstack-*` skills (for example `/gstack-ship`) are not installed here; use the project's own workflow instead. `ExitPlanMode` has no OpenCode equivalent: when the skill says to call it, tell the user the plan is ready and wait. Where the skill mentions `CLAUDE.md`, read `AGENTS.md` instead.
> The `gstack-e2e-receipt` helper is not available here: run the twin suite directly and report its exit status and a short summary instead of a gstack receipt.

# /digital-twin — Contract-Backed Headless E2E & Local Service Fakes

Build deterministic headless E2E tests for external APIs, webhooks, OAuth, billing, email, queues, and workers using contract-checked local HTTP fakes ("digital twins") and observed receipts.

**Required Completion Gate (Non-Optional):** Do NOT claim a digital-twin E2E task complete until you have run the twin suite and confirmed: at least one twin covers every claimed service, at least one scenario ran with 0 failures, and 0 contract violations. Report the command, its exit status, and a short summary. Never treat an advisory exit 0 as a pass when the runner reports failures; on an uncommitted tree, report `inconclusive reason=E2E_TREE_DIRTY` as provisional until committed. (The original gstack receipt helper is not available here, so there is no `E2E_RECEIPT:` line to quote.)

## 1. Boundaries (What Stays Mandatory)

Use twins for **external-API, webhook, worker, and CLI boundaries** — never to replace unit tests or review:

- **Keep fast unit/invariant/security tests:** parsers, auth/privacy, path confinement, Unicode, concurrency, state machines, storage.
- **Assert observable external outcomes:** at-most-once debits, zero unauthorized sends, HMAC verification, retry idempotency.
- **Reject internal mock choreography:** never assert private helpers, call order, or debug logs.
- **Keep `/review` and thin live smoke:** E2E receipts supplement both and waive neither.

## 2. Boundary Support Matrix

| Surface | Local Digital Twin Coverage | Still Needs Sandbox / Browser Check |
|---|---|---|
| REST/GraphQL wire requests & headers | Strong (status, auth, form/JSON, schema) | Upstream schema drift, live quotas |
| Signed webhooks, replay & idempotency | Strong (HMAC, duplicates, reordering) | Production TLS, live retry timing |
| Rate limits (`429`), `Retry-After`, retries | Strong (fault injection & backoff) | Real provider rate-limit tiers |
| Hosted OAuth UI, 3DS, redirects, TLS, fraud | Not covered (declare in `no_claim`) | Thin sandbox, browser, or live smoke |

## 3. Tool-Selection Router (Buy Before Build)

1. **Tier 1 — Official simulator:** `stripe-mock`, Stripe CLI (`trigger`/`listen`), Supabase/Firebase/LocalStack.
2. **Tier 2 — Spec-driven proxy:** Prism, WireMock, Microcks, or Pact with a pinned spec under `tests/contracts/<service>/`.
3. **Tier 3 — Synthetic cassettes:** MSW, Polly.js, or vcrpy for read-heavy APIs; synthetic keys only (refuse `sk_live_*`) with allowlist PII projection.
4. **Tier 4 — Lightweight local HTTP twin:** Minimal local server for stateful, HMAC webhook, or fault-injection gaps.

Read on demand (do not preload both):
- Provider recipes, RFC 9457, `$GSTACK_E2E_OBS_DIR` NDJSON schema: `.opencode/skills/engineering/digital-twin/references/tool-recipes.md`
- Offline `$ref` bundling, PII projection, `no_claim`, parity refresh: `.opencode/skills/engineering/digital-twin/references/contract-honesty.md`

## 4. Mandatory Twin Engineering & Safety Rules

1. **Loopback-only `BASE_URL` (fail closed):** Wire twins via `BASE_URL` env vars or injected transport; fail closed unless plain `http://` loopback (`127.0.0.1`, `localhost`, `[::1]`, no credentials).
2. **Ephemeral `127.0.0.1:0` port & response-time clock:** Bind `127.0.0.1:0`, print `TWIN_READY service=<s> url=<u>`, set an idle-exit timer, and compute `Retry-After` HTTP-date **at response time** (`new Date(Date.now() + deltaMs).toUTCString()`).
3. **Strict contracts & RFC 9457:** Validate against `tests/contracts/<service>/`; return `422` (schema) or `501` (unknown route) as `application/problem+json` (`type`, `title`, `status`, `detail`, `pointer`, `fix`).
4. **Outbound isolation:** Synthetic credentials (`sk_test_*`, refuse `sk_live_*`) and runner-scoped outbound isolation.
5. **Observed telemetry (`$GSTACK_E2E_OBS_DIR`):** Append NDJSON to `<service>.ndjson` / `scenarios.ndjson`: `twin_meta` (loopback `base_url`, `strict_contract_validation: true`, repo-relative `contract_manifest` with `sha256: ""`), `twin_request` (`requests_observed >= 1`, else `E2E_TWIN_UNUSED`), `twin_violation`/`twin_unmatched`, `scenario` (`id`, `status`), and `run_meta` (non-empty `no_claim`, `live_smoke`). Schema: `references/tool-recipes.md`.

## 5. Required Verification — Run `gstack-e2e-receipt` Before Finishing

Run `gstack-e2e-receipt run` **without `.gstack/e2e.json`** via `-- <test-cmd>` (replace `bun test tests/e2e/` with `pytest`, `npm test`, `go test`, etc.). Without config, `required_twins` and `expected_scenarios` are empty, so confirm the receipt lists every claimed service (`twins>=1`) and scenario. Use `--advisory` only while iterating uncommitted; on a clean committed tree, omit it, capture `RECEIPT_PATH`, and run `verify` + `summarize`:

```bash
OUT=$(~/.claude/skills/gstack/bin/gstack-e2e-receipt run --suite e2e-twins -- bun test tests/e2e/) || { printf '%s\n' "$OUT"; exit 1; } # add --advisory if uncommitted
printf '%s\n' "$OUT"
RECEIPT_PATH=$(printf '%s\n' "$OUT" | sed -n 's/^RECEIPT_PATH: //p')
~/.claude/skills/gstack/bin/gstack-e2e-receipt verify "$RECEIPT_PATH" --head HEAD
~/.claude/skills/gstack/bin/gstack-e2e-receipt summarize "$RECEIPT_PATH" --head HEAD
```

To opt into `/gstack-ship` verification, commit `.gstack/e2e.json`: `{"schema_version":1,"enforce":"advisory","suites":{"e2e-twins":{"argv":[...],"required_twins":[...]}}}` (or `enforce: "fail-closed"` with `.gstack/pregate.json` `ship_lanes_from`). Track `contract_parity` separately from `live_smoke`; `self-reported` imports never pass. Optional offline check: `~/.claude/skills/gstack/bin/gstack-e2e-receipt demo`.
