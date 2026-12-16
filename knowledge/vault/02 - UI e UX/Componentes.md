---
type: design
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - design
  - componentes
---
# Componentes

Catálogo mínimo do MVP, com estados e papel acessível esperado. Implementação na GUI escolhida em [[ADR-0001 - Escolha da GUI]].

## Estrutura
| Componente | Descrição | Papel acessível | Estados |
|---|---|---|---|
| AppShell | Janela: barra superior, lateral, conteúdo, player | window | - |
| SidebarNav | Seções com ícone+rótulo, indicador de ativo | navigation/list | normal, hover, foco, ativo |
| TopBar | Navegação histórico + busca + tema | toolbar | - |
| SearchField | Busca com debounce | textbox | vazio, foco, preenchido, carregando |
| PlayerBar | Controles de transporte, progresso, volume | group | tocando, pausado, sem faixa |
| ProgressSlider | Seek acessível por teclado | slider | normal, foco, arrastando |
| VolumeControl | Volume + mute | slider/button | normal, mudo |
| QueuePanel | Lista da fila reordenável | list | vazia, com itens, arrastando |
| TrackRow | Linha virtualizada: número, título, artista, álbum, duração | listitem | normal, hover, selecionado, tocando, erro |
| AlbumCard / ArtistRow | Entradas de navegação | link/button | normal, foco |
| PlaylistHeader | Capa, nome, contagem, ações | group | - |
| EmptyState | Ilustração leve + texto + CTA | status | - |
| Toast | Feedback transitório (não modal) | status (live) | info, sucesso, erro |
| Dialog | Confirmação/entrada | dialog | - |
| ContextMenu | Ações de faixa/álbum/playlist | menu | - |
| ScanProgress | Progresso de varredura cancelável | progressbar | varrendo, concluído, erro |

## Regras de composição
- TrackRow é o componente mais crítico: virtualizado, estável com 100k itens, com foco de teclado e ação Enter/duplo clique.
- Todo botão-ícone tem tooltip + nome acessível.
- Toasts não roubam foco; erros persistentes vão para banners.
- O player inferior nunca desaparece durante a navegação.

## Fora do MVP
Equalizador gráfico, letras, visualizador, editor de tags, temas personalizados.
