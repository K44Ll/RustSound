# Trail of Bits Skills — instalação curada no OpenCode

| Campo | Valor |
|---|---|
| Origem | [trailofbits/skills](https://github.com/trailofbits/skills) |
| Commit | `c8b882174a4a67ef0ff56ea9eb1f02fd62e764e5` (2026-12-10) |
| Licença | **CC BY-SA 4.0** (texto integral em `LICENSE`) |
| Clone usado | `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\trailofbits-skills` (sem rede) |
| Destino | `D:\projects\NorteEco\.opencode\skills` |
| Selecionadas | **18** de 98 |
| Relatório de pesquisa | `D:\projects\NorteEco\.opencode\_research\trailofbits-skills.md` |

## Critério de seleção

Prioridade para revisão de segurança de código, análise estática (SARIF/CodeQL/Semgrep), auth/sessão/JWT/OAuth, segredos, SQL injection/RLS, supply chain, threat modeling, criptografia e auditoria de APIs. Foram evitadas as skills cujo valor depende de `Workflow` JS, LSP, hooks ou do runtime de plugins do Claude Code. Nenhum script do repositório foi executado.

## Skills selecionadas (18)

| # | Skill | Plugin | Motivo | Adaptações |
|---|---|---|---|---|
| 1 | `differential-review` | differential-review | Revisão de segurança de PR/commit/diff, com blast radius, git blame e cobertura de testes — o caso de uso central do ecossistema. | `allowed-tools` removido; agente `differential-review:adversarial-modeler` substituído por nota para o subagent tool (`general`); bash → nota PowerShell. |
| 2 | `audit-context-building` | audit-context-building | Entender invariantes, premissas e dependências antes de caçar bugs; base para threat modeling. | `Workflow`/`Task` removidos do frontmatter; slash command e agente `function-analyzer` → nota para subagent; workflow JS não copiado. |
| 3 | `sharp-edges` | sharp-edges | APIs perigosas, defaults inseguros, padrões de auth e de APIs cripto (JWT `alg=none`, confusão de algoritmos etc.). | `allowed-tools` removido; seção Agent → nota (execução opcional via subagente `general`). |
| 4 | `fp-check` | fp-check | Verificação sistemática de achados suspeitos, eliminando falsos positivos com evidência. | Hooks → nota advisory; `LSP` → nota para `read`/`grep`/`glob`/`shell`; `TaskCreate*` → `todowrite`; `AskUserQuestion` → `question`; agentes → nota de subagent. |
| 5 | `semgrep-rule-creator` | semgrep-rule-creator | Escrever regras Semgrep customizadas para JWT, RLS, SQLi e segredos. | `WebFetch` → `webfetch`; `{baseDir}` → caminho relativo; bash → nota. |
| 6 | `semgrep` | static-analysis | Execução de SAST com seleção de rulesets e saída SARIF. | `TaskCreate*` → `todowrite`; `AskUserQuestion` → `question`; `{baseDir}` → relativo; comando `/static-analysis:semgrep-scan` → nota. |
| 7 | `codeql` | static-analysis | Dataflow/taint interprocedural e data extensions para SQLi e fluxos de auth. | `TaskCreate*` → `todowrite`; `AskUserQuestion` → `question`; `{baseDir}` → relativo; comando `/static-analysis:codeql-build` → nota; scripts bash → nota. |
| 8 | `sarif-parsing` | static-analysis | Processar, filtrar e deduplicar SARIF de qualquer scanner. | `{baseDir}` → relativo; `jq`/bash → nota. |
| 9 | `variant-analysis` | variant-analysis | Generalizar um bug já achado para a família inteira (SQLi, RLS, auth) usando CodeQL/Semgrep. | Workflow JS não copiado; nota para executar os cinco passos manualmente ou via subagentes. |
| 10 | `supply-chain-risk-auditor` | supply-chain-risk-auditor | Auditoria de dependências npm/PyPI/Go: advisories, upstream abandonado, scripts de install. | `{baseDir}` → relativo; `uv`/bash → nota. |
| 11 | `vulnerability-triage-brocards` | vulnerability-triage-brocards | Triagem de relatos de vulnerabilidade em 7 brocards; prosa pura. | Apenas remoção de metadados de host. |
| 12 | `cvss-scoring` | cvss-scoring | Vetor CVSS v4.0 fundamentado para priorização. | `allowed-tools` multilinha removido; `.calcifier/` (ferramenta interna da ToB) não copiado. |
| 13 | `constant-time-analysis` | constant-time-analysis | Side channels de tempo em código criptográfico. | `ct_analyzer/` copiado para a pasta da skill; `{baseDir}` → relativo; comandos com `--no-project`; loop bash → exemplo PowerShell. |
| 14 | `crypto-protocol-diagram` | trailmark | Diagramas Mermaid de fluxos OIDC/OAuth/handshake a partir de código ou RFC; standalone (não usa o CLI Trailmark). | `WebFetch` → `webfetch`; `rg`/bash → nota. |
| 15 | `open-sourcing` | open-sourcing | Auditoria de segredos, licença, documentação e CI antes de publicar. | `{baseDir}` → relativo; scripts bash → nota. |
| 16 | `agentic-actions-auditor` | agentic-actions-auditor | Segurança de GitHub Actions que chamam agentes de IA (prompt injection em CI/CD). | `{baseDir}` → relativo; `gh api` no PowerShell → nota. |
| 17 | `property-based-testing` | property-based-testing | Testes de propriedades para invariantes de auth, tenant isolation e RLS. | Apenas remoção de metadados de host. |
| 18 | `burpsuite-project-parser` | burpsuite-project-parser | Auditoria de APIs a partir do histórico/site map de projetos Burp. | `{baseDir}` → relativo; requisitos Burp Pro/Java/extensão + Git Bash → nota. |

## Adaptações aplicadas

- **`allowed-tools`** removido do frontmatter (não há equivalente no OpenCode; a restrição não deve ser assumida).
- **`{baseDir}`** convertido em caminho relativo ao arquivo que o referencia (âncora: diretório da skill).
- **Ferramentas:** `AskUserQuestion` → `question`; `WebFetch` → `webfetch`; `WebSearch` → `websearch`; `TodoWrite`/`TaskCreate*` → `todowrite` (com nota para manter o checklist em texto se a ferramenta não existir); `Task`/`Agent`/`SendMessage` → nota "use o subagent tool (`general`/`explore`)".
- **Hooks** (fp-check): 1 nota no topo — não rodam no OpenCode, tratar como checklist advisory.
- **Bash:** nota de uso de Git Bash/WSL ou adaptação para PowerShell; scripts Python podem rodar via `uv`/Python.
- **Frontmatter:** `license: CC-BY-SA-4.0` acrescentado; `name`/`description` originais preservados.
- **Não copiados:** hooks, `workflows/*.js`, `.calcifier/` e `agents/openai.yaml`. Workflows em Markdown (procedimentos) foram preservados.
- **Nomes:** nenhuma das 18 colidia com skills já existentes no destino, então nenhum prefixo `trailofbits-` foi necessário.

## Não selecionadas (80)

| Grupo / plugin | Skills | Motivo |
|---|---|---|
| building-secure-contracts (11) | algorand, cairo, cosmos, solana, substrate, ton vulnerability scanners; audit-prep, code-maturity, guidelines-advisor, secure-workflow-guide, token-integration | Foco em blockchains/Solidity e fora do stack SaaS; `cosmos` depende de `Agent`/`Workflow`; `secure-workflow-guide` exige Slither. |
| testing-handbook-skills (15) | ASan, AFL++, Atheris, cargo-fuzz, constant-time-testing, coverage, dicionário, obstáculos, harness, LibAFL, libFuzzer, OSS-Fuzz, Ruzzy, Wycheproof, testing-handbook-generator | Fuzzing/binários exigem toolchains Unix e são periféricos para um SaaS; `testing-handbook-generator` gera skills no formato Claude Code. |
| trailmark (14) | audit-augmentation, diagramming-code, genotoxic, graph-evolution, mermaid-to-proverif, slicing-code-context, taint-trace, trailmark, finding-triage, review-gate, structural, summary, variant-neighborhood, vector-forge | Dependem do CLI externo Trailmark ou de scripts/workflows; só `crypto-protocol-diagram` é standalone. |
| code-improver (3) | code-improver, pr-improver, skill-improver | Loop depende de `Workflow` JS + `TaskOutput`/`TaskStop` + reviewer namespaced. |
| patching-bugs (5) | patching-bugs, implement-patch, prove-patch, reproduce-bug, validate-bug | Orquestração por subagentes, schemas e scripts com árvore `../../`. |
| regression-hunt (7) | regression-hunt + 6 etapas | Idem: orquestração, `registry.py` e referências fora do pacote. |
| c-review (1) | c-review | Valor central no workflow JS com agentes namespaced. |
| rust-review (1) | rust-review | `Agent`, `SendMessage`, `TaskCreate*`, `CLAUDE_PLUGIN_ROOT`, waves e cache primer. |
| zeroize-audit (1) | zeroize-audit | Pesada: MCP Serena, 11 agentes, workflows e schemas. |
| post-patch-validation (1) | post-patch-validation | `Workflow`/`Task` centrais e `{baseDir}`. |
| spec-to-code-compliance (1) | spec-to-code-compliance | `Workflow`/`Task` e agentes namespaced. |
| semgrep-rule-variant-creator (1) | semgrep-rule-variant-creator | `Workflow`, `Task`, `CLAUDE_PLUGIN_ROOT`. |
| dimensional-analysis (1) | dimensional-analysis | `TodoWrite`, `Task` e agentes namespaced. |
| second-opinion (1) | second-opinion | Exige CLIs `codex`/`agy`/`gemini` instalados. |
| review-walkthrough (1) | review-walkthrough | Invocação por slash command; `disable-model-invocation` sem equivalente. |
| gh-cli (1) | gh-cli | A garantia depende de hooks `PreToolUse`; só o texto é aproveitável. |
| github-triage (1) | github-triage | `Agent` + `AskUserQuestion`; foco em triagem de issues, não segurança. |
| firebase-apk-scanner (1) | firebase-apk-scanner | Scanner de APK Android via `scanner.sh`; fora do foco web/SaaS. |
| burpsuite-project-parser | *(selecionada)* | — |
| modern-python (1) | modern-python | Portátil, mas fora do foco de segurança; hooks/shims não seriam copiados. |
| modern-cpp (1) | modern-cpp | C++ não é o stack principal. |
| migrate-orjson-to-meteorjson (1) | migrate-orjson-to-meteorjson | Nicho de migração de biblioteca. |
| mutation-testing (1) | mutation-testing | Requer `mewt`/`muton`; qualidade de testes, não segurança direta (pode ser adicionada depois). |
| devcontainer-setup (1) | devcontainer-setup | Não é segurança; alvo declarado é Claude Code. |
| dwarf-expert (1) | dwarf-expert | Análise DWARF de binários; fora do stack. |
| entry-point-analyzer (1) | entry-point-analyzer | Entry points de contratos (Solidity etc.). |
| let-fate-decide (1) | let-fate-decide | Tarot; irrelevante. |
| goal-prompt (1) | goal-prompt | `/goal` de outro host. |
| culture-index (1) | interpreting-culture-index | RH/cultura; irrelevante. |
| writing-lean-proofs (1) | writing-lean-proofs | Provas Lean 4; nicho. |
| yara-authoring (1) | yara-rule-authoring | Malware/YARA; nicho fora do SaaS. |
| chrome-mcp-troubleshooting (1) | chrome-mcp-troubleshooting | macOS + extensão "Claude in Chrome". |
| git-cleanup, insecure-defaults | *(sem SKILL.md)* | São comando + workflow JS; só referências em prosa se aproveitariam. |

## Atribuição CC BY-SA 4.0

Cada skill instalada contém:

- `LICENSE` — texto integral da CC BY-SA 4.0 (copiado da raiz do repositório).
- `UPSTREAM-README.md` — README do plugin de origem, quando existia.
- Seção **"Atribuição e licença"** no fim do `SKILL.md`, com repositório, plugin, caminho original e commit.

As versões instaladas são **adaptações** (caminhos relativos, mapeamento de ferramentas, remoção de metadados de host e notas de compatibilidade), distribuídas sob a mesma **CC BY-SA 4.0**. Redistribuições devem manter a atribuição à Trail of Bits e aplicar a mesma licença. Os ícones `trail-of-bits-mark.svg` fazem parte do pacote original; marcas pertencem à Trail of Bits e esta importação não implica endosso.

## Verificação

- 18 diretórios, cada um com `SKILL.md`, `LICENSE` (20.558 bytes) e `UPSTREAM-README.md`.
- Nenhum `hooks/`, `hooks.json` ou workflow JS copiado. Os únicos `.js` são fixtures de linguagem dentro de `constant-time-analysis/ct_analyzer/tests/`.
- Nenhum `{baseDir}`, `CLAUDE_PLUGIN_ROOT` ou `CLAUDE_SKILL_DIR` restante nos `.md`.
- Nenhum `allowed-tools` restante no frontmatter.
- Nomes de skill únicos e iguais aos diretórios; sem colisão com as skills já presentes no destino.
- Nenhum script do repositório foi executado; nenhum `.env` foi lido.
