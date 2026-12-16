---
type: ux
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - ux
  - navegacao
---
# Navegação

## Arquitetura de informação
Barra lateral fixa (seções) + área principal + player inferior persistente + painel de fila (alternável à direita).

    ┌─────────────────────────────────────────────┐
    │ Barra superior: [←][→]  busca…     [tema]    │
    ├──────────────┬──────────────────────────────┤
    │ Biblioteca   │  Conteúdo da seção           │
    │ Início       │  (lista/grid virtualizado)   │
    │ Álbuns       │                              │
    │ Artistas     │                              │
    │ Faixas       │                              │
    │ Playlists    │                              │
    │ Fila         │                              │
    ├──────────────┴──────────────────────────────┤
    │ ◀◀  ▶  ▶▶   capa  título/artista   ━━●━━  🔊 │
    └─────────────────────────────────────────────┘

## Seções do MVP
| Seção | Objetivo | Essencial? |
|---|---|---|
| Início | Retomar sessão, recentes, acesso rápido | Sim (simples) |
| Álbuns | Grid com capa, abrir detalhe | Sim |
| Artistas | Lista agrupada, abrir detalhe | Sim |
| Faixas | Lista completa ordenável/filtrável | Sim |
| Playlists | Coleções do usuário | Sim |
| Fila | Ver/reordenar o que toca a seguir | Sim |
| Busca | Resultados por entidade | Sim |
| Configurações | Pastas, tema, áudio, atalhos | Sim |
| Now Playing expandido | Capa grande, letras futuras | Pós-MVP |

## Teclado (proposta)
- Space: play/pause · Ctrl+→/←: próxima/anterior · →/←: seek ±5 s · ↑/↓: volume · M: mute.
- Ctrl+F ou /: busca · Ctrl+Q: sair · Ctrl+,: configurações.
- Enter: tocar seleção · Shift+Enter: tocar a seguir · Delete: remover da fila/playlist.
- Navegação em listas com setas, Home/End, PageUp/PageDown; foco visível sempre.

## Regras
- A fila é o estado visível da reprodução, mesmo com shuffle (mostra a ordem efetiva).
- Voltar/avançar no histórico de navegação como um navegador (sem alterar a reprodução).
- Fechar a janela = minimizar para bandeja (configurável); sair é explícito.
- Diálogos são modais apenas quando bloqueiam decisão; preferir painéis laterais.
