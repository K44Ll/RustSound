---
type: performance
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - performance
  - profiling
---
# Profiling

## Frames da UI (egui)
- `puffin` integrado: escopos por painel/lista; visão de frame time, alocações e repaint.
- Detectar: repaint contínuo indevido, listas não virtualizadas, alocações por frame, layout caro.

## CPU e tempo real no Windows
- ETW + Windows Performance Analyzer (WPA): flame graph de CPU, waits, I/O e consumo do processo.
- `samply` para amostragem rápida durante desenvolvimento.
- `tracing` + `tracing-tracy` opcional para timelines (spans de scan, decode, comandos).

## Áudio
- Contadores atômicos: underruns, amostras produzidas/consumidas, profundidade do ring buffer.
- Logging fora do callback; correlação por timestamp.
- Teste sob carga: scan massivo + reprodução; verificar underruns = 0.

## Memória
- Windows: VMMap/Process Explorer para RSS/private bytes; ETW heap snapshot.
- Debug/CI Linux: `dhat` ou heaptrack; allocator de contagem em testes.
- Comparar após ações: abrir/fechar telas, tocar 100 faixas, scan completo.

## Microbenchmarks
- criterion ou divan para: indexação de 1 arquivo, consulta de busca, parse de metadados, resample, preenchimento do ring buffer.
- Rodar em perfil release com `lto = "thin"` e `codegen-units = 1` (config final) para números representativos.

## Inicialização
- Instrumentar marcos com `Instant`: criação da janela, primeira frame, DB aberto, primeira consulta, biblioteca pronta.
- Medir frio (cache limpo) e quente; registrar variância (3 execuções).

## Regras
- Nunca otimizar sem perfil.
- Registrar antes/depois em [[Benchmarks]] com commit e máquina.
- Perfis em debug (`opt-level=1` para deps pesadas) podem distorcer; sempre confirmar em release.
