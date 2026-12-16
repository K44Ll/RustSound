---
type: relatorio-agente
agent: "03"
role: Performance Engineer
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 03 - Performance Engineer

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Definir orçamentos de performance e como medir desde o início.

## Descobertas
- Repaint contínuo e alocações por frame são os riscos estruturais de uma GUI imediata.
- Decodificação no callback de áudio é risco de tempo real (evidência do rodio).
- Indexação na thread principal congelaria a UI em bibliotecas grandes.
- Nenhum número foi medido: metas são propostas.

## Recomendações
- Orçamentos: UI ociosa sem repaint; frame p95 ≤16,7 ms; callback sem alocação; scan fora da UI.
- Gates de PR e release com benchmark registrado; puffin/ETW/WPA; soak 24 h.
- Classificar todo número como Meta/Estimativa/Medido/Desconhecido.

## Evidências
[[Metas e Métricas]], [[Estratégia de Performance]], [[Profiling]], [[Benchmarks]] (vazio por enquanto).

## Riscos / Questões abertas
- Qual renderer (wgpu vs glow) é mais leve na máquina mínima? Só o spike responde.
