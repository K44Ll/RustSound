---
type: dashboard
status: ativo
updated: 2026-12-16
tags: [rustsound, dashboard]
---
# Dashboard

Central de controle do vault. Mantenha esta página curta: ela navega, não duplica.

## Estado agora

| Frente | Estado |
|---|---|
| Código | Desktop com 72 testes e clippy limpo; mobile com núcleo Rust, bindings FRB e UI Flutter |
| Revisão | Rodadas 1–4 executadas; achados residuais em [[Revisão Round 1]] e seguintes; rodada 5 pendente |
| Release | `v1.0.4` beta: Windows + APK Android + código mobile |
| Mobile | [[Port Android - Estado 2026-12-16]] — APK beta com `audio_service`; validação em dispositivo pendente |
| Decisões | GUI (egui) e fonte YouTube aprovadas; ver [[ADRs]] |

## Entradas principais

- [[RustSound]] — visão e índice do projeto
- [[Consolidação do Arquiteto-Chefe]] — conflitos entre relatórios e cortes de escopo
- [[Revisão Round 1]] — achados e status das correções
- [[ADRs]] — decisões técnicas
- [[Roadmap]] · [[Estado do Projeto]]
- [[Port Android - Planejamento]]

## Domínios

| Domínio | Ponto de entrada |
|---|---|
| Produto | [[Visão do Produto]] · [[Escopo do MVP]] · [[Público-Alvo]] |
| UI/UX | [[Design System]] · [[Experiência do Usuário]] · [[Acessibilidade]] |
| Arquitetura | [[Arquitetura Geral]] · [[Estrutura de Módulos]] · [[Concorrência]] |
| Áudio | [[Motor de Áudio]] · [[Reprodução]] · [[Formatos Suportados]] |
| Performance | [[Estratégia de Performance]] · [[Metas e Métricas]] |
| Tecnologias | [[GUI]] · [[Dependências]] · [[Persistência]] · [[Indexação]] |
| Qualidade | [[Estratégia de Testes]] · [[Critérios de Aceitação]] |
| Segurança | [[Segurança]] · [[Privacidade]] |
| Riscos | [[Riscos Técnicos]] · [[Limitações Conhecidas]] |

## Perguntas em aberto

- Gapless e Opus entram no MVP ou ficam para P1?
- Qual o formato final do port Android: casca Flutter + núcleo Rust, ou egui nativo?
- Quando cortamos o próximo release (v1.0.1) e com qual escopo?

## Manutenção

Ver [[Manutenção do Vault]]. Rotina: revisar órfãs e links quebrados a cada rodada de agentes.
