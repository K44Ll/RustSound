---
type: audio
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - audio
  - symphonia
---
# Decodificação

## Escolha
Symphonia 0.6.1 (MPL-2.0, Rust puro, fuzz-tested segundo o README). Alternativa avaliadora: rodio como wrapper - rejeitada como núcleo porque o callback do CPAL puxa amostras do decoder diretamente na thread de áudio (evidência: src/stream.rs e src/player.rs do rodio 0.23). Para confiabilidade, decodificamos fora do callback.

## Pipeline
1. Probe do formato (extensão + conteúdo; `probe_with_hint`).
2. Seleção da primeira faixa de áudio conhecida.
3. Decoder com `FormatOptions { enable_gapless: true, .. }`.
4. Conversão para f32 intercalado.
5. Reamostragem (Rubato) se taxa ≠ dispositivo.
6. Escrita no ring buffer com backpressure.

## Matriz real do Symphonia 0.6.1 (fatos do README oficial)
| Codec | Status | Gapless | Observação |
|---|---|---|---|
| FLAC | Excellent | Sim | Núcleo do MVP |
| MP3 | Excellent | Sim | Gapless via header LAME |
| Vorbis (OGG) | Excellent | Sim | Núcleo do MVP |
| PCM/WAV | Excellent | Sim | Núcleo do MVP |
| ALAC | Great | Sim | Dentro de MP4 |
| AAC-LC | Great | **Não** | M4A comum; corte com padding |
| MP1/MP2 | Great | Não | Aceitável |
| Opus | **-** (não concluído) | - | Não prometer |
| WavPack | - | - | Não prometer |
| HE-AAC/HE-AACv2 | - | - | Não suportado |

## Decisões
- Não prometer formatos com status "-" como suportados ([[Formatos Suportados]]).
- Habilitar apenas os codecs necessários por features para reduzir binário e superfície de ataque.
- Ler metadados de reprodução pelo próprio Symphonia quando suficiente; Lofty para o indexador ([[Metadados]]).
- Seek: `seek` do format/decoder + descarte do ring buffer; medir precisão em VBR (MP3) e documentar.

## Robustez
- Parsers são fronteira de confiança ([[Segurança]]): fuzz de probe/decoder com arquivos gerados e corpus público.
- Limites: duração/tamanho declarados absurdos são truncados; nenhuma alocação baseada apenas em header.
- Um arquivo com erro nunca encerra o processo: `catch_unwind` na thread de decode se necessário, com política de pular.

## Testes
- Fixtures curtas com licença livre por codec; comparação de número de amostras e duração.
- Testes de gapless: par de faixas com transição conhecida; comprimento total == soma esperada.
- Testes de seek em posições arbitrárias; tolerância documentada.
