---
name: ratio-architecture
description: Use when working on any Ratio product or when someone asks how the Ratio ecosystem fits together - explains the identity-first architecture (Norte Conta as the shared identity provider), which project owns what, and where the canonical sources live.
---

# Ratio Architecture

## The shape of the ecosystem

Ratio is a Brazilian SaaS company that builds independent products on one shared identity layer: **Norte Conta**.

- **Norte Conta** is the account and identity infrastructure: sign up, login, recovery, profile, security, privacy, data export and SSO. It lives in the `nortesoftware` project and is the only place that owns user identity.
- **Products** (Talha is the first) are separate Next.js apps that integrate with Norte Conta through OIDC SSO and keep their own tenant data and authorization.
- Products may share authentication, patterns and services, but every product must keep its own authorization checks and tenant isolation. Sharing identity is not sharing data.

## Where things live (workspace D:\projects\NorteEco)

| Project | Role | Key facts |
|---|---|---|
| `nortesoftware\` | Institutional site + Norte Conta | Next.js App Router; account routes under `/conta/*` (painel, perfil, seguranca, privacidade, exportar) plus `/entrar`, `/criar-conta`, `/recuperar-senha`, `/redefinir-senha`; Supabase project `gdgjpzemzvbuhmfpnmqz` (us-east-1); knowledge vault in `.vault\NorteSoftware\` |
| `orcabase\` | First product: budgets/proposal SaaS | Next.js; local docs in `docs\` (`PLANO.md`, `SSO-NORTE-CONTA.md`, `planejamento\`, `QA\`) |

- Each app has its own `AGENTS.md`. Read it before changing that app.
- Product catalog source of truth: `lib/products.ts` in `nortesoftware`.
- Repos: GitHub `K44Ll/nortesoftware` and `K44Ll/orcabase` (main). Deploys: Vercel (`nortesoftware.vercel.app`, `orcabase-pearl.vercel.app`). Planned canonical domain: `nortesoftware.com.br` / `conta.nortesoftware.com.br`.

## Stack snapshot

Next.js 16 (App Router, Turbopack, Cache Components), React 19, TypeScript strict, Tailwind 4, Zod 4, Supabase Auth/Postgres/Storage via `@supabase/ssr`, Prisma 7 used only as a schema mirror, Playwright for E2E. `proxy.ts` replaces `middleware.ts`.

## Rules

- Never move identity data into a product. Sessions, account data and credentials belong to Norte Conta.
- Never let one product read another product's data. Each product scopes data by organization/tenant.
- Prefer existing patterns over new abstractions; check how sibling routes/features are built first.
- When docs and code disagree, the code and `AGENTS.md` win - vault notes are dated snapshots.
- Speak pt-BR with the user; product copy is editorial and restrained ("Software com direção.").
