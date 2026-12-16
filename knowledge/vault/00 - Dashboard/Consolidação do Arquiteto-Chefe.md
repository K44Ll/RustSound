---
title: Consolidação do Arquiteto-Chefe
project: RustSound
status: proposta
date: 2026-12-16
tags: [rustsound, consolidacao, decisoes]
---

# Consolidação do Arquiteto-Chefe

> Esta nota é o ponto de reconciliação. Ela não substitui os relatórios dos agentes: registra o que foi aceito, o que foi alterado e o que depende de aprovação humana.

## 1. Material consolidado

- 12 relatórios de especialistas em `10 - Pesquisa/Relatórios dos Agentes/`.
- Notas de produto, UI/UX, arquitetura, áudio, performance, tecnologia, qualidade e segurança no vault.
- ADRs em `09 - Decisões/ADRs/`, indexados em [[ADRs]].

## 2. Conflitos encontrados e resolução proposta

| # | Conflito | Fontes | Resolução proposta |
|---|---|---|---|
| C-01 | GUI não decidida | Agentes 03, 08, 09, 12 | **egui** proposta (acessibilidade nativa + licença + teste); **Slint** alternativa; **iced** fora do MVP. Aprovar só após spike de 1 dia. [[ADR-0001 - Escolha da GUI]] |
| C-02 | Escalas de biblioteca: 12k, 50k, 100k, 1M | Agentes 01, 07, 03, 08 | **100k faixas = escala oficial p95**; 1M só como stress; 12k é persona, não teto de teste. |
| C-03 | Identidade de faixa e relink | Agentes 03, 07, 08 | SQLite é fonte da verdade; `TrackId` inteiro; caminho canônico único; relink por volume serial + file ID quando disponível, hash como fallback. **Falta ADR próprio.** |
| C-04 | Orçamento de RAM inconsistente | Agente 03, Agente 12 | As metas de RAM são **placeholders** até um modelo único (linha × páginas de cache) ou medição. Não usar como gate. |
| C-05 | MVP grande demais | Agentes 07, 01, 12 | Cortes da §3. |
| C-06 | Áudio/decoders e licença de AAC | Agentes 04, 07, 10, 12 | cpal + Symphonia. AAC/M4A só com revisão jurídica e, no Windows, Media Foundation; senão P1. Opus exige spike. |
| C-07 | Windows 10 vs 11 | Agentes 07, 08, 12 | Proposta: **Windows 11 suportado no 1.0**; Windows 10 "melhor esforço sem garantia". Decisão de produto. |
| C-08 | Gapless no MVP? | Agentes 01, 07, 08, 12 | **Projetar para gapless, não bloquear o MVP nele.** Vira P1 com teste determinístico. MP4/AAC não têm gapless no Symphonia. |
| C-09 | Bandeja, mini player, SMTC | Agentes 01, 06, 07, 12 | **SMTC = MVP** (é o caminho das teclas de mídia). **Fechar = sair** no MVP; bandeja completa e mini player = P1. |
| C-10 | M3U importar/reordenar | Agentes 01, 07, 10, 12 | **Exportar M3U = MVP**; importar com parser fuzzado = P1; reordenar por teclado = P1. |
| C-11 | Gates de performance em CI hospedado | Agentes 03, 08, 12 | CI: microbenchmarks e alocações. Startup/cold start só em máquina dedicada, mediana N≥10. |
| C-12 | Excesso de ferramentas antes do código | Agentes 03, 08, 12 | Início: nextest + proptest + insta + um harness de UI. Fuzz, mutants, Miri e soak no alpha. |
| C-13 | WASAPI real fora dos testes | Agentes 08, 12 | Máquina física de referência no loop semanal + checklist de dispositivos com dono. |
| C-14 | Desenvolvimento Linux × produto Windows | Agente 12 | Core e DB compilam/testam em Linux; UI e plataforma exigem CI Windows + VM Windows para o manual. Documentar no README. |
| C-15 | Métricas de produto × privacidade | Agentes 07, 10, 12 | Sem telemetria por padrão: entrevistas de beta + telemetria opt-in mínima com prévia, se houver. |
| C-16 | Planejamento sem timebox | Agente 12 | **Walking skeleton em 2 semanas** após aprovação: janela, abrir pasta, listar, tocar 1 arquivo. E prazo para congelar decisões. |

## 3. Cortes propostos no MVP (vs.relatório 07)

Saem do MVP e vão para P1:
- mini player e bandeja completa;
- importação M3U e reordenação de playlist;
- gapless como critério de aceite;
- equalizador, letras, scrobbling, visualizações (já estavam fora);
- múltiplas bibliotecas nomeadas e temas além de claro/escuro.

Permanecem no MVP: biblioteca com pastas, indexação incremental, reprodução dos formatos acordados, fila, busca, playlists simples, exportação M3U, SMTC/teclas de mídia, tema claro/escuro, instalador assinado, acessibilidade de teclado + leitor de tela nos fluxos principais.

## 4. Decisões que exigem aprovação humana antes da implementação

1. **GUI** (egui proposta) e autorização do spike.
2. **Formatos do MVP** e revisão jurídica do AAC.
3. **Windows 11-only** ou manter Windows 10.
4. **Escopo congelado do MVP** da §3.
5. **Licença do projeto** (proposta: MIT OR Apache-2.0).
6. **Timebox e walking skeleton.**

## 5. O que não é decisão ainda

- Nenhum número de performance foi medido.
- Nenhum spike foi executado.
- Nenhum ADR está aprovado.

## 6. Links

- [[RustSound]] · [[Estado do Projeto]] · [[Roadmap]]
- [[ADRs]] · [[Riscos Técnicos]] · [[Escopo do MVP]]
