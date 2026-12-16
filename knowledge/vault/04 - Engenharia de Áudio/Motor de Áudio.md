---
type: audio
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - audio
  - arquitetura
---
# Motor de Áudio

## Objetivo
Reprodução confiável, contínua e independente da GUI, com baixo consumo e arquitetura preparada para DSP futuro.

## Stack proposta ([[ADR-0002 - Motor de áudio]])
- **cpal 0.18** (Apache-2.0) - saída WASAPI no Windows, callback de tempo real.
- **Symphonia 0.6** (MPL-2.0) - demux e decodificação em Rust puro.
- **Rubato 5** (MIT/Apache) - reamostragem quando a taxa do arquivo difere da do dispositivo.
- **Lofty 0.26** - metadados/capas (fora do caminho de tempo real).
- **rtrb 0.4** - ring buffer SPSC seguro para tempo real.

## Arquitetura de threads
    UI ──PlayerCommand──▶ Controle de Áudio ──▶ Fila/Decoders
                                   │
                                   ├─ prefetch faixa N+1 (gapless)
                                   └─ rtrb (amostras f32) ──▶ Callback cpal/WASAPI ──▶ DAC
    Callback ── AtomicState/Eventos ──▶ Controle ──AudioEvent──▶ UI

## Regras do callback
- Sem alocação, locks, I/O, logs, panics ou acesso ao banco.
- Lê do ring buffer; se vazio, preenche com silêncio e sinaliza underrun (contador atômico).
- Aplica volume/mute a partir de atomicos (curva perceptual).
- Mistura apenas o necessário (MVP: uma faixa por vez + eventual próxima para gapless).

## Buffers
- Ring buffer de ~500 ms (ajustável): absorve picos de decodificação.
- Buffers de decodificação reutilizados entre faixas.
- Buffer de saída do dispositivo: 1024-2048 amostras por padrão ([[Concorrência]]).

## Fila e continuidade
- Fila lógica no controle de áudio; a UI vê a ordem efetiva (shuffle aplicado).
- Gapless: ao chegar ao fim, o decodificador da próxima faixa já está concatenado no stream, quando o formato suporta trim ([[Reprodução]]).
- Fim de fila: Repeat off → para no fim; Repeat lista → reinicia; Repeat uma → repete.

## Volume
- Curva perceptual (ex.: mapeamento em dB com atenuação suave), não multiplicação linear crua percebida como "tudo ou nada".
- Ganho aplicado antes da conversão para o formato do dispositivo; evitar clipping (headroom).

## Dispositivos
- Seleção do dispositivo de saída nas configurações; padrão = saída padrão do sistema.
- Troca/remoção: detectar erro do stream → pausar, notificar UI, recriar no dispositivo padrão.
- Taxa do dispositivo: reamostrar com Rubato quando necessário (qualidade alta, custo medido).

## Processamento futuro
EQ e ReplayGain entram em um estágio de processamento fora do callback ou em callback barato (biquads), com ganho integrado ao mixer. Não faz parte do MVP.

## Erros
- Codec não suportado → evento Error, pula para a próxima, registra.
- Arquivo corrompido → decodifica até onde der, reporta, segue.
- Underrun repetido → aumentar buffer sugerido ao usuário com diagnóstico.
