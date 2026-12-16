---
title: Escopo do MVP
project: RustSound
status: proposta
date: 2026-12-16
tags: [rustsound, mvp, produto]
---

# Escopo do MVP

> Definição de trabalho: o menor conjunto de funcionalidades que entrega uma experiência musical **realmente utilizável** e confiável, não uma demo.

## Critérios de inclusão

Uma funcionalidade entra no MVP somente se:
1. serve ao ciclo central **adicionar pastas → indexar → encontrar → tocar → organizar**;
2. funciona offline, sem conta;
3. cabe no orçamento de performance em máquina de referência modesta;
4. não exige serviço externo nem licenciamento de terceiros;
5. é testável com critério objetivo.

## Dentro do MVP

### Biblioteca
- Uma biblioteca com múltiplas pastas raiz.
- Varredura incremental em segundo plano, retomável e cancelável.
- Leitura de tags, duração, capa embutida e capa de pasta.
- Detecção de arquivo removido/movido e de unidade desconectada **sem apagar dados**.
- Visões Álbuns, Artistas, Faixas; agrupamento por album artist + álbum + disco.
- Estado "sem álbum"/"artista desconhecido" em vez de metadados inventados.

### Reprodução
- Play/pause, anterior/próximo, seek, volume, mute.
- Shuffle e repeat (off/tudo/uma).
- Fila visível, com contexto separado da fila manual.
- Gapless quando o backend permitir.
- Formatos: FLAC, MP3, AAC/M4A, OGG Vorbis, Opus, WAV (decoders validados tecnicamente).
- Recuperação de erro por faixa: uma faixa ruim não derruba a fila.

### Navegação e busca
- Busca global (Ctrl+K) e filtro da vista (Ctrl+F).
- Now Playing com capa e metadados essenciais.
- Playlists: criar, renomear, excluir, adicionar/remover; importar/exportar M3U/M3U8.
- Tema claro/escuro próprio; configurações essenciais.
- Teclas de mídia/SMTC e bandeja (P0 de experiência; implementação conforme relatório 06).

### Plataforma e qualidade
- Instalador Windows com desinstalação limpa.
- Acessibilidade de teclado e leitor de tela nos fluxos principais.
- Logs locais opcionais; crash dumps desligados por padrão.
- Atualização: canal definido antes da beta pública.

## Fora do MVP (pós-MVP)

Letras locais, ReplayGain, crossfade, scrobbling (ListenBrainz primeiro), editor de tags com backup, múltiplas bibliotecas nomeadas, visualizações, EQ com presets, importação de playlists de outros players, relatório de duplicatas, backup/exportação.

## Futuro (exige validação)

Sincronização com dispositivos, formatos exóticos, rádio web, temas compartilháveis, plugins (apenas WASM com capacidades), DSP avançado, macOS/Linux, integração com streaming, podcasts/audiobooks.

## Não fazer (decidido)

Catálogo/streaming próprio, download, rede social, loja, CD ripping, transcodificação na v1, nuvem obrigatória, login, telemetria não opt-in, marketplace de plugins/temas, recomendação por IA, multi-usuário.

## Critério de sucesso do MVP

Um usuário consegue, em um PC modesto: abrir o app, apontar uma pasta, ouvir a primeira faixa durante a indexação, navegar por álbum/artista, buscar uma faixa, montar uma playlist, reconectar um HD externo e continuar de onde parou — sem travar, sem perder dados e sem rede.

## Links

- [[Visão do Produto]]
- relatório do Agente 07
- [[Riscos Técnicos]]
