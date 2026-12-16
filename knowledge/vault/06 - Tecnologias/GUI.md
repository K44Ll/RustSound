---
type: tecnologia
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - gui
  - decisao
---
# GUI

## Requisitos de avaliação
Aparência refinada e personalizável · desempenho/leveza · acessibilidade real · Windows/DPI · maturidade e manutenção · licença · documentação/ecossistema · testabilidade · facilidade de manter listas virtualizadas e player persistente.

## Estado das candidatas (dados de 2026-12-16)
| Biblioteca | Versão | Licença | Acessibilidade (evidência) | Notas |
|---|---|---|---|---|
| **egui/eframe** | 0.38.1 | MIT/Apache-2.0 | AccessKit habilitado por padrão no eframe; UIA no Windows | Imediata; renderer wgpu padrão desde 0.34, glow disponível; README admite API em evolução |
| **Slint** | 1.19.1 | GPL-3.0 **ou** Royalty-free 2.0 (com atribuição) **ou** comercial | AccessKit no backend winit; feature accessibility ligada por padrão; bugs abertos (ex.: #15340) | Declarativa, boa qualidade visual, Figma import, MSRV 1.95 |
| **iced** | 0.14.0 | MIT | **Sem AccessKit na versão estável** (múltiplas fontes independentes) | Elm-arch; wgpu; acessibilidade em PR/fork |
| **GPUI** | 0.3.0 | Apache-2.0 | Menciona acessibilidade nos docs; a validar | Framework do Zed; jovem no crates.io |
| **Xilem/Freya** | 0.5.0 / 0.5.4 | Apache-2.0 / MIT | A validar | Pré-1.0, ecossistema pequeno |

Nenhum número de RAM/CPU/inicialização foi medido - serão obtidos em spike ([[Metas e Métricas]]).

## Critérios decisivos
1. **Acessibilidade não é opcional** (briefing + [[Acessibilidade]]): iced está fora até integrar AccessKit; Slint tem base mas defeitos conhecidos; egui tem a integração mais madura hoje.
2. **Licença**: egui dispensa análise de atribuição; Slint exige AboutSlint/atribuição pública ou GPLv3 (fato das licenças oficiais).
3. **Identidade própria**: pintura totalmente customizável é viável em egui; Slint também permite estilização, mas o layout declarativo fixa mais o modelo mental.
4. **Listas grandes**: egui tem virtualização simples (ScrollArea::show_rows); Slint tem ListView virtualizada nativa.
5. **Testabilidade**: egui_kittest (0.38.1) expõe a árvore AccessKit; Slint tem testing backend.

## Decisão proposta ([[ADR-0001 - Escolha da GUI]])
**egui/eframe 0.38** para o MVP.

Justificativa: melhor equilíbrio entre acessibilidade disponível hoje, licença permissiva, maturidade/atividade e liberdade de design; a arquitetura imediata se adapta bem a um player com estado mutável (posição, fila) e repaint sob demanda (CPU ocioso ~0 se não houver animação contínua).

Riscos: refinamento visual exige mais trabalho do que em Slint; API muda entre versões (mitigar: pin de versão e atualização consciente); acessibilidade ainda tem lacunas de widgets específicos (mitigar com testes NVDA/Narrator e widgets próprios anotados).

## Alternativa de reserva
Slint, se o spike mostrar que a qualidade visual/alinhamento de texto ou acessibilidade de egui for insuficiente - reavaliar com evidência, não por preferência.

## Em aberto
- Renderer inicial: wgpu (padrão) vs glow - medir RAM/CPU/inicialização na máquina mínima.
- Fonte: sistema vs embutida.
