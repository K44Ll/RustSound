---
type: qualidade
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - qualidade
  - casos-de-teste
---
# Casos de Teste

Formato: cenário → esperado. P = prioridade (1 crítico, 2 importante, 3 desejável).

## Áudio e fila
| ID | P | Cenário | Esperado |
|---|---|---|---|
| A-01 | 1 | Tocar FLAC, MP3, WAV, Vorbis, M4A/AAC | Toca; duração correta |
| A-02 | 1 | Fim da faixa com próxima na fila | Próxima inicia; sem gap extra em FLAC/MP3/WAV |
| A-03 | 1 | AAC em M4A em sequência | Documentado: pode haver microsilêncio (não é regressão) |
| A-04 | 1 | Seek repetido rápido durante decode | Última posição vence; sem crash |
| A-05 | 1 | Trocar faixa 20x/s | Sem vazamento; só a última toca |
| A-06 | 1 | Remover dispositivo de áudio em reprodução | Pausa, aviso, recria no padrão |
| A-07 | 1 | Arquivo corrompido no meio da fila | Erro na UI; pula/permite tentar de novo |
| A-08 | 2 | Shuffle ligado/desligado | Ordem exibida é a efetiva; ao desligar, ordem original |
| A-09 | 2 | Repeat lista no fim | Reinicia |
| A-10 | 1 | Scan massivo durante reprodução | Zero underruns |

## Biblioteca e indexação
| ID | P | Cenário | Esperado |
|---|---|---|---|
| L-01 | 1 | Pasta com 1000 arquivos válidos | 1000 indexados; UI nunca congela |
| L-02 | 1 | Scan duas vezes | Sem duplicatas (idempotente) |
| L-03 | 1 | Arquivo removido do disco | Removido após scan/reconcile |
| L-04 | 1 | Arquivo alterado (mtime) | Atualizado, não duplicado |
| L-05 | 1 | Pasta sem permissão | Erro registrado; resto continua |
| L-06 | 1 | Tag vazia/UTF-16 inválida | Fallback; sem panic |
| L-07 | 1 | Cancelar scan no meio | Estado consistente; retomável |
| L-08 | 2 | Nome com emoji/CJK/260+ caracteres | Exibe e toca |
| L-09 | 2 | 100k faixas | Busca p95 dentro da meta |
| L-10 | 1 | Banco corrompido | Detecta, informa, reconstrói |

## Persistência e sessão
| ID | P | Cenário | Esperado |
|---|---|---|---|
| P-01 | 1 | Fechar de forma abrupta (kill) | Banco íntegro (WAL); sessão recupera o que foi salvo |
| P-02 | 1 | Migração de esquema v1→v2 | Dados preservados |
| P-03 | 1 | Config TOML inválido | Padrões + aviso; app abre |
| P-04 | 2 | Playlists reordenadas | Ordem persistida |

## UI e sistema
| ID | P | Cenário | Esperado |
|---|---|---|---|
| U-01 | 1 | Operar todo o MVP só com teclado | Completo; foco visível |
| U-02 | 1 | NVDA: tocar/pausar/próxima/volume | Anunciado corretamente |
| U-03 | 1 | Escala 200% | Sem sobreposição; utilizável |
| U-04 | 1 | Fechar janela | Minimiza para bandeja (se configurado) |
| U-05 | 1 | Segunda instância | Encaminha pedido; não abre outra janela |
| U-06 | 1 | SMTC play/pause/próxima | Reflete estado real |
| U-07 | 2 | Explorer reiniciado | Bandeja volta |
| U-08 | 2 | Tema do sistema muda | UI acompanha |
| U-09 | 1 | Reduzir movimento do sistema | Animações desativadas |

## Soak e caos
- 24 h alternando formatos, playlists e scans: RSS/handles estáveis.
- Injeção de falhas: disco cheio, pasta removida durante scan, clock mudando, suspensão/retomada do Windows.
