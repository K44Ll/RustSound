---
type: relatorio-agente
agent: "04"
role: Audio Engineer
status: consolidado pelo arquiteto-chefe
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - agente
---
# Agente 04 - Audio Engineer

> [!warning] Origem
> Relatório consolidado pelo arquiteto-chefe a partir da pesquisa própria desta sessão, porque o ambiente atingiu o limite de subagentes. Não é uma análise independente. Revisão independente pendente.

## Missão
Comparar bibliotecas e desenhar o motor de áudio independente da GUI.

## Descobertas
- Symphonia 0.6.1 cobre FLAC/MP3/WAV/Vorbis/ALAC e AAC-LC; Opus e HE-AAC não estão completos; AAC não tem gapless.
- rodio 0.23 decodifica dentro do callback do CPAL (código-fonte verificado) - inadequado como núcleo.
- cpal 0.18 usa WASAPI no Windows e exige callback leve; Rubato resolve reamostragem.
- Lofty 0.26 é adequado para o indexador; escrita de tags fica fora do MVP.

## Recomendações
- Motor sobre cpal + Symphonia + Rubato, ring buffer rtrb, prefetch/gapless lógico, comandos/eventos.
- Backend simulado para testes; limites de recurso e fuzz nos parsers.

## Evidências
[[Motor de Áudio]], [[Decodificação]], [[Formatos Suportados]], [[Reprodução]].

## Riscos / Questões abertas
- Precisão de seek em MP3 VBR.
- Buffer ótimo na máquina mínima.
