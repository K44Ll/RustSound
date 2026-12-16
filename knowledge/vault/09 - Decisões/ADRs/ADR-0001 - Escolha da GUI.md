---
type: adr
id: ADR-0001
aliases: ["ADR-0001 - GUI"]
status: aprovada
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - gui
---
# ADR-0001 - Escolha da GUI

- **Estado**: aprovada pelo usuário em 2026-12-16 (egui). O spike de medição continua pendente e não bloqueia a escolha.
- **Data**: 2026-12-16

## Contexto
Player desktop Windows-first, UI refinada e própria, leveza obrigatória, acessibilidade não opcional, sem WebView/Electron/Chromium. Candidatas: egui/eframe 0.38.1, Slint 1.19.1, iced 0.14.0, GPUI 0.3.0, Xilem 0.5/Freya 0.5.4.

## Problema
Qual GUI melhor equilibra acessibilidade, licença, maturidade, liberdade de design e custo computacional para um player?

## Alternativas e avaliação
| Alternativa | Vantagens | Desvantagens |
|---|---|---|
| **egui/eframe** | AccessKit por padrão; MIT/Apache; muito ativo (0.38.1 em 2026-12-15); pintura totalmente custom; egui_kittest | API em evolução; refinamento visual exige trabalho; imediata (repaint gerenciado) |
| Slint | Declarativa; boa qualidade visual; Figma plugin; ListView virtualizada; reduced motion no Windows | Licença com atribuição ou GPLv3/comercial; bugs de acessibilidade abertos (#15340); MSRV 1.95 |
| iced | MIT; arquitetura Elm clara; wgpu | Sem AccessKit na estável 0.14 (evidência independente) - falha requisito de acessibilidade |
| GPUI | Apache; GPU; projeto do Zed | Jovem; docs/ecossistema menores; a validar |
| Xilem/Freya | Tecnologia moderna | Pré-1.0; ecossistema pequeno; risco alto |

## Impactos
- Positivo: acessibilidade testável desde cedo; liberdade visual; licença simples; testes de UI.
- Negativo: mais esforço de design de widgets próprios; atualizações que quebram API exigem disciplina de versão.
- Reversível? A UI é isolada em rs-ui, mas reescrever telas seria custoso - decisão é cara de reverter.

## Decisão
Adotar **egui/eframe 0.38.x** no MVP, com spike de medição (RAM/CPU/inicialização na máquina mínima) antes de congelar.

## Aprovação
- **Aprovado por:** usuário do projeto
- **Data:** 2026-12-16
- **Escopo da aprovação:** usar egui/eframe como GUI do RustSound. Metas de performance e o spike continuam sendo critérios de verificação, não condições da escolha.

## Justificativa
Única candidata madura com acessibilidade nativa já na versão estável, licença permissiva e liberdade total de identidade visual. Slint é a reserva se o spike mostrar problemas visuais/acessibilidade insuperáveis. iced está fora até integrar AccessKit. Nenhum número de performance foi usado como evidência - será medido.

## Consequências
- Pinar versão e planejar migrações.
- Widgets próprios anotados para AccessKit.
- Se o spike falhar nas metas, reabrir esta ADR com dados.
