---
type: relatorio-agente
agent: "12"
role: Critical Reviewer (Pré-auditoria)
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 12 - Critical Reviewer (Pré-auditoria)

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Desconfiar das decisões e expor fragilidades antes que virem consenso.

## Teses questionadas
1. **"egui é a escolha óbvia"** - É escolhida por acessibilidade e licença, mas o próprio README admite que faltam recursos e a API muda. Se o design refinado exigir mais do que egui entrega, a troca sai cara. *Critério de decisão*: spike visual com telas reais + medição de RAM/CPU antes de congelar.
2. **"motor próprio de áudio é melhor"** - Controlar o callback é correto, mas escrever fila, devices, gapless e reamostragem é custo real. *Critério*: protótipo mínimo (play/seek/next/gapless) com testes; se o esforço explodir, comparar novamente com rodio.
3. **"sem async"** - Correto hoje; pode virar retrabalho quando chegar rede (scrobbling/updates). *Critério*: manter fronteiras que permitam introduzir um runtime só nos módulos de rede.
4. **"SQLite é óbvio"** - Sim para consultas; mas o usuário não pediu SQL. *Critério*: provar que a busca em 100k com FTS5/LIKE atende a meta.
5. **"metas de performance"** - Todos os números são propostas; não há baseline algum. *Critério*: nenhum release antes de uma linha "Medido" em [[Benchmarks]].
6. **"MVP"** - A lista ainda é grande (biblioteca, fila, playlists, SMTC, bandeja, temas, acessibilidade). *Critério*: cortar o que não impede tocar música.

## Riscos sistêmicos
- Planejamento bonito que nunca vira código: exigir fatias verticais tocáveis cedo.
- Acessibilidade como checklist tardio.
- Licença de GUI (Slint) ou deparas de codecs descobertos tarde.
- Limite de subagentes do ambiente reduzindo revisão independente - registrar como limitação, não como aprovação.

## Questões em aberto
- Quem aprova as decisões propostas?
- Qual máquina real será a referência mínima?
- Aceitamos não ter Opus no MVP?
