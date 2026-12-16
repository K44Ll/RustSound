---
type: performance
status: vazio
updated: 2026-12-16
tags:
  - rustsound
  - performance
  - benchmarks
---
# Benchmarks

> [!warning] Nenhum benchmark foi executado. Esta nota é o registro oficial onde resultados medidos serão anexados. Qualquer número fora daqui é meta ou estimativa.

## Como registrar
| Campo | Obrigatório |
|---|---|
| Data | sim |
| Commit | sim |
| Máquina (CPU/RAM/disco/SO) | sim |
| Perfil de build | sim (release + LTO) |
| Cenário (dados, tamanho da biblioteca) | sim |
| Resultado (média/p95, amostras) | sim |
| Categoria | **Medido** |

## Cenários planejados
1. Inicialização fria/quente até primeira frame interativa.
2. CPU/RSS ocioso por 60 s.
3. CPU/RSS em reprodução por 5 min (FLAC, MP3, AAC).
4. Underruns com e sem scan simultâneo.
5. Frame time rolando lista de 100k faixas.
6. Busca p95 em 1k/10k/100k.
7. Varredura completa 10k/100k (SSD e HDD).
8. Varredura incremental após adicionar 100 arquivos.
9. Soak 24 h (RSS, handles, contadores de áudio).
10. Microbenchmarks: metadata parse, resample, query SQL, ring buffer.

## Template
    ### YYYY-MM-DD · <cenário>
    - Commit:
    - Máquina:
    - Perfil:
    - Dados:
    - Resultado:
    - Conclusão:

## Baseline
Será criado no primeiro protótipo executável (Fase 1-2 do [[Roadmap]]). Até lá: desconhecido.
