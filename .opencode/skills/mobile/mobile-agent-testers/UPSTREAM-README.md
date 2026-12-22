# mobile-agent-testers

AI testers that use your mobile app like real users: one agent per phone
(Android emulator or iOS Simulator), each with a persona, running in parallel
on GitHub Actions. They report broken flows, translation, layout and
accessibility bugs.

**Upstream:** https://github.com/pierridotite/mobile-agent-testers
(MIT, © Pierre Raffalli) - template repository, docs, personas and the GitHub
Actions workflow live there.

## What was ported

The upstream repository ships a Claude Code plugin with two copies of the same
skill (`skills/mobile-agent-testers/SKILL.md` and
`plugins/mobile-agent-testers/skills/setup/SKILL.md`). Here they are merged
into one opencode skill.

Adaptations for opencode:

- Claude Code plugin/marketplace metadata (`.claude-plugin/`) is dropped;
  opencode discovers skills from `.opencode/skills/` (project) or
  `~/.config/opencode/skills/` (global).
- Wording that assumed the local agent is Claude Code was neutralised; the
  runner side (the per-phone agent CLI in the template workflow) is unchanged
  and still comes from the template repo.
- The rest of the instructions (rules, workflow inputs, personas, brief,
  run/collect/triage) are kept as upstream.

## Quick start (upstream)

```sh
gh repo create my-testers --public --template pierridotite/mobile-agent-testers --clone
cd my-testers && ./setup.sh           # key pair + secrets + model token (Windows: .\setup.ps1)
gh workflow run agent-testers.yml     # demo: 2 Android + 2 iOS testers, ~20 min
bash scripts/collect.sh <run id>      # decrypts reports, writes runs/<id>/SUMMARY.md
```
