---
type: adr
id: ADR-0011
status: aprovada (produto) / adaptador proposto
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - youtube
  - audio
---

# ADR-0011 - Fonte de música YouTube

- **Estado**: decisão de produto aprovada pelo usuário em 2026-12-16; escolha do adaptador ainda proposta.
- **Data**: 2026-12-16

## Contexto

A direção inicial do RustSound era indexar uma biblioteca local. O usuário decidiu que as músicas serão obtidas pelo YouTube: busca, metadados e reprodução vêm da plataforma. A referência indicada é o Musify (`gokadzev/Musify`), um app Flutter que usa `youtube_explode_dart` e `youtube_music_explode_dart` (extração via InnerTube) e `just_audio` para tocar. O RustSound continua Windows-first, GUI nativa (egui) e sem WebView.

## Problema

Como obter busca, metadados e áudio do YouTube em um app Rust, com risco operacional aceitável e sem embutir um navegador?

## Alternativas consideradas

| Opção | Vantagens | Desvantagens |
|---|---|---|
| **yt-dlp como processo separado** | Extrator maduro e mantido; lida com assinatura/cifra e mudanças do YouTube; Unlicense; funciona no Windows | Binário externo (empacotar/atualizar); processo; sem API Rust estável |
| **InnerTube em Rust puro** (estilo youtube_explode) | Sem binário externo; controle total; é o que o Musify faz | Não oficial; quebra quando o YouTube muda; implementar decipher/PO tokens é manutenção contínua |
| **YouTube Data API oficial** | Estável e documentada | Não entrega stream de áudio; quota e chave; não resolve reprodução |
| **Biblioteca local** (plano anterior) | Offline, sem ToS de terceiros | Depende do acervo do usuário; não é o que o usuário pediu agora |
| **WebView/player embutido** | "Só funciona" | Proibido pelo briefing; peso; não é nativo |

## Decisão

1. **Porta `YouTubeGateway`** no crate `rustsound-youtube`: `search`, `resolve_stream`, `download_audio`.
2. **Adaptador do MVP: `yt-dlp`** (processo separado, argumentos em vetor, nunca shell). No Windows, empacotar uma versão conhecida junto do app ou exigir no PATH; em desenvolvimento, `RUSTSOUND_YTDLP` permite apontar o binário.
3. **Adaptador alternativo futuro:** InnerTube em Rust puro, somente se houver crate mantido e teste de contrato que rode offline com fixtures.
4. **Cache de áudio** em `%LOCALAPPDATA%\\RustSound\\cache\\audio`, não uma biblioteca permanente. Metadados e playlists ficam no SQLite.
5. **Sem conta Google no MVP.** A reprodução usa os streams públicos que o extrator conseguir resolver.
6. Nenhum WebView, player embutido ou Chromium.

## Impactos

- O app passa a depender de rede para tocar faixas não cacheadas; "local-first" fica redefinido como *sem conta e sem nuvem de biblioteca*, não *offline por padrão*.
- O `yt-dlp` pode quebrar quando o YouTube mudar; a atualização do binário vira parte da manutenção.
- Metadados de música do YouTube não são canônicos: artista/álbum podem vir do canal ou do YouTube Music e precisam de normalização.
- A indexação local deixa de ser o núcleo; o banco guarda favoritos, playlists, histórico e cache de metadados.

## Riscos legais e de política

- Os Termos de Serviço do YouTube restringem download fora das funcionalidades oferecidas pela plataforma. Distribuir um player que baixa áudio pode gerar remoção, bloqueio ou questionamento jurídico em certas jurisdições.
- Esta ADR registra o risco, não o resolve: **revisão jurídica antes de release público** é recomendada. Não há contorno de DRM.
- O usuário é responsável pelo uso; o app não deve vender nem distribuir conteúdo.

## Consequências

- Criar testes de contrato com saídas gravadas do `yt-dlp` (sem rede).
- O adaptador deve classificar erros (ferramenta ausente, vídeo indisponível, rede) e nunca derrubar a UI.
- Reavaliar a escolha se o `yt-dlp` ficar sem manutenção ou se um crate InnerTube estável aparecer.

## Links

- [[Motor de Áudio]] · [[GUI]] · [[Segurança]] · [[Privacidade]]
- [[ADR-0002 - Motor de áudio]] · [[ADR-0001 - Escolha da GUI]]
- Referência externa: https://github.com/gokadzev/Musify (acesso em 2026-12-16)
