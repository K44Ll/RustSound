---
type: audio
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - audio
  - formatos
---
# Formatos Suportados

Baseado na matriz oficial do Symphonia 0.6.1 (README). "Prometido" = testado no MVP; "melhor esforço" = se tocar, ótimo; "não suportado" = não prometer.

## MVP (prometido)
| Formato | Container | Codec | Gapless | Observação |
|---|---|---|---|---|
| FLAC | FLAC | FLAC | Sim | Áudio sem perda principal |
| MP3 | MP3 | MP3 | Sim (LAME) | VBR sem header pode ter gap |
| WAV | RIFF/WAVE | PCM | Sim | Referência de testes |
| OGG Vorbis | OGG | Vorbis | Sim | - |
| M4A/M4B (AAC-LC) | ISO/MP4 | AAC-LC | Não | Gapless não é suportado pelo Symphonia 0.6 |
| M4A (ALAC) | ISO/MP4 | ALAC | Sim | - |
| AIFF | AIFF | PCM | Sim | - |

## Melhor esforço
- MKV/WebM com Vorbis/PCM; MP1/MP2; CAF; ADPCM.

## Não suportado no MVP (não prometer)
- Opus (codec incompleto no Symphonia 0.6; adaptador libopus é opção futura com custo de dependência C).
- HE-AAC / HE-AACv2 (não implementados).
- WMA, DSD, APE Monkey's Audio, WavPack (status "-").
- Áudio protegido por DRM (nunca).

## Racional de produto
A maioria das bibliotecas locais usa FLAC/MP3/M4A/WAV/Vorbis. Cobrir esses com qualidade e erro claro é melhor do que prometer 20 formatos instáveis. Formatos adicionais entram se houver demanda e maturidade.

## Política de erro
Arquivo não suportado aparece na biblioteca? Não: é registrado como "não indexado" com motivo visível em um relatório de varredura, para o usuário saber o que ficou de fora.
