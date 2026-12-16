---
type: performance
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - performance
---
# Estratégia de Performance

## Filosofia
Performance é decisão de arquitetura, não fase final. Evitar micro-otimização prematura, mas proibir escolhas que criem gargalos estruturais difíceis de reverter (repaint contínuo, decodificação no callback, indexação na thread principal, alocações por frame).

## Orçamentos desde o design
| Área | Orçamento | Como é garantido |
|---|---|---|
| UI ociosa | 0 repaint contínuo | egui só repinta sob evento/request; sem animações infinitas |
| UI por frame | frame p95 ≤ 16,7 ms com lista de 100k | virtualização, caches, sem alocação por frame |
| Callback de áudio | sem alocação/lock | ring buffer, atomics ([[Concorrência]]) |
| Decodificação | fora do callback | thread de prefetch |
| Indexação | fora da UI | pool rayon + lotes no DB |
| Inicialização | carregamento lazy | DB aberto sob demanda, sem varredura no boot |

## Portões (gates)
1. **Design**: toda feature nova declara custo esperado (CPU, RAM, I/O) e onde ele cai.
2. **PR**: benchmarks de microcasos afetados (criterion/divan) sem regressão > 10% (ruído considerado).
3. **Release**: medições na máquina de referência registradas em [[Benchmarks]] com data e commit.
4. **Profiling**: puffin/Tracy para frames; ETW/WPA para CPU/tempo real no Windows.
5. **Soak**: 24 h antes de release; RSS e handles estáveis.

## Categorização obrigatória de números
- **Meta**: valor desejado e justificado (pode não ser atingido).
- **Estimativa arquitetural**: expectativa baseada no desenho, não medida.
- **Medido**: resultado real, com máquina/data/commit.
- **Desconhecido**: ainda não sabemos - listado em [[Limitações Conhecidas]].

> [!warning] Nenhum número deste projeto é "medido" até que exista um registro em [[Benchmarks]].

## Processo
1. Definir cenários e máquinas ([[Metas e Métricas]]).
2. Instrumentar ([[Profiling]]).
3. Medir baseline no primeiro código rodando.
4. Otimizar somente com evidência ([[systematic-debugging]] aplicado a performance).
5. Re-medir e registrar.

## Ferramentas previstas
- Frames egui: puffin (feature de profiling).
- CPU/tempo real Windows: ETW + Windows Performance Analyzer; samply para perfis.
- Microbenchmarks: criterion ou divan.
- Memória: allocator de tracking em debug, dhat/heaptrack em CI Linux, RSS via ETW/VMMap no Windows.
- Tamanho de binário: cargo-bloat.
