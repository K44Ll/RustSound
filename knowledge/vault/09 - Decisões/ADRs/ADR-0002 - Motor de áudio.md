---
type: adr
id: ADR-0002
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - audio
---
# ADR-0002 - Motor de áudio

- **Estado**: proposta (aguarda aprovação)
- **Data**: 2026-12-16

## Contexto
Precisamos de reprodução confiável, gapless quando possível, seek preciso, baixo consumo, independência da GUI e espaço para DSP futuro. Candidatos: (a) rodio 0.23 sobre cpal+Symphonia; (b) motor próprio sobre cpal+Symphonia(+Rubato); (c) kira 0.12.

## Problema
Usar uma camada pronta simples ou controlar o pipeline e o tempo real diretamente?

## Alternativas
| Alternativa | Vantagens | Desvantagens |
|---|---|---|
| **cpal + Symphonia + Rubato (própria)** | Controle total: decode fora do callback, ring buffer, gapless lógico, fila, DSP futuro | Mais código (fila, devices, reamostragem) e mais testes |
| rodio 0.23 | Pronto, popular, integra cpal/symphonia | O callback do CPAL puxa amostras do decoder na thread de áudio (evidência no código-fonte) - risco de underrun/glitch com I/O; menos controle |
| kira 0.12 | Mixer de jogos, fácil | Foco em jogos; menos adequado a biblioteca/gapless de faixas |

## Impactos
- Pró: qualidade e previsibilidade de tempo real; base para EQ/ReplayGain.
- Contra: esforço inicial maior; precisa de bons testes sem hardware.
- Reversível? Sim, o motor é encapsulado em rs-audio atrás de comandos/eventos.

## Decisão
Construir o motor sobre **cpal + Symphonia + Rubato**, com ring buffer rtrb e callback livre de alocação/bloqueio. NÃO usar rodio como núcleo.

## Justificativa
A evidência de que o rodio decodifica no callback (src/stream.rs: `samples.next()` dentro do `build_output_stream`) contraria o requisito de não fazer trabalho pesado no contexto de reprodução. Gapless depende de trim do Symphonia e deve ser controlado por nós. Isso não é "reimplementar tudo": cpal cuida do dispositivo e Symphonia do decode.

## Consequências
- Backend de áudio simulado para testes.
- Medir latência/underruns no spike.
- Opus/HE-AAC fora do MVP (limites do Symphonia 0.6).
