---
type: roadmap
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - roadmap
---
# Roadmap

Roadmap em fases, sujeito a aprovação. Nenhuma fase de implementação começou.

## Fase 0 — Planejamento (atual)
Pesquisa, comparação de tecnologias, arquitetura, UI/UX, metas de performance, escopo do MVP, riscos e ADRs. Critério de saída: aprovação das decisões propostas.

## Fase 1 — Fundação técnica
Workspace, erros, logging, persistência inicial (SQLite + configurações TOML), modelos de domínio e canais UI↔serviços. Sem features visíveis.

## Fase 2 — Núcleo de áudio
Saída cpal, decodificação Symphonia, fila de reprodução, seek, volume, gapless quando suportado, eventos de estado. Testável sem UI.

## Fase 3 — Biblioteca e indexação
Varredura de pastas, leitura de metadados/capas, banco incremental, busca/filtros, atualização em segundo plano sem bloquear UI.

## Fase 4 — Interface MVP
Janela principal, navegação (biblioteca/álbuns/artistas/faixas/playlists/fila), player inferior, busca, configurações, temas claro/escuro, teclado e acessibilidade.

## Fase 5 — Integração Windows e empacotamento
Bandeja, SMTC, instância única, atalhos globais, associação de arquivos, instalador e assinatura de código.

## Fase 6 — Endurecimento e release
Medições de performance, soak tests, fuzzing de parsers, revisão de segurança, acessibilidade com NVDA/Narrator e critérios de aceitação.

## Pós-MVP
Equalizador, ReplayGain, letras, scrobbling opt-in, temas adicionais, crossfade, múltiplas bibliotecas. Ver [[Escopo do MVP]].

## Dependências entre fases
- Fase 2 depende da definição de [[Concorrência]] e do contrato em [[Comunicação Interna]].
- Fase 3 depende do esquema de [[Persistência]] e da estratégia de [[Indexação]].
- Fase 4 depende da escolha em [[ADR-0001 - Escolha da GUI]] e do [[Design System]].
- Fase 5 depende de [[ADR-0007 - Integração com Windows]].
- Fase 6 valida as metas de [[Metas e Métricas]] com resultados efetivamente medidos.
