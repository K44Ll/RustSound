---
type: riscos
status: vivo
updated: 2026-12-16
tags:
  - rustsound
  - riscos
---
# Riscos Técnicos

Probabilidade e impacto qualitativos (Baixa/Média/Alta), até existirem dados.

| # | Risco | Prob. | Impacto | Mitigação | Área |
|---|---|---|---|---|---|
| R1 | egui não atingir o refinamento visual/UX desejado | Média | Alto | Spike de UI cedo; design tokens; fallback Slint com evidência | UI |
| R2 | Lacunas de acessibilidade na GUI escolhida | Média | Alto | Testes NVDA/Narrator desde a Fase 4; widgets anotados; checklist | Acessibilidade |
| R3 | Underruns/glitches de áudio sob carga | Média | Alto | Ring buffer, callback puro, teste de estresse com scan, buffer ajustável | Áudio |
| R4 | Codecs populares não suportados (Opus/HE-AAC) | Alta | Médio | Comunicação clara; melhor-esforço; adaptador opcional futuro | Áudio |
| R5 | Integração Windows (SMTC/bandeja/instalador) subestimada | Média | Alto | rs-platform isolado; spike com souvlaki/windows-rs; instalador simples primeiro | Plataforma |
| R6 | Biblioteca grande degradar UI/busca | Média | Alto | Virtualização, índices, FTS5 avaliado, benchmark 100k | Performance |
| R7 | Escopo inflado (EQ, plugins, sync antes do MVP) | Alta | Alto | [[ADR-0008 - Escopo do MVP]]; critério de corte | Produto |
| R8 | Arquitetura de áudio própria custar mais que o previsto | Média | Médio | Começar pelo mínimo (play/seek/next), testes simulados | Engenharia |
| R9 | Corrupção do banco local | Baixa | Alto | WAL, transações, integridade, reconstrução a partir de arquivos | Persistência |
R10 | Dependências instáveis/abandonadas (ex.: single-instance, souvlaki 1.0) | Média | Médio | cargo-deny/audit, alternativas via windows-rs, revisão anual | Dependências |
| R11 | Assinatura de código/auto-update complexos e caros | Média | Médio | Pós-MVP; instalador assinado desde cedo | Release |
| R12 | Metas de performance irreais geram frustração | Média | Médio | Metas separadas de medições; baseline antes de prometer | Performance |
| R13 | Acessibilidade tratada como afterthought | Média | Alto | Requisito de aceitação no MVP | Acessibilidade |
| R14 | Limitação de capacidade de subagentes no ambiente | Alta | Baixo | Relatórios consolidados pelo arquiteto; revisão independente quando possível | Processo |

## Riscos que exigem decisão do usuário
- R1: aprovar seguir com egui mesmo com risco visual, ou exigir spike comparativo antes?
- R4: aceitar não suportar Opus no MVP?
- R11: quando investir em assinatura de código?

Ver também [[Limitações Conhecidas]].
