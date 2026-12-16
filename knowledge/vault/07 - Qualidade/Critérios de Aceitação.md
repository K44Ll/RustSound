---
type: qualidade
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - qualidade
  - aceitacao
---
# Critérios de Aceitação

Definition of Done do MVP. Todos devem ser verdadeiros antes da v1.0 interna.

## Funcional
- [ ] Adicionar pasta, varrer 10k faixas e navegar enquanto escaneia.
- [ ] Buscar, tocar, pausar, próxima/anterior, seek, volume, mute.
- [ ] Fila: adicionar, remover, reordenar, tocar a seguir; shuffle/repeat consistentes.
- [ ] Criar playlist, adicionar/remover/reordenar, persistir após reiniciar.
- [ ] Retomar sessão após reiniciar (pausado).
- [ ] Bandeja, SMTC e teclas de mídia funcionando.
- [ ] Instância única.
- [ ] Tema claro/escuro seguindo o sistema.

## Qualidade e confiabilidade
- [ ] Nenhum crash nos cenários de [[Casos de Teste]] prioridade 1.
- [ ] Banco corrompido recuperado sem perda da biblioteca (reconstruível).
- [ ] Soak de 24 h aprovado.
- [ ] Fuzz de parsers executado sem falhas conhecidas abertas.

## Performance (com base em [[Metas e Métricas]])
- [ ] Baseline medido e registrado em [[Benchmarks]].
- [ ] Nenhuma meta classificada como "Medido - falhou" entra no release sem decisão registrada.
- [ ] CPU ocioso dentro da meta na máquina esperada.

## Acessibilidade
- [ ] Checklist de [[Acessibilidade]] completo.
- [ ] Sessão NVDA + Narrator documentada.

## Segurança e privacidade
- [ ] Sem conexões de rede no uso normal (verificável com monitor de rede).
- [ ] cargo-audit/deny limpos (sem advisories conhecidos não mitigados).
- [ ] Instalador assinado e verificado.

## Documentação
- [ ] ADRs das decisões do MVP atualizadas (aceitas/rejeitadas com motivo).
- [ ] Guia do usuário mínimo e atalhos documentados.
- [ ] Limitações conhecidas publicadas ([[Limitações Conhecidas]]).
