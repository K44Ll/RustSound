---
type: performance
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - performance
  - memoria
---
# Gerenciamento de Memória

## Orçamento conceitual (proposta)
| Componente | Expectativa | Estratégia |
|---|---|---|
| Binário + libs | dezenas de MB virtuais | link dinâmico do runtime padrão do Windows; LTO |
| Atlas de fontes/glifos | poucos MB | fonte do sistema, atlas limitado |
| Texturas de capas | cache LRU limitado (ex.: 64 MB máx) | miniaturas redimensionadas, despejo |
| Buffer de áudio | ~500 ms de amostras f32 (~0,4 MB a 48 kHz estéreo) | ring buffer fixo |
| Biblioteca em UI | páginas visíveis (~100-500 linhas) em `Arc` | consultas paginadas |
| Índice SQLite | em disco; page cache do SO | WAL, `mmap` avaliado |
| Canais/eventos | limitados | bounded, sem acúmulo |

## Regras
1. Nada de alocação por frame no caminho quente da UI (reutilizar buffers, `SmallVec` quando medido).
2. Dados grandes compartilhados por `Arc` (capas, strings de linhas).
3. Todo cache tem limite e política (LRU) e é observável (hit rate em debug).
4. Nenhuma thread mantém a biblioteca inteira em memória; paginação no SQLite.
5. Imagens decodificadas são descartadas após virar textura; limites de dimensão na decodificação.
6. Fila de eventos bounded: consumidor lento não cresce sem limite.

## Vazamentos e estabilidade
- Testes de contagem de alocações em loops (abrir/fechar tela, tocar sequência).
- Soak 24 h com RSS registrado; verificar handles/GDI objects no Windows.
- Desligar threads e liberar stream de áudio no exit; flush do DB.

## Ferramentas
Ver [[Profiling]]. Metas em [[Metas e Métricas]].
