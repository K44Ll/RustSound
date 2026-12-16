---
type: relatorio-agente
agent: "01"
role: UI-UX Designer
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 01 - UI-UX Designer

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Projetar navegação, fluxos e experiência do MVP.

## Descobertas
- O player deve ser "tocar em segundos": busca e Enter como caminho principal.
- Fila visível é previsível; shuffle precisa mostrar a ordem efetiva.
- Primeira utilização: adicionar pasta → scan em segundo plano → já tocável.
- Bandeja/SMTC são parte da UX de uso diário, não "detalhe de sistema".

## Recomendações
- Barra lateral fixa + player inferior persistente + painel de fila alternável.
- Estados vazios/erro/carregamento desenhados desde o início (nunca modais para sucesso).
- Teclado completo com foco visível; atalhos documentados.
- Cortar now playing expandido/letras do MVP.

## Evidências
[[Navegação]], [[Experiência do Usuário]] (padrões de players locais em [[Projetos Semelhantes]]).

## Riscos / Questões abertas
- O quão "Início" é necessário vs. abrir já em Álbuns?
- Como sinalizar troca de fila sem diálogo invasivo?
