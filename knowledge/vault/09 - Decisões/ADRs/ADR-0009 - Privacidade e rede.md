---
type: adr
id: ADR-0009
status: aceita
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - privacidade
---
# ADR-0009 - Privacidade e rede

- **Estado**: aceita (decisão do briefing)
- **Data**: 2026-12-16

## Contexto
O produto é local-first e o briefing proíbe telemetria/serviços sem justificativa.

## Problema
O app pode acessar a rede por padrão?

## Alternativas consideradas
- **Nunca por padrão (opt-in explícito)**: respeita o princípio de privacidade como padrão.
- Verificação de update automática: consulta anônima, opt-in/opt-out claro quando existir.
- Scrobbling/serviços: só opt-in com consentimento informado.

## Impactos
Alguns recursos futuros exigem rede; eles ficam condicionados ao consentimento.

## Decisão
Nenhuma conexão de rede no uso normal. Qualquer recurso online futuro é opt-in, desligado por padrão, documentado.

## Justificativa
Privacidade como padrão é princípio do projeto, não recurso opcional.

## Consequências
Verificável em teste (monitor de rede no critério de aceitação). Ver [[Privacidade]].
