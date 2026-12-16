---
type: acessibilidade
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - acessibilidade
---
# Acessibilidade

Requisito, não recurso opcional. Base: WCAG 2.2 AA, Windows UI Automation (UIA), teclado completo.

## Evidências sobre as GUIs (2026-12-16)
- **egui 0.38**: integra AccessKit por padrão no eframe; expõe UIA no Windows ([[GUI]]).
- **Slint 1.19**: backend winit com feature accessibility habilitada por padrão via AccessKit; porém há defeitos conhecidos, ex.: Switch não focável por teclado via UIA (issue #15340).
- **iced 0.14**: sem AccessKit na versão estável (múltiplas fontes independentes) - falha o requisito de acessibilidade para o MVP.
- Leitores de tela reais (NVDA, Narrator) devem ser testados - nenhuma GUI está "pronta" apenas por usar AccessKit.

## Requisitos de projeto
### Teclado e foco
- Toda ação acessível por teclado; foco visível (anel 2 px) e ordem lógica.
- Atalhos globais e locais documentados ([[Navegação]]); ```no conflito com IME: texto em edição consome teclas antes dos atalhos.
- Listas virtualizadas mantêm o foco ao rolar; modais prendem o foco e o devolvem ao fechar.

### Leitores de tela
- Nomes acessíveis em todos os controles; papéis corretos (botão, slider, listitem, progressbar).
- Anúncio de mudança de faixa via live region/status (sem interromper o usuário).
- Tempo/progresso expostos como valores, não apenas visual.

### Visão
- Contraste AA verificado em [[Design System]]; nunca só cor para estado.
- Escala de UI 100-200% e fontes escaláveis sem quebra de layout.
- Alto contraste: respeitar o tema do sistema ou mapa dedicado.
- Respeitar "reduzir movimento" (efeitos opcionais).

### Cognição
- Linguagem direta; erros explicam o que fazer; ações destrutivas confirmadas e reversíveis quando possível.

## Como testar
- Inspect/Accessibility Insights para a árvore UIA.
- NVDA e Narrator em cenários: abrir app, varrer pasta, buscar, tocar, pausar, próxima, ajustar volume, criar playlist, reordenar fila.
- Apenas teclado, do início ao fim, com o mouse desconectado.
- Testes automatizados de UI quando a GUI permitir (egui_kittest expõe a árvore AccessKit).

## Checklist de aceitação (MVP)
- [ ] Todas as funções do MVP executáveis apenas com teclado.
- [ ] Nomes/papéis corretos nos controles do player e das listas.
- [ ] Contraste AA nos dois temas.
- [ ] UI utilizável a 200% de escala.
- [ ] Redução de movimento respeitada.
- [ ] Sessão de teste com NVDA e Narrator registrada.
