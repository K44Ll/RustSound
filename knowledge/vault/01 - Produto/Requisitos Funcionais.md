---
type: requisitos
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - produto
  - requisitos
---
# Requisitos Funcionais

Prioridade MoSCoW. "MVP" = obrigatório na primeira versão utilizável; o restante ver [[Escopo do MVP]].

## Biblioteca
| ID | Requisito | Prioridade |
|----|-----------|-----------|
| RF-01 | Adicionar/remover pastas de música monitoradas | MVP |
| RF-02 | Varrer pastas e ler metadados (título, artista, álbum, faixa, duração, gênero, ano) e capa embutida | MVP |
| RF-03 | Indexação incremental: detectar arquivos novos, alterados e removidos sem reindexar tudo | MVP |
| RF-04 | Navegar por Álbuns, Artistas e Faixas; ver detalhe do álbum/artista | MVP |
| RF-05 | Busca instantânea por título/artista/álbum/arquivo | MVP |
| RF-06 | Ordenação e filtros simples na lista de faixas | MVP |
| RF-07 | Tocar arquivo individual "abrir com" a partir do Explorer | Pós-MVP (associação) |
| RF-08 | Múltiplas bibliotecas/raízes | Pós-MVP |

## Reprodução
| ID | Requisito | Prioridade |
|----|-----------|-----------|
| RF-10 | Play/pause, anterior/próximo, seek, volume, mute | MVP |
| RF-11 | Fila de reprodução com adicionar, remover, reordenar, tocar agora/próximo | MVP |
| RF-12 | Modos shuffle e repeat (off/lista/faixa) preservando a fila visível | MVP |
| RF-13 | Transição entre faixas sem silêncio adicional (gapless quando o formato permitir) | MVP (qualidade) |
| RF-14 | Controle de reprodução pelo SMTC e teclas de mídia | MVP |
| RF-15 | Retomar sessão anterior (faixa/fila/posição) ao reabrir | MVP |
| RF-16 | Crossfade | Futuro |
| RF-17 | Equalizador e ReplayGain | Pós-MVP |
| RF-18 | Velocidade de reprodução (podcasts) | Não fazer no MVP |

## Playlists
| ID | Requisito | Prioridade |
|----|-----------|-----------|
| RF-20 | Criar/renomear/excluir playlist; adicionar/remover/reordenar faixas | MVP |
| RF-21 | Importar/exportar M3U/M3U8 | Pós-MVP |
| RF-22 | Playlists inteligentes por regra | Futuro |

## Aplicação
| ID | Requisito | Prioridade |
|----|-----------|-----------|
| RF-30 | Bandeja do sistema com menu (mostrar/ocultar, controles, sair) | MVP |
| RF-31 | Instância única; "abrir com" encaminha para a instância existente | MVP |
| RF-32 | Configurações: pastas, tema, dispositivo de saída, atalhos | MVP |
| RF-33 | Tema claro/escuro seguindo o sistema, com sobreposição manual | MVP |
| RF-34 | Atalhos de teclado completos e documentados | MVP |
| RF-35 | Inicialização automática opcional | Pós-MVP |
| RF-36 | Atualização automática assinada | Pós-MVP |
| RF-37 | Letras sincronizadas | Futuro |
| RF-38 | Scrobbling (opt-in) | Futuro |

## Regras de negócio
- RustSound **nunca** altera os arquivos de áudio do usuário no MVP (somente leitura).
- Nenhuma conexão de rede sem ação explícita do usuário ([[ADR-0009 - Privacidade e rede]]).
- A UI nunca bloqueia durante indexação ou I/O de áudio.
