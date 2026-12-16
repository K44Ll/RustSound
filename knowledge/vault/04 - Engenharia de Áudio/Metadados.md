---
type: audio
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - audio
  - metadados
---
# Metadados

## Leitura
- **Lofty 0.26** (MIT/Apache) no indexador: título, artista, artistas múltiplos, álbum, album artist, disco, número de faixa, ano, gênero, duração, taxa, canais, bitrate, capa.
- Symphonia também lê tags na reprodução (usar quando já houver stream aberto para evitar duplo I/O).
- Nunca escrever tags nos arquivos do usuário no MVP (somente leitura).

## Capas
- Fontes, em ordem: capa embutida → `cover.jpg`/`folder.jpg`/`front.png` na pasta → placeholder gerado (hash do álbum).
- Limitar tamanho (ex.: 10 MB), validar formato (JPEG/PNG/WebP), redimensionar para cache (ex.: 256/512 px) e guardar em cache de disco sob `%LOCALAPPDATA%\RustSound\cache`.
- Decodificação de imagem é fronteira de confiança (limites de dimensão/memória).

## Normalização e fallback
- Texto vazio/espaços → fallback "Desconhecido".
- Album artist ausente → artista da faixa.
- Ano/faixa inválidos → `None`, exibidos como "—"; ordenação estável.
- Encoding quebrado (ID3v2.3 UTF-16 malformado, Shift-JIS) → tentativa de decodificação tolerante e registro; nunca panic.
- Reagrupar álbuns por (album artist, álbum) quando possível; caso contrário (artista, álbum).

## Identidade e mudanças
- Chave do arquivo: caminho canônico; mudança detectada por tamanho + mtime + geração de scan.
- Hash de conteúdo (opcional, pós-MVP) para duplicados reais.
- Renomear/mover: tratar como remoção + adição incremental no MVP.

## Cache
- Metadados e capas persistidos no SQLite/cache para reabrir a biblioteca sem reler todo o disco.
- Invalidação por mtime/tamanho; reindexação sob demanda.
