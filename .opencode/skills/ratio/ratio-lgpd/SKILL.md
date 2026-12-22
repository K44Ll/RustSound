---
name: ratio-lgpd
description: Use when handling personal data in Ratio products - signup consent, privacy policies, retention, deletion, export or audit logs - and you need the LGPD-minded rules the ecosystem follows.
---

# Ratio LGPD

Brazilian data protection (Lei 13.709/2018 - LGPD) applied to the Ratio ecosystem. Norte Conta is the account infrastructure, so most personal-data decisions belong there.

## Principles

- **Minimize**: collect only what a feature needs. No "just in case" fields.
- **Purpose & consent**: record consent per purpose (`consent_log`, `consent_purposes`) and Terms acceptance (`tos_acceptance`, `legal_documents`). The `norte-tos` marker window is ~7 days and the acceptance date is caller-supplied within that window - treat it as a known residual risk.
- **Retention & deletion**: data is kept only as long as needed. `delete_account()` archives legal proof and removes `auth.users`; `purge_access_logs()` and `purge_retention_archive()` clean old records (currently not scheduled - mention it if relevant).
- **Transparency**: `/conta/privacidade` and `/conta/exportar` exist; privacy policy and terms are published but still under legal review.
- **Security**: see the `ratio-security` skill. Access logs are personal data too.

## Practical rules

- Never log credentials, tokens, full emails or document contents; log event names and ids.
- Data hosted in Supabase (`gdgjpzemzvbuhmfpnmqz`, region us-east-1) is outside Brazil: international transfer disclosure is needed (DPA/SCC pending).
- Public proposal links in orcabase are personal-data surfaces: share tokens are hashed at rest, expire (max 30 days) and must be revocable.
- Avatar storage: public bucket, folder per `auth.uid()`; delete the avatar on account deletion.
- When adding a table/feature: decide purpose, legal basis, retention, who can access, export and deletion path - and write it in the migration/PR notes.
- Do not paste real customer data into tests or prompts; use synthetic data.
- Controllers/operators: Ratio is still deciding controller/operator roles per product - do not assume; flag it.
- Privacy channels: none published yet - do not invent addresses or mailboxes.

## Checklist for new personal data

1. Why do we need it, and for how long?
2. Where is it stored, and who can read it?
3. Can the user see, export and delete it?
4. Is it encrypted in transit (TLS) and protected at rest by RLS?
5. Does the privacy policy cover it?
