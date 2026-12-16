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
| Código | Walking skeleton compilando; 64 testes; clippy limpo |
| Revisão | [[Revisão Round 1]] — 9 de 10 relatórios recebidos, achados em correção |
| Release | `v1.0.0` Windows publicado; próximo release após a rodada 2 |
| Mobile | [[Port Android - Planejamento]] — arquitetura decidida, build bloqueado por SDK |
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
