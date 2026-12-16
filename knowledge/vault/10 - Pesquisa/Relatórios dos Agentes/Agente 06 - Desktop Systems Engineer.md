---
type: relatorio-agente
agent: "06"
role: Desktop Systems Engineer
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 06 - Desktop Systems Engineer

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Integração legítima com o Windows e caminho para Linux.

## Descobertas
- SMTC (controles de mídia) é o padrão do Windows; souvlaki abstrai, mas sua versão 1.0 está instável segundo o README.
- tray-icon 0.28 e global-hotkey 0.11 são as opções mantidas do ecossistema.
- single-instance está sem release desde 2021 - usar mutex nomeado via windows-rs.
- Instalação: Inno Setup é o caminho mais direto; MSIX fica para depois; assinatura de código é requisito de confiança.

## Recomendações
- MVP: bandeja, SMTC, instância única, atalhos, restauração de janela.
- Pós-MVP: associação de arquivos, auto-update assinado, inicialização automática.
- Isolar tudo em rs-platform.

## Evidências
[[Dependências]], [[ADR-0007 - Integração com Windows]], Microsoft Learn SMTC.

## Riscos / Questões abertas
- Fallback próprio de SMTC pode ser necessário.
