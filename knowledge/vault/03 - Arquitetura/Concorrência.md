---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
  - concorrencia
---
# Concorrência

## Princípio
Threads dedicadas com papéis claros e canais tipados. Sem async runtime no MVP ([[ADR-0004 - Concorrência]]).

## Mapa de threads
| Thread | Papel | Regras |
|---|---|---|
| Main / UI | egui, eventos de janela, bandeja | Nunca faz I/O de disco, DB ou espera longa |
| Áudio callback (cpal/WASAPI) | Consome ring buffer, aplica ganho/mix | Tempo real: sem alocação, lock, I/O, log ou panic |
| Controle de áudio | Processa comandos, abre decoders, gerencia fila, publica eventos | Pode bloquear (I/O), nunca segura lock usado pelo callback |
| Decode/prefetch (1-2) | Decodifica a faixa atual e a próxima, preenche o ring buffer | Backpressure pelo ring buffer; cancelar ao trocar faixa |
| Coordenação da biblioteca | Recebe comandos, agenda scans, aplica lotes no banco | Único dono da conexão de escrita |
| Pool de indexação (rayon) | Leitura de metadados/tags em paralelo | Puro, sem DB, sem UI |
| Watcher (notify) | Eventos do sistema de arquivos, com debounce | Só enfileira; não indexa |
| Plataforma | Bombeia mensagens da bandeja/SMTC/atalhos | Integrada ao loop da UI quando exigido pelo SO |

## Regras invioláveis
1. O callback de áudio jamais bloqueia; se precisar de dado, usa try_recv/atomics/ring buffer.
2. A thread principal jamais espera por DB, disco ou áudio; tudo é assíncrono via eventos.
3. O banco tem um único escritor (coordenação); leituras podem usar conexões separadas em WAL.
4. Nenhum `Mutex` compartilhado entre callback e restante; se inevitável, `try_lock` com fallback.
5. Panics em threads de serviço não derrubam o app: são capturados, logados e a thread é reiniciada ou o app notifica.
6. Desligamento: `AtomicBool` de cancelamento + join com timeout; flush do banco garantido.

## Prioridade e tempo real no Windows
- Considerar MMCSS (`AvSetMmThreadCharacteristics`) para o callback - requisito a validar em spike; nunca elevar prioridade a `Realtime` de forma cega.
- Buffer de saída configurável (padrão ~1024-2048 amostras); o usuário avançado pode ajustar se houver glitches.

## Backpressure
- Ring buffer dimensionado em ~250-500 ms de áudio: absorve picos de decodificação sem latência perceptível de controle (volume é atômico, não depende do buffer).
- Fila de indexação limitada; milhões de arquivos processados em lotes com commits periódicos.

## Testes de concorrência
- Loom para estruturas próprias críticas (se houver).
- Testes com buffers pequenos e troca de faixa agressiva para expor races.
- Soak test de 24 h.
