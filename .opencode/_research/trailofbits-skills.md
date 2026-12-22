# Trail of Bits Skills — pesquisa para uso no OpenCode

| Campo | Valor |
|---|---|
| URL | https://github.com/trailofbits/skills |
| Licença | **CC BY-SA 4.0** (`LICENSE`; README §License). Atribuição obrigatória e share-alike em adaptações. Não é uma licença pensada para software, mas é aplicada ao repositório inteiro, incluindo scripts. |
| Commit analisado | `c8b882174a4a67ef0ff56ea9eb1f02fd62e764e5` |
| Data do commit | 2026-12-10 08:01:04 -0500 (ativo: 11 dias antes desta pesquisa) |
| Clone | raso (`--depth 1`), em `C:\Users\Dell\AppData\Local\Temp\opencode\skills-research\trailofbits-skills` |
| Tamanho | 1.663 arquivos; 51 diretórios de plugin; 48 entradas no marketplace; **98 SKILL.md** (fora fixtures de teste); 875 `.md`, 207 `.py`, 69 `.sh`, 12 `.bats`, 19 `.js`, 21 `.toml`, 71 `.svg` |

**Método.** Clone raso; leitura do `README.md`, `LICENSE`, `AGENTS.md` e `.claude-plugin/marketplace.json`;
extração do frontmatter dos 98 `SKILL.md`; leitura integral do corpo de 27 skills representativas de cada tema;
varredura de todos os 98 corpos e de seus recursos por referências a ferramentas específicas de host
(`Task`, `Agent`, `Workflow`, `TodoWrite`, `TaskCreate`, `AskUserQuestion`, `WebFetch`, hooks, `{baseDir}`,
`CLAUDE_PLUGIN_ROOT`, `subagent_type`, `mcp__*`, comandos bash, `/tmp`, `~/`, `chmod` etc.);
inventário de `references/`, `scripts/`, `assets/`, `resources/`, `templates/`, `workflows/`, `examples/`,
`cards/`, `houses/`, `configs/`, `schemas/`, `prompts/` e `tools/`.
Nenhum script do repositório foi executado; nenhum arquivo `.env` foi lido.

---

## 1. Estrutura do repositório

```
plugins/
  <plugin>/
    .claude-plugin/plugin.json    # metadados do plugin Claude/Codex
    README.md
    skills/<skill>/SKILL.md      # 1..15 skills por plugin
      references/  scripts/  assets/  resources/  templates/  workflows/
      examples/  cards/  houses/  configs/  schemas/  prompts/  tools/
      agents/openai.yaml         # metadados de interface p/ Codex/ChatGPT
    agents/*.md                  # subagentes do host (30 no total)
    commands/*.md                # slash commands (8 no total)
    hooks/hooks.json + .sh       # hooks Claude (3 plugins)
    workflows/*.js               # "dynamic workflows" do Claude Code (12)
    .mcp.json                    # servidor MCP (zeroize-audit: Serena)
    evals/ tests/                # avaliações e testes do repositório
.claude-plugin/marketplace.json
```

O README se apresenta como **marketplace de plugins para Claude Code e Codex** (e importação em workspaces
ChatGPT). O `AGENTS.md` é explícito: metadados canônicos são os do Claude; não se devem criar sidecars
`.opencode/`, `.codex/` ou `.agents/`. Ou seja, **OpenCode não é um host suportado**; compatibilidade é o que
este relatório avalia.

Componentes agregados: **30 agentes**, **8 comandos**, **12 workflows JS**, **3 configurações de hooks**,
**51 `plugin.json`**. Nem todo plugin tem SKILL.md; `git-cleanup` e `insecure-defaults` só entregam
comando + workflow + referências.

---

## 2. Inventário de skills (98)

Legenda da coluna OpenCode: **✅ Instalar** = portável como está; **🔧 Adaptar** = conteúdo útil, mas requer
troca de ferramenta/caminho/script ou reescrita de orquestração; **❌ Descartar** = dependência central de
recurso exclusivo de outro host que anularia o valor.

Recursos: `refs` = `references/`, `res` = `resources/`, `scr` = `scripts/`, `wf` = `workflows/`,
`tpl` = `templates/`, `ex` = `examples/`, `tests` = testes do próprio skill.

### agentic-actions-auditor

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| agentic-actions-auditor | plugins/agentic-actions-auditor/skills/agentic-actions-auditor | Audita workflows GitHub Actions que chamam agentes de IA: injeção de expressão, intermediários via env, sandbox perigoso, allowlists curinga. | refs 12; assets 1 | 🔧 Adaptar: usa `Workflow`/`Agent` e `{baseDir}`; o corpo sobre auditoria de Actions é portável. |

### audit-context-building

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| audit-context-building | plugins/audit-context-building/skills/audit-context-building | Entende um codebase antes de caçar bugs: invariantes, premissas e dependências por função. | res 3; assets 1 | 🔧 Adaptar: `Workflow Task Read Grep Glob`; o agente `function-analyzer` vira subagente `general`/custom. |

### building-secure-contracts

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| algorand-vulnerability-scanner | plugins/building-secure-contracts/skills/algorand-vulnerability-scanner | 11 vulnerabilidades comuns em Algorand/TEAL/PyTeal (rekey, fees, validação de campos, controle de acesso). | res 1; assets 1 | ✅ Instalar |
| audit-prep-assistant | plugins/building-secure-contracts/skills/audit-prep-assistant | Prepara um codebase para auditoria: metas, análise estática, cobertura de testes, documentação. | assets 1 | ✅ Instalar |
| cairo-vulnerability-scanner | plugins/building-secure-contracts/skills/cairo-vulnerability-scanner | 6 vulnerabilidades críticas em Cairo/StarkNet (felt252, mensageria L1-L2, endereços, replay de assinatura). | res 1 | ✅ Instalar |
| code-maturity-assessor | plugins/building-secure-contracts/skills/code-maturity-assessor | Avaliação de maturidade em 9 categorias com scorecard e roadmap priorizado. | res 3 | ✅ Instalar |
| cosmos-vulnerability-scanner | plugins/building-secure-contracts/skills/cosmos-vulnerability-scanner | Vulnerabilidades em módulos Cosmos SDK/CosmWasm/IBC (25+16+10+3 padrões), SDK v0.53.x. | res 7; CHANGELOG | 🔧 Adaptar: cita `CLAUDE.md`, `{baseDir}` e despacho via `Agent`/`Workflow`. |
| guidelines-advisor | plugins/building-secure-contracts/skills/guidelines-advisor | Conselheiro de boas práticas Solidity: documentação, arquitetura, upgradeability, dependências, testes. | res 3 | ✅ Instalar |
| secure-workflow-guide | plugins/building-secure-contracts/skills/secure-workflow-guide | Workflow de 5 passos de desenvolvimento seguro, com Slither, diagramas de segurança e propriedades para fuzzing. | res 2 | ✅ Instalar (requer Slither) |
| solana-vulnerability-scanner | plugins/building-secure-contracts/skills/solana-vulnerability-scanner | 6 padrões críticos em Solana/Anchor (CPI arbitrário, PDA, owner/signer, sysvar, introspecção). | res 1 | ✅ Instalar |
| substrate-vulnerability-scanner | plugins/building-secure-contracts/skills/substrate-vulnerability-scanner | 7 vulnerabilidades em Substrate/Polkadot (overflow, panic DoS, weights, origens). | res 1 | ✅ Instalar |
| token-integration-analyzer | plugins/building-secure-contracts/skills/token-integration-analyzer | Análise de integração e implementação de tokens ERC20/721, 20+ padrões "weird token", privilégios, escassez on-chain. | res 2 | ✅ Instalar |
| ton-vulnerability-scanner | plugins/building-secure-contracts/skills/ton-vulnerability-scanner | 3 vulnerabilidades críticas em TON/FunC (inteiro-como-booleano, Jetton falso, envio sem checagem de gás). | res 1 | ✅ Instalar |

### burpsuite-project-parser

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| burpsuite-project-parser | plugins/burpsuite-project-parser/skills/burpsuite-project-parser | Busca e extrai dados de arquivos de projeto do Burp Suite (headers, corpos, histórico, site map). | scr 1 | 🔧 Adaptar: depende de `Bash` + script; no Windows/PowerShell precisa de Git Bash e do Burp/Java disponíveis. |

### chrome-mcp-troubleshooting

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| chrome-mcp-troubleshooting | plugins/chrome-mcp-troubleshooting/skills/chrome-mcp-troubleshooting | Diagnostica falhas da extensão MCP "Claude in Chrome" (`mcp__claude-in-chrome__*`). | — | ❌ Descartar: específico do Claude in Chrome, caminhos de macOS, `osascript`, sockets e binário do Claude Code. |

### code-improver

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| code-improver | plugins/code-improver/skills/code-improver | Loop autônomo de revisão-e-correção sobre um alvo, com reviewer escolhido, ledger de achados e scope guard. | — (plugin: `agents/fixer.md`, `workflows/improve.js`) | ❌ Descartar: depende do `Workflow` dinâmico e `TaskOutput`/`TaskStop`; o loop teria de ser reimplementado. |
| pr-improver | plugins/code-improver/skills/pr-improver | Mesmo loop, escopo no diff da branch, até revisão de PR limpa. | — | ❌ Descartar (mesmo motivo). |
| skill-improver | plugins/code-improver/skills/skill-improver | Mesmo loop para uma skill Claude Code, usando o agente `plugin-dev:skill-reviewer`. | — | ❌ Descartar: reviewer namespaced de outro plugin Claude e workflow JS. |

### constant-time-analysis

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| constant-time-analysis | plugins/constant-time-analysis/skills/constant-time-analysis | Detecta side channels de tempo em código criptográfico (C/C++, Go, Rust, Java, Python etc.) via análise do código-fonte/compilado. | refs 8 | 🔧 Adaptar: `{baseDir}`, scripts Python com `uv` e comandos bash; `effort: medium` é campo sem equivalente. |

### c-review

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| c-review | plugins/c-review/skills/c-review | Revisão de segurança C/C++ com workflow de detect/review/sweep/dedup/assemble e gate de cobertura. | — (plugin: agents, scripts, workflows, tests) | ❌ Descartar: o valor está no workflow JS com agentes namespaced; prompts podem ser reaproveitados como referência. |

### culture-index

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| interpreting-culture-index | plugins/culture-index/skills/interpreting-culture-index | Interpreta pesquisas Culture Index, perfis, composição de time, burnout, contratação, coaching. | refs 25; scr 9; tpl 6; wf 11 | 🔧 Adaptar: scripts Python (OpenCV/PDF) e muitos fluxos em prosa; `allowed-tools` inclui `Write`. |

### cvss-scoring

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| cvss-scoring | plugins/cvss-scoring/skills/cvss-scoring | Produz vetores CVSS v4.0 a partir de descrição textual, com justificativa por métrica e link do calculador. | refs 2; `.calcifier` | ✅ Instalar: só precisa de `Read`; referências são texto. |

### devcontainer-setup

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| devcontainer-setup | plugins/devcontainer-setup/skills/devcontainer-setup | Cria devcontainers com Claude Code, tooling por linguagem e volumes persistentes. | refs 2; res 5 | 🔧 Adaptar: o alvo declarado é Claude Code; usar como base para devcontainer de OpenCode, ajustando ENTRYPOINT/README. |

### differential-review

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| differential-review | plugins/differential-review/skills/differential-review | Revisão de segurança de PR/commit/diff com git blame, blast radius, cobertura de testes e relatório markdown. | 4 arquivos raiz (methodology, adversarial, reporting, patterns); assets 1 | 🔧 Adaptar: `Read/Write/Grep/Glob/Bash` mapeiam direto; o subagente `differential-review:adversarial-modeler` deve virar `general`/custom ou ser opcional. |

### dimensional-analysis

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| dimensional-analysis | plugins/dimensional-analysis/skills/dimensional-analysis | Audita unidades e escalas decimais e anota o código com comentários dimensionais. | refs 8; `.calcifier` | 🔧 Adaptar: `TodoWrite` → `todowrite`; `Task` → subagente; agentes namespaced em `agents/`. |

### dwarf-expert

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| dwarf-expert | plugins/dwarf-expert/skills/dwarf-expert | Analisa informação DWARF em binários: DIEs, `dwarfdump`/`readelf`, verificação, código de parsing. | — | 🔧 Adaptar leve: `WebFetch`/`WebSearch` existem; `Task` → subagente. Requer binutils/llvm-dwarfdump. |

### entry-point-analyzer

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| entry-point-analyzer | plugins/entry-point-analyzer/skills/entry-point-analyzer | Identifica entry points que mudam estado em contratos (Solidity, Vyper, Solana/Rust, Move, TON, CosmWasm) e classifica acesso. | refs 7 | ✅ Instalar |

### firebase-apk-scanner

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| firebase-apk-scanner | plugins/firebase-apk-scanner/skills/firebase-apk-scanner | Escaneia APKs Android por misconfigurações Firebase (banco aberto, bucket, auth, functions). | `scanner.sh` na raiz do skill; refs 2 | 🔧 Adaptar: `Bash({baseDir}/scanner.sh:*)` + `apktool`/`curl`; `disable-model-invocation` não existe no OpenCode; `$ARGUMENTS` é convenção de comando. |

### fp-check

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| fp-check | plugins/fp-check/skills/fp-check | Verifica bugs de segurança suspeitos para eliminar falsos positivos, com veredito TRUE/FALSE POSITIVE e evidências. | refs 6 | 🔧 Adaptar (pesado): hooks `Stop`/`SubagentStop`, `LSP`, `Task*` e agentes próprios; a metodologia em prosa é reaproveitável com `todowrite` e subagentes. |

### gh-cli

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| gh-cli | plugins/gh-cli/skills/gh-cli | Enforça uso autenticado do `gh` em vez de `curl`/`WebFetch`/MCP fetch para GitHub. | — (plugin: hooks/shims) | 🔧 Adaptar: apenas o texto; a interceptação é via hooks `PreToolUse`/`SessionStart`/`SessionEnd`, inexistentes no OpenCode. |

### github-triage

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| github-triage | plugins/github-triage/skills/github-triage | Triagem de issues/PRs via `gh`: merge de PRs prontos, revisão via subagentes, fechamento de issues resolvidas, priorização local. | refs 1; `.calcifier` | 🔧 Adaptar: `Agent` → subagente; `AskUserQuestion` → pergunta em texto; `disable-model-invocation` sem equivalente; `.calcifier` é ferramenta interna da ToB. |

### goal-prompt

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| goal-prompt | plugins/goal-prompt/skills/goal-prompt | Redige comandos `/goal` de uma linha para o goal mode de Claude Code e Codex, com condição verificável e stop bound. | scr 2 | ❌ Descartar: o produto é um `/goal` de outro host; não há goal mode equivalente aqui. |

### let-fate-decide

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| let-fate-decide | plugins/let-fate-decide/skills/let-fate-decide | Sorteia um spread de Tarot de 12 casas com entropia criptográfica para desempatar decisões vagas. | cards 78; houses 12; refs 2; scr 3 | 🔧 Adaptar: script Python via `uv` + agente `draw` (`model: haiku`); funciona no shell se `uv` existir. |

### migrate-orjson-to-meteorjson

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| migrate-orjson-to-meteorjson | plugins/migrate-orjson-to-meteorjson/skills/migrate-orjson-to-meteorjson | Migra usos diretos de `orjson` para `meteorjson` e aponta dependências transitivas restantes. | — | ✅ Instalar: prosa + `Read`. |

### modern-cpp

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| modern-cpp | plugins/modern-cpp/skills/modern-cpp | Guia C++20/23/26: smart pointers, concepts, `std::expected`, `std::print`, hardening de compilador. | refs 6 | ✅ Instalar: só `Read` e referências em prosa. |

### modern-python

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| modern-python | plugins/modern-python/skills/modern-python | Configura projetos Python modernos com `uv`, `ruff`, `ty`, `pytest`, `prek` e ferramentas de segurança. | refs 9; tpl 2 | ✅ Instalar: a skill é prosa; **não** instalar os hooks/shims de PATH do plugin (específicos do Claude). |

### mutation-testing

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| mutation-testing | plugins/mutation-testing/skills/mutation-testing | Configura campanhas `mewt`/`muton`, analisa mutantes sobreviventes e investiga lacunas de teste. | refs 6; wf 3 (prosa) | ✅ Instalar (requer as ferramentas de mutação). |

### open-sourcing

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| open-sourcing | plugins/open-sourcing/skills/open-sourcing | Prepara repositório para lançamento público: segredos, licença, documentação, CI, empacotamento. | refs 8; scr 2 | 🔧 Adaptar: `{baseDir}` e scripts (provavelmente Python/bash). |

### patching-bugs

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| patching-bugs | plugins/patching-bugs/skills/patching-bugs | Coordena reprodução, patch, prova e regressão de um bug conhecido, com relatórios. | — (plugin: refs, schemas, scripts, assets, tests) | 🔧 Adaptar (pesado): orquestra subagentes por nome, usa `../../` e scripts `uv`; exige manter a árvore do plugin. |
| implement-patch | plugins/patching-bugs/skills/implement-patch | Etapa de correção de um bug confirmado, com busca de variantes, testes e um commit local. | — | 🔧 Adaptar: idem; depende da orquestração e dos schemas do plugin. |
| prove-patch | plugins/patching-bugs/skills/prove-patch | Prova independente em três braços para um patch local. | — | 🔧 Adaptar |
| reproduce-bug | plugins/patching-bugs/skills/reproduce-bug | Reprodução independente de bug de runtime/compilador em repositório local. | — | 🔧 Adaptar |
| validate-bug | plugins/patching-bugs/skills/validate-bug | Reexecuta e julga um pacote de PoC antes de corrigir. | — | 🔧 Adaptar |

### post-patch-validation

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| post-patch-validation | plugins/post-patch-validation/skills/post-patch-validation | Ajuda autores de patch a achar variantes e regressões não cobertas, com falhas reproduzíveis e lacunas explícitas. | refs 1; scr 2 | 🔧 Adaptar: `Workflow`/`Task` centrais e `{baseDir}`; scripts Python podem rodar no Windows. |

### property-based-testing

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| property-based-testing | plugins/property-based-testing/skills/property-based-testing | Escreve, revisa e depura testes baseados em propriedades (Hypothesis, fast-check, proptest, jqwik, rapid, Echidna/Medusa). | refs 5 | ✅ Instalar: prosa + referências; "Task" no texto é a tabela de tarefas, não a ferramenta. |

### regression-hunt

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| regression-hunt | plugins/regression-hunt/skills/regression-hunt | Coordena campanha de regressão em PRs/commits, com progresso retomável e despacho de agentes. | — (plugin: docs, refs, scripts, tests) | 🔧 Adaptar: orquestração por subagentes, `../../` e registro via `scripts/registry.py`. |
| prepare-regression | plugins/regression-hunt/skills/prepare-regression | Fixa fontes antes/depois e coleta contexto do PR/commit. | — | 🔧 Adaptar |
| hunt-regressions | plugins/regression-hunt/skills/hunt-regressions | Descobre regressões candidatas a partir de uma mudança fixada e seus chamadores. | — | 🔧 Adaptar |
| reproduce-regression | plugins/regression-hunt/skills/reproduce-regression | Implanta antes/depois e constrói PoC em sistema vivo. | — | 🔧 Adaptar |
| replay-regression | plugins/regression-hunt/skills/replay-regression | Verifica independentemente um PoC em implantações novas antes/depois. | — | 🔧 Adaptar |
| adjudicate-regression | plugins/regression-hunt/skills/adjudicate-regression | Decide entre regressão nova e exclusão com base nas evidências. | — | 🔧 Adaptar |
| report-regressions | plugins/regression-hunt/skills/report-regressions | Monta relatório de regressões ligado a evidências. | — | 🔧 Adaptar |

### review-walkthrough

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| review-walkthrough | plugins/review-walkthrough/skills/review-walkthrough | Gera walkthrough HTML interativo do diff da branch, em passos, com explicações e achados ancorados. | scr 2 | 🔧 Adaptar: renderizador Python via `uv` funciona; `disable-model-invocation` e a invocação por slash command precisam virar comando/instrução explícita. |

### rust-review

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| rust-review | plugins/rust-review/skills/rust-review | Revisão de segurança Rust: fronteira safe/unsafe, memória, concorrência, panic-DoS, FFI, async, com relatório SARIF. | — (plugin: 3 agentes, scripts, prompts) | ❌ Descartar a orquestração: depende de `Agent`, `SendMessage`, `TaskCreate*`, `CLAUDE_PLUGIN_ROOT`, waves e cache primer. Os prompts de clusters ainda servem de referência. |

### second-opinion

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| second-opinion | plugins/second-opinion/skills/second-opinion | Obtém revisão independente de Codex ou Antigravity para mudanças não commitadas, diff de branch ou commit. | refs 5 | 🔧 Adaptar: `AskUserQuestion` → pergunta em texto; requer os CLIs `codex`/`agy`/`gemini` instalados. |

### semgrep-rule-creator

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| semgrep-rule-creator | plugins/semgrep-rule-creator/skills/semgrep-rule-creator | Cria regras Semgrep customizadas para vulnerabilidades e padrões de código. | refs 2 | ✅ Instalar (requer Semgrep). |

### semgrep-rule-variant-creator

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| semgrep-rule-variant-creator | plugins/semgrep-rule-variant-creator/skills/semgrep-rule-variant-creator | Porta regras Semgrep existentes para novas linguagens com validação test-driven. | refs 3 | 🔧 Adaptar: `Workflow`, `Task`, `{baseDir}` e `CLAUDE_PLUGIN_ROOT`. |

### sharp-edges

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| sharp-edges | plugins/sharp-edges/skills/sharp-edges | Identifica APIs perigosas, configurações inseguras e designs "footgun"; princípio do pit of success. | refs 16 | ✅ Instalar: `Read/Grep/Glob` mapeiam direto; agente próprio é opcional. |

### spec-to-code-compliance

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| spec-to-code-compliance | plugins/spec-to-code-compliance/skills/spec-to-code-compliance | Confronta código com a documentação que o especifica: requisitos válidos, contraditos, ausentes e comportamento não documentado. | res 4 | 🔧 Adaptar: `Workflow`/`Task` e agentes namespaced; o método em si é portável. |

### static-analysis

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| codeql | plugins/static-analysis/skills/codeql | Scan CodeQL com dataflow/taint, construção de banco, data extensions e suites explícitas. | refs 12; scr 16; wf 3 | 🔧 Adaptar: `TaskCreate*` → `todowrite`; `{baseDir}`; `AskUserQuestion` → texto; muitos scripts bash/Python. |
| sarif-parsing | plugins/static-analysis/skills/sarif-parsing | Interpreta e processa SARIF existente. | res 5 | ✅ Instalar: `Bash/Read/Glob/Grep` + recursos. |
| semgrep | plugins/static-analysis/skills/semgrep | Executa Semgrep, seleciona regras e processa resultados. | refs 2; scr 3; wf 1 | 🔧 Adaptar: `TaskCreate`/`TaskList`/`TaskUpdate` → `todowrite`; `{baseDir}`; scripts. |

### supply-chain-risk-auditor

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| supply-chain-risk-auditor | plugins/supply-chain-risk-auditor/skills/supply-chain-risk-auditor | Audita dependências npm/PyPI/Go: advisories casados por versão, upstream abandonado, concentração de publisher, install scripts. | scr 10 | 🔧 Adaptar: `{baseDir}`, scripts Python com `uv`; roda no Windows se `uv` existir. |

### testing-handbook-skills

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| address-sanitizer | plugins/testing-handbook-skills/skills/address-sanitizer | ASan: build, opções, leitura de relatório, LeakSanitizer, overhead e plataformas. | assets 1 | ✅ Instalar (toolchain de fuzzing é Linux/Unix). |
| aflpp | plugins/testing-handbook-skills/skills/aflpp | AFL++ multi-core em C/C++: instrumentação, campanhas paralelas, persistent mode, minimização, triagem. | assets 1 | ✅ Instalar (Linux). |
| atheris | plugins/testing-handbook-skills/skills/atheris | Atheris, fuzzer coverage-guided para Python: harness `TestOneInput`, `FuzzedDataProvider`, ASan. | assets 1 | ✅ Instalar. |
| cargo-fuzz | plugins/testing-handbook-skills/skills/cargo-fuzz | cargo-fuzz para Rust: init, nightly, `fuzz_target!`, inputs estruturados, sanitizers, cobertura. | assets 1 | ✅ Instalar. |
| constant-time-testing | plugins/testing-handbook-skills/skills/constant-time-testing | Mede side channels de tempo com dudect e Timecop/Valgrind. | assets 1 | ✅ Instalar (Linux; ferramentas externas). |
| coverage-analysis | plugins/testing-handbook-skills/skills/coverage-analysis | Interpreta cobertura de campanhas de fuzzing (llvm-cov, lcov) e transforma lacunas em trabalho de harness/seed/dicionário. | assets 1 | ✅ Instalar. |
| fuzzing-dictionary | plugins/testing-handbook-skills/skills/fuzzing-dictionary | Constrói e aplica dicionários de fuzzing para parsers/protocolos. | assets 1 | ✅ Instalar. |
| fuzzing-obstacles | plugins/testing-handbook-skills/skills/fuzzing-obstacles | Remove barreiras de fuzzing (checksums, magic values, tempo) atrás de flags de build. | assets 1 | ✅ Instalar. |
| harness-writing | plugins/testing-handbook-skills/skills/harness-writing | Projeta e melhora harnesses de fuzzing para C/C++ e Rust. | assets 1 | ✅ Instalar. |
| libafl | plugins/testing-handbook-skills/skills/libafl | Constrói fuzzers customizados com LibAFL em Rust. | assets 1 | ✅ Instalar. |
| libfuzzer | plugins/testing-handbook-skills/skills/libfuzzer | libFuzzer em C/C++/Clang: harness, corpus, dicionário, sanitizers, triagem. | assets 1 | ✅ Instalar. |
| ossfuzz | plugins/testing-handbook-skills/skills/ossfuzz | Cadastro e execução local no OSS-Fuzz: `project.yaml`, Dockerfile, `build.sh`, reprodução de crashes. | assets 1 | ✅ Instalar. |
| ruzzy | plugins/testing-handbook-skills/skills/ruzzy | Ruzzy, fuzzer Ruby coverage-guided da ToB, incluindo extensões C. | assets 1 | ✅ Instalar. |
| testing-handbook-generator | plugins/testing-handbook-skills/skills/testing-handbook-generator | Gera skills **Claude Code** a partir das páginas do Testing Handbook (appsec.guide). | 3 raiz; tpl 4 | ❌ Descartar: o produto é a estrutura de skill do Claude Code; aqui não faz sentido. |
| wycheproof | plugins/testing-handbook-skills/skills/wycheproof | Valida implementações criptográficas contra vetores do Project Wycheproof. | assets 1 | ✅ Instalar. |

### trailmark

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| trailmark | plugins/trailmark/skills/trailmark | Grafo multi-linguagem de código/binário: blast radius, taint, fronteiras de privilégio, entry points, diffs, SARIF/weAudit, links cross-language, SQL. | refs 2 | 🔧 Adaptar: exige o CLI externo `trailmark` (`uv tool install trailmark`) e substituição de `{targetDir}`; muita API em Python. |
| audit-augmentation | plugins/trailmark/skills/audit-augmentation | Aumenta a auditoria com evidências do grafo Trailmark. | refs 1 | 🔧 Adaptar (depende do Trailmark). |
| crypto-protocol-diagram | plugins/trailmark/skills/crypto-protocol-diagram | Extrai fluxo de protocolo de código/RFC/papers/ProVerif/Tamarin e gera Mermaid com anotações criptográficas. | ex 4; refs 4 | ✅ Instalar: prosa + exemplos; `WebFetch` existe; renderização Mermaid é externa. |
| diagramming-code | plugins/trailmark/skills/diagramming-code | Gera diagramas de código com Trailmark. | refs 2; scr 2 | 🔧 Adaptar (scripts + `{baseDir}` + Trailmark). |
| genotoxic | plugins/trailmark/skills/genotoxic | Triagem de mutation testing informada pelo grafo, com necessist e frameworks circomvent/cairo-mutants. | refs 3 | 🔧 Adaptar (Trailmark + ferramentas de mutação). |
| graph-evolution | plugins/trailmark/skills/graph-evolution | Analisa evolução do grafo entre revisões. | refs 2; scr 1 | 🔧 Adaptar. |
| mermaid-to-proverif | plugins/trailmark/skills/mermaid-to-proverif | Traduz sequenceDiagram Mermaid de protocolos criptográficos em modelos ProVerif (`.pv`). | ex 2; refs 3; tests 1 | ✅ Instalar (requer ProVerif para verificar). |
| slicing-code-context | plugins/trailmark/skills/slicing-code-context | Seleciona fatias de código com o grafo e delega análise a subagente menor, com contexto limitado. | refs 1; scr 4 | 🔧 Adaptar: `Task`/`Agent`, `{baseDir}` e `${CLAUDE_SKILL_DIR}`; scripts Python. |
| taint-trace | plugins/trailmark/skills/taint-trace | Melhora cobertura/precisão de analisadores de taint nativos reparando modelos com evidência do grafo. | refs 13; scr 34 | 🔧 Adaptar: scripts bash/Python, `{baseDir}` e Trailmark. |
| trailmark-finding-triage | plugins/trailmark/skills/trailmark-finding-triage | Triagem de um achado único com evidência de alcançabilidade, blast radius, taint e fronteiras de privilégio. | refs 3; scr 2 | 🔧 Adaptar. |
| trailmark-review-gate | plugins/trailmark/skills/trailmark-review-gate | Gate estrutural em PR/branch/commit: novos entrypoints, caminhos tainted, validações removidas, crescimento de blast radius. | refs 3 | 🔧 Adaptar. |
| trailmark-structural | plugins/trailmark/skills/trailmark-structural | Análise estrutural completa: grafo, `preanalysis()`, hotspots, taint, blast radius, superfície. | — | 🔧 Adaptar. |
| trailmark-summary | plugins/trailmark/skills/trailmark-summary | Resumo rápido: linguagens detectadas, entry points e dependências. | — | 🔧 Adaptar. |
| trailmark-variant-neighborhood | plugins/trailmark/skills/trailmark-variant-neighborhood | Expande um achado confirmado em vizinhança de variantes (funções irmãs, callers/callees, sinks, overrides, tipos). | refs 3 | 🔧 Adaptar. |
| vector-forge | plugins/trailmark/skills/vector-forge | Geração de vetores de teste guiada por mutação para algoritmos/protocolos criptográficos. | refs 5 | 🔧 Adaptar: mutation testing + scripts + Trailmark. |

### variant-analysis

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| variant-analysis | plugins/variant-analysis/skills/variant-analysis | Caça variantes de um bug já encontrado e generaliza para CodeQL/Semgrep. | refs 4; res 11 | ✅ Instalar: prosa + recursos; o workflow JS é opcional. |

### vulnerability-triage-brocards

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| vulnerability-triage-brocards | plugins/vulnerability-triage-brocards/skills/vulnerability-triage-brocards | Aplica 7 brocards para aceitar, dispensar ou pedir mais informação sobre relatos de vulnerabilidade. | refs 1 | ✅ Instalar: prosa pura. |

### writing-lean-proofs

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| writing-lean-proofs | plugins/writing-lean-proofs/skills/writing-lean-proofs | Escreve e revisa provas Lean 4 e bibliotecas seguindo convenções Mathlib. | refs 8 | ✅ Instalar (requer toolchain Lean 4). |

### yara-authoring

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| yara-rule-authoring | plugins/yara-authoring/skills/yara-rule-authoring | Autoria de regras YARA-X para malware: strings/átomos, condição, performance, FP, migração de YARA legado. | ex 5; refs 6; scr 7; wf 1 | 🔧 Adaptar: `{baseDir}`/`../../`, scripts Python via `uv` e `review.sh` (bash); YARA-X funciona no Windows. |

### zeroize-audit

| Skill | Caminho | Descrição | Recursos | OpenCode |
|---|---|---|---|---|
| zeroize-audit | plugins/zeroize-audit/skills/zeroize-audit | Detecta zeroização ausente ou removida pelo compilador em C/C++/Rust, com análise de assembly/CFG e PoCs. | configs 3; prompts 3; refs 6; schemas 2; tools 25; wf 8 | 🔧 Adaptar (pesado): `Task`, `AskUserQuestion` e MCP Serena; 11 agentes em `agents/`, `{baseDir}`, scripts Python/shell; manter a árvore do plugin. |

---

## 3. Compatibilidade com OpenCode

### 3.1 Frontmatter

O OpenCode carrega skills no padrão Agent Skills (`SKILL.md` com YAML), usando ao menos `name` e `description`.
Campos usados pelo repositório e seu status provável no OpenCode:

| Campo | Ocorrências | Significado no host original | No OpenCode |
|---|---|---|---|
| `name`, `description` | 98 | Identidade e gatilho | Suportados |
| `allowed-tools` | 37 | Restringe ferramentas do Claude Code | Sem equivalente garantido; deve ser tratado como metadado ignorado. A restrição **não** deve ser assumida. |
| `type` | 15 (testing-handbook) | Taxonomia interna ToB (`fuzzer`, `technique`, `domain`) | Ignorado |
| `argument-hint` | 4 (code-improver ×3, firebase) | Texto de ajuda para slash command | Ignorado |
| `disable-model-invocation` | 3 (firebase, github-triage, review-walkthrough) | Impede invocação automática pelo modelo | Sem equivalente direto; aproximar por permissões/config ou instrução na descrição |
| `effort` | 3 (constant-time, dwarf, property-based) | Esforço de raciocínio do modelo | Ignorado |
| `model` (em `agents/*.md`) | 16 | `inherit`, `haiku`, `sonnet`, `opus` | Remapear para modelo do OpenCode ou omitir |

Todos os 98 têm nomes únicos e kebab-case; nenhuma colisão de nome.

### 3.2 Ferramentas citadas e mapeamento

| Construto do repositório | Onde aparece | Equivalente no OpenCode | Trabalho necessário |
|---|---|---|---|
| `Read`, `Write`, `Edit`, `Grep`, `Glob` | 37 skills declaram em `allowed-tools` | `read`, `write`, `edit`, `grep`, `glob` | Mapeamento direto (renomear referências no texto, se necessário) |
| `Bash` | 36+ skills | `shell` (aqui PowerShell) | Comandos bash precisam de Git Bash/WSL ou tradução |
| `WebFetch`, `WebSearch` | dwarf-expert, semgrep-creator, trailmark, testing-handbook-generator | `webfetch`, `websearch` | Direto |
| `Task`, `Agent` | 13 skills | `subagent` (`general`/`explore`) ou agente customizado | Substituir nomes namespaced (`plugin:agent`) e instruções de spawn |
| `TodoWrite`, `TaskCreate/Update/List/Get`, `TaskOutput/TaskStop` | dimensional, fp-check, rust-review, codeql, semgrep, code-improver | `todowrite` | Mapear ledger para a lista de tarefas; `TaskOutput/TaskStop` não têm equivalente (o workflow não existe) |
| `AskUserQuestion` | 18 arquivos | Não há ferramenta de pergunta neste ambiente | Perguntar em texto e parar |
| `Workflow` | 8 skills + 12 `workflows/*.js` | **Não existe** | Reescrever como orquestração de subagentes ou abandonar |
| `SendMessage` | rust-review | Não há equivalente | Agentes one-shot; no máximo follow-up por `sessionID` |
| `LSP` | fp-check, dwarf-expert | Não disponível nesta sessão | Cair para `read`/`grep`/shell |
| `mcp__serena__*` | zeroize-audit (2 arquivos) | MCP configurado no OpenCode | Configurar Serena no OpenCode e ajustar nomes das ferramentas |
| `run_in_background` de agentes | rust-review | Subagentes do OpenCode rodam em background por padrão | Reescrever a estratégia |
| Hooks (`PreToolUse`, `SessionStart`, `Stop`, `SubagentStop`, `SessionEnd`) | fp-check, gh-cli, modern-python | **Não há hooks no formato Claude** | Reimplementar como plugin do OpenCode ou perder a garantia |
| Slash commands (`/plugin:skill`, `$ARGUMENTS`) | 8 `commands/*.md`, várias skills | Comandos do OpenCode | Converter arquivo e template |

### 3.3 Caminhos e resolução de recursos

Três convenções quebram ao copiar skills isoladas:

1. `{baseDir}` — usado em **23 skills**. No Claude/Codex é substituído pelo diretório do skill; o OpenCode não
   faz essa substituição. Solução: trocar por caminho absoluto no momento da instalação ou acrescentar uma
   instrução "resolva os links relativos ao diretório deste SKILL.md".
2. `${CLAUDE_PLUGIN_ROOT}` (2 skills, comandos e hooks) e `${CLAUDE_SKILL_DIR}` (slicing-code-context) — variáveis
   do host Claude; precisam ser substituídas por caminhos reais.
3. Referências `../../` (schemas, scripts, agentes, workflows) em **20 skills** (patching-bugs, regression-hunt,
   zeroize-audit, dimensional-analysis, c-review, code-improver, yara, slicing). Se a skill for copiada sozinha
   para `.opencode/skills/<nome>/`, esses links apontam para fora do pacote e quebram. Opções: copiar o plugin
   inteiro preservando a árvore, ou reescrever os links.

### 3.4 Componentes que não são skills

- `agents/*.md` (30): definições de subagentes do Claude (frontmatter `tools:` em lista, `model:`). O OpenCode
  não as carrega como parte de uma skill; teriam de ser recriadas como agentes do OpenCode.
- `commands/*.md` (8): slash commands. Converter para comandos do OpenCode (com `$ARGUMENTS`).
- `hooks/hooks.json` + scripts (3 plugins): sem equivalente. Perdem-se as garantias de completude do fp-check,
  a interceptação do gh-cli e os shims do modern-python.
- `workflows/*.js` (12): "dynamic workflows" que orquestram subagentes via API do Claude Code. Não portáveis;
  contêm boa parte do valor dos plugins c-review, rust-review, code-improver, patching-bugs, regression-hunt,
  git-cleanup, insecure-defaults, post-patch-validation, variant-analysis, trailmark taint-trace, spec-to-code,
  audit-context-building e static-analysis.
- `agents/openai.yaml` (76 skills): metadados de interface para Codex/ChatGPT. Ignorar no OpenCode.
- `.claude-plugin/plugin.json` e `marketplace.json`: instalação via marketplace Claude/Codex. Ignorar.

### 3.5 Windows / PowerShell

O ambiente de destino é Windows com PowerShell. Pontos observados:

- **71 dos 98 SKILL.md mencionam bash/sh/zsh** e muitos exemplos são blocos de shell POSIX.
- `69` scripts `.sh` e `12` testes `.bats` exigem bash; `.bats` não roda no PowerShell nativo.
- 5 skills usam `/tmp`; 6 usam `~/`; 5 usam `chmod`; chrome-mcp usa `osascript`/`open -a`; review-walkthrough usa `xdg-open`.
- Os 207 scripts `.py` são, em maioria, executáveis via `uv`/Python no Windows, mas alguns dependem de binutils,
  clang, valgrind, Docker ou toolchains Unix.
- Mitigação: usar Git Bash/WSL para as skills de fuzzing/binários; reescrever comandos de shell simples
  (`mkdir -p`, `find`, `grep`, `export`) em PowerShell; manter scripts Python via `uv`.

---

## 4. Dependências

**Host/ferramentas de execução**
- `uv` + Python 3.11+ (29 skills citam `uv`; vários `pyproject.toml`/`uv.lock`).
- Node/npm (16 skills citam node; testes `.mjs`, renderizador HTML).
- bash, coreutils, `jq`, `git`, `gh` (7 skills), `rg` (5), `curl`.
- Docker (6), clang/binutils, sanitizers, Valgrind.

**Ferramentas de segurança externas** (citadas nas skills)
- Semgrep (13 skills), CodeQL (11), SARIF (9), Slither (6), Foundry/Forge (8), Anchor (13), Solana tooling,
  Burp Suite, apktool, YARA-X (`yr`), Trailmark (`uv tool install trailmark`), ProVerif, Lean 4,
  mewt/muton, AFL++, libFuzzer, Atheris, cargo-fuzz, LibAFL, Ruzzy, OSS-Fuzz, Wycheproof, dudect/Timecop.

**CLIs de outros agentes**
- `codex`, `gemini`, `agy` (Antigravity) para second-opinion; goal-prompt visa `/goal` de Claude Code/Codex.

**MCP**
- Serena (`uvx --from git+https://github.com/oraios/serena serena start-mcp-server --context claude-code`) em
  `plugins/zeroize-audit/.mcp.json`. No OpenCode, configurar em `opencode.json` e provavelmente trocar o
  `--context claude-code`.

**Pacotes do projeto**
- Não há `package.json` na raiz dos plugins (apenas fixtures de avaliação). As dependências Python ficam em
  `pyproject.toml` + `uv.lock` dentro de `scripts/` de algumas skills ou na raiz de alguns plugins.

---

## 5. Redundâncias e sobreposições

1. **Análise estática**: `static-analysis/codeql`, `static-analysis/semgrep`, `sarif-parsing`,
   `semgrep-rule-creator`, `semgrep-rule-variant-creator` e `variant-analysis` repetem fluxos de CodeQL/Semgrep.
   `variant-analysis` reúne o melhor material de generalização; os dois criadores de regras são complementares.
2. **Contexto + revisão**: `audit-context-building`, `differential-review`, `c-review` e `rust-review` são quatro
   formas do mesmo "entender antes de caçar"; a sobreposição é grande, a profundidade difere.
3. **Reproduzir/corrigir/provar**: `patching-bugs` (5 skills), `regression-hunt` (7), `post-patch-validation` e
   `fp-check` cobrem etapas que se repetem (reprodução, validação independente, regressão, prova).
4. **Fuzzing**: as 15 skills de testing-handbook se sobrepõem entre si e com `mutation-testing`,
   `property-based-testing`, `coverage-analysis` e `constant-time-testing`.
5. **Trailmark**: 15 skills em volta do mesmo CLI; `trailmark`, `trailmark-summary`, `trailmark-structural`,
   `trailmark-finding-triage`, `trailmark-review-gate` e `trailmark-variant-neighborhood` compartilham 90% da base.
6. **Contratos inteligentes**: 11 skills de building-secure-contracts; os scanners por chain se sobrepõem a
   `entry-point-analyzer`, `guidelines-advisor`, `audit-prep-assistant` e `secure-workflow-guide`.
7. **Code-improver**: os três (code, pr, skill) são o mesmo loop com escopos diferentes.
8. **Zeroização**: `zeroize-audit` e `rust-review` (que explicitamente delega zeroização ao primeiro) se tocam.
9. **Triagem**: `fp-check` (verificação profunda de um bug) e `vulnerability-triage-brocards` (descarte rápido)
   são camadas distintas, mas ambos decidem se um achado merece mais trabalho.
10. **Modern Python**: a skill e os hooks/shims do plugin ensinam/forçam as mesmas regras.

---

## 6. Recomendação por grupo

### ✅ Instalar primeiro (37 skills; maior valor portátil)

- **Triagem e revisão de segurança**: `vulnerability-triage-brocards`, `sharp-edges`, `cvss-scoring`,
  `sarif-parsing`, `variant-analysis`.
- **Contratos**: os 10 scanners/conselheiros de building-secure-contracts exceto `cosmos` (Algorand, Cairo,
  Solana, Substrate, TON, audit-prep, code-maturity, guidelines, secure-workflow, token-integration) e
  `entry-point-analyzer`.
- **Desenvolvimento**: `modern-cpp`, `modern-python` (sem hooks), `migrate-orjson-to-meteorjson`,
  `mutation-testing`, `property-based-testing`.
- **Fuzzing/testing handbook**: as 14 skills técnicas (ASan, AFL++, Atheris, cargo-fuzz, constant-time-testing,
  coverage, dicionário, obstáculos, harness, LibAFL, libFuzzer, OSS-Fuzz, Ruzzy, Wycheproof).
- **Provas/diagramas**: `writing-lean-proofs`, `crypto-protocol-diagram`, `mermaid-to-proverif`.
- **Regras Semgrep**: `semgrep-rule-creator`.

Observação: "instalar" significa copiar a skill com atribuição (CC BY-SA 4.0); dependências externas (Slither,
Semgrep, YARA-X, etc.) continuam sendo pré-requisito.

### 🔧 Adaptar (53 skills; vale o trabalho quando o tema é prioritário)

- **Alto retorno, esforço moderado**: `differential-review`, `dwarf-expert`, `second-opinion`,
  `static-analysis/codeql`, `static-analysis/semgrep`, `supply-chain-risk-auditor`, `open-sourcing`,
  `review-walkthrough`, `yara-rule-authoring`, `culture-index`.
- **Requer manter a árvore do plugin**: `zeroize-audit`, `patching-bugs` (+4 sub-skills), `regression-hunt`
  (+6 sub-skills), `dimensional-analysis`, `post-patch-validation`.
- **Trailmark**: as 15 skills só fazem sentido se o CLI `trailmark` for instalado; caso contrário, descartar.
- **Médio**: `agentic-actions-auditor`, `audit-context-building`, `constant-time-analysis`,
  `devcontainer-setup`, `firebase-apk-scanner`, `fp-check`, `gh-cli` (só a orientação), `github-triage`,
  `let-fate-decide`, `semgrep-rule-variant-creator`, `spec-to-code-compliance`, `cosmos-vulnerability-scanner`,
  `burpsuite-project-parser`.

### ❌ Descartar (8 skills + 2 plugins sem skill)

- `chrome-mcp-troubleshooting` — macOS + extensão Chrome do Claude.
- `code-improver`, `pr-improver`, `skill-improver` — workflow JS + `TaskOutput/TaskStop` + reviewer Claude.
- `c-review` — workflow JS central.
- `rust-review` — orquestração profundamente Claude (`Agent`, `SendMessage`, `Task*`, waves, cache primer).
- `goal-prompt` — `/goal` do Claude Code/Codex.
- `testing-handbook-generator` — gera skills no formato Claude Code.
- Plugins sem SKILL.md: `git-cleanup` e `insecure-defaults` são comando + workflow JS; só as referências em
  prosa são aproveitáveis.

---

## 7. Conclusão

O repositório é uma coleção de **conhecimento de segurança de alta qualidade** (malha de auditoria, fuzzing,
contratos, análise estática, provas) embrulhada em uma infraestrutura de **plugins do Claude Code/Codex**.
A parte portátil são os corpos em prosa e as referências; a parte não portátil são os 12 workflows JS, os 30
agentes namespaced, os hooks, os comandos e as convenções `{baseDir}`/`CLAUDE_PLUGIN_ROOT`.

Para o OpenCode, o melhor custo-benefício é importar seletivamente as skills de conhecimento puro
(triagem, revisão, fuzzing, contratos, linguagens) e adaptar o pequeno conjunto de skills de revisão que
dependem apenas de `read/write/edit/grep/glob/shell` e, no máximo, de um subagente `general`. As que dependem
de `Workflow` ou de hooks devem ser descartadas ou reimplementadas como orquestração de subagentes.

**Licença**: ao redistribuir ou adaptar, manter atribuição à Trail of Bits e aplicar CC BY-SA 4.0 às adaptações.
