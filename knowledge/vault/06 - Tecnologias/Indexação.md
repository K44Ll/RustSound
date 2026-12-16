---
type: tecnologia
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - indexacao
---
# Indexação

## Objetivo
Manter a biblioteca sincronizada com o disco sem travar a UI nem a reprodução, escalando a 100k+ faixas.

## Pipeline
    Pasta → walkdir (paralelizável) → extensões suportadas →
    rayon: lofty (metadados+capa) → lote (ex.: 500) →
    transação SQLite → evento IndexBatch → UI atualiza

## Incremental
- Critério de mudança: (tamanho, mtime) por caminho; `last_seen_scan` marca presença.
- Arquivos não vistos na varredura completa → removidos do índice (após confirmação da varredura terminar sem erro crítico).
- `notify` 9 com debounce (ex.: 2 s) enfileira eventos; nunca indexa dentro do callback do watcher.
- Reindexação sob demanda por pasta/arquivo (contexto "recarregar").

## Casos difíceis
| Caso | Tratamento |
|---|---|
| Pasta inacessível/permissão | Registrar erro, continuar, aviso persistente |
| Symlinks/junctions | Não seguir por padrão (evitar loops); opção futura |
| Arquivo corrompido | Registrar motivo, seguir; aparece em "não indexados" |
| Arquivo alterado durante leitura | mtime antes/depois; se mudou, re-enfileirar |
| Duplicados | Mesmo conteúdo só detectável por hash (pós-MVP); por enquanto listar por caminho |
| Biblioteca gigante | Lotes, commits periódicos, progresso com contagem, cancelável |
| Rede/NAS lento | Timeout e erro por arquivo; não bloquear a fila |
| Nome Unicode longo | Caminhos via `Path` (UTF-16 no Windows), exibição tolerante |
| Pasta removida com o app fechado | Reconcile no próximo scan completo |

## Agendamento
- Scan completo: ao adicionar pasta, ao abrir se a pasta está "suja", ou manual.
- Incremental: watcher enquanto aberto + reconcile rápido no início (opcional).
- Prioridade: interação do usuário > scan incremental > scan completo.
- Pool de rayon limitado (ex.: núcleos-1) para não competir com áudio/UI.

## Eventos para a UI
ScanStarted(folder), ScanProgress(found, indexed, errors), IndexBatch(ids), ScanFinished(summary), ScanError(folder, motivo).

## Testes
- Biblioteca sintética de N arquivos (gerados) com tags válidas/inválidas.
- Idempotência: dois scans seguidos não duplicam linhas.
- Cancelamento no meio: estado consistente.
- Comparação de contagem com o disco.
