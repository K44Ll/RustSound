---
type: processo
status: ativo
updated: 2026-12-16
tags: [rustsound, manutencao, obsidian]
---
# Manutenção do Vault

## Rotina por rodada de agentes

1. Cada agente grava o relatório em `10 - Pesquisa/Revisões/Round N/` com frontmatter e IDs estáveis.
2. O coordenador atualiza [[Revisão Round 1]] (ou a rodada vigente): achado → status → commit.
3. Correções entram no código com teste; o mesmo ID é marcado `corrigido`.
4. O mesmo conjunto de agentes revisa de novo; novos achados ganham IDs novos, não reabrem os antigos.
5. Quando a rodada não trouxer achados alta/média, ela é fechada.

## Verificação rápida do vault

```sh
python3 scripts/vault-audit.py
```

O script lista notas, links quebrados (resolvendo aliases), órfãs e duplicatas por nome. Rode a partir da raiz do repositório.

## Regras de organização

- Uma nota por assunto; relatórios de agentes ficam em `10 - Pesquisa/Revisões/`.
- Aliases resolvem nomes antigos em vez de criar notas de redirecionamento.
- ADR numerado é imutável; duplicados vão para `09 - Decisões/ADRs/_arquivo/`.
- Templates em `_templates/` (plugin core Templates).
- Nada é apagado sem autorização: notas obsoletas são arquivadas.
