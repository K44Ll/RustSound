---
type: ux
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - ux
---
# Experiência do Usuário

## Objetivo
Um player em que o usuário consegue **tocar algo em segundos** e nunca perde o controle do que está acontecendo, mesmo com uma biblioteca enorme.

## Princípios de UX
1. **Toque para ouvir**: qualquer faixa, duplo clique ou Enter inicia; a fila é previsível.
2. **Estado sempre visível**: faixa atual, progresso e fila visíveis sem esconder a navegação.
3. **Nunca esperar em silêncio**: varredura e buscas mostram progresso e são canceláveis.
4. **Ações reversíveis**: remover da fila/playlist é desfazer-ável; exclusões pedem confirmação.
5. **Teclado primeiro**: tudo acessível sem mouse.
6. **Sem surpresas**: nada modifica arquivos do usuário sem confirmação.

## Primeira utilização
1. Tela de boas-vindas curta (1 parágrafo) + botão "Adicionar pasta de música".
2. Seleção da pasta → varredura em segundo plano com contador (X faixas).
3. Assim que as primeiras faixas chegam, a biblioteca já é navegável e tocável.
4. Sem tutorial modal longo; dicas contextuais descartáveis.

## Fluxos-chave
- **Ouvir agora**: busca → Enter → toca e substitui a fila (com aviso se havia fila) ou "adicionar à fila".
- **Construir fila**: duplo clique + "tocar a seguir" (contexto), reordenar por arrasto e teclado.
- **Playlist**: criar → nomear → adicionar seleção → reordenar.
- **Controle em segundo plano**: bandeja e SMTC funcionam com a janela fechada (minimizada para a bandeja).

## Estados obrigatórios
- **Vazio**: biblioteca vazia (CTA adicionar pasta), busca sem resultado, fila vazia.
- **Carregando**: progresso de varredura com contagem; skeletons apenas onde a espera é real.
- **Erro**: arquivo ilegível (ícone na linha + detalhe no painel), pasta inacessível (aviso persistente), saída de áudio indisponível (banner com alternativas).
- **Feedback**: toast discreto para ações concluídas; nunca modal para sucesso simples.

## Fricções esperadas e mitigação
- Biblioteca gigante → virtualização de listas e busca indexada.
- Tags ruins → agrupamento por álbum/artista com fallback "Desconhecido" e edição futura.
- Muitos controles → agrupar por frequência; atalhos revelados em tooltip.
- Duplo clique acidental → comportamento consistente em toda a aplicação.
