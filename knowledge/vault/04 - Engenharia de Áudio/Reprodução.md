---
type: audio
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - audio
  - reproducao
---
# Reprodução

## Máquina de estados
    Stopped ──Play──▶ Playing ──Pause──▶ Paused ──Play──▶ Playing
    Playing ──TrackEnded──▶ Playing(próxima) │ Stopped(fim)
    Playing ──Error──▶ Error ──Next/Retry──▶ Playing
    Qualquer ──DeviceLost──▶ DeviceLost ──Reconfigurar──▶ Paused

## Comportamentos do MVP
- **Play/pause**: retomada imediata; pausa mantém posição.
- **Próxima/anterior**: anterior reinicia a faixa atual se passaram > 3 s (padrão de players); senão volta uma.
- **Seek**: alvo em ms; UI mostra posição otimista e corrige com o evento do motor; nunca bloqueia a UI.
- **Shuffle**: embaralha mantendo a faixa atual; a fila exibida mostra a ordem efetiva; desligar restaura ordem original.
- **Repeat**: off, lista, faixa.
- **Volume/mute**: instantâneos (atômicos), independentes do buffer.
- **Troca de faixa**: cancelar decode antigo, descartar ring buffer, abrir novo, pré-decodificar; se rápido, apenas a última intenção vale (geração incremental).
- **Fim de faixa**: evento TrackEnded do decoder; nunca por contagem aproximada de tempo.

## Gapless
- Depende de container+codec: WAV/FLAC/MP3(LAME)/Vorbis sim; AAC em MP4 não (Symphonia 0.6).
- Implementação: concatenar o decoder da próxima faixa ao stream atual; trim de padding quando fornecido.
- Documentar ao usuário (Limitações) que AAC pode ter microsilêncio.

## Retomada de sessão
- Persistir faixa, posição, fila e modos ([[Gerenciamento de Estado]]).
- Reabrir pausado, não tocando automaticamente.

## Integração com o sistema
- SMTC recebe metadados/estado e envia play/pause/next/prev/seek ([[Integração com Windows]] - a criar; por ora [[Acessibilidade]] e [[Dependências]]).
- Teclas de mídia e atalhos globais seguem a mesma fonte de comandos.

## Testes de reprodução
- Troca rápida de faixas, seek repetido, pausa durante decode, remoção do dispositivo, fim de fila, arquivo corrompido no meio.
- Soak: loop de 24 h alternando formatos; RSS estável.
