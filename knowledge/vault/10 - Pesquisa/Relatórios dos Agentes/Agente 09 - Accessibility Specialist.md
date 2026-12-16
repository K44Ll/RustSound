---
type: relatorio-agente
agent: "09"
role: Accessibility Specialist
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 09 - Accessibility Specialist

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Garantir acessibilidade desde o design, não como opcional.

## Descobertas
- egui integra AccessKit por padrão no eframe; Slint expõe AccessKit no winit mas tem bugs abertos (ex.: #15340); iced 0.14 não tem AccessKit na estável.
- Usar AccessKit não basta: NVDA/Narrator precisam testar papéis, nomes e foco.
- Contraste dos dois temas propostos atende AA (calculado); estado não pode depender só de cor.

## Recomendações
- Teclado completo, foco visível, listas virtualizadas que mantêm foco, modais com armadilha de foco.
- Escala 100-200%, alto contraste, redução de movimento.
- Checklist de aceitação no MVP; testes manuais documentados.

## Evidências
[[Acessibilidade]], [[Design System]].

## Riscos / Questões abertas
- Widgets próprios precisam de anotações AccessKit corretas - revisão dedicada.
