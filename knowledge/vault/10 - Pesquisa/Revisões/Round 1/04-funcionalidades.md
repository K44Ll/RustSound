# Revisão 04 — Funcionalidades (RustSound)

Revisão somente leitura, em 2026-12-16. Fontes comparadas: `crates/`, `README.md`, `knowledge/vault/01 - Produto/Escopo do MVP.md` e `Requisitos Funcionais.md`.

Convenção de severidade: **Bloqueante** = impede o MVP declarado; **Alta** = requisito MVP parcial ou de qualidade; **Média** = pós-MVP ou conflito de escopo; **Baixa** = polimento. A coluna "requisito" indica o documento e o ID.

## Tabela de lacunas

| id | severidade | requisito | estado no código (arquivo:linha) | lacuna | correção |
|----|-----------|-----------|----------------------------------|--------|----------|
| F-01 | Bloqueante | RF-12 / Escopo (shuffle) | `crates/rustsound-core/src/queue.rs:14-17` declara shuffle não implementado; `crates/rustsound-ui/src/lib.rs:304-350` não tem controle | Não existe shuffle: nem ordem embaralhada, nem botão | Implementar ordem embaralhada preservando a fila visível (índice de reprodução separado da ordem exibida), botão e estado persistido |
| F-02 | Bloqueante | RF-12 / Escopo (repeat) | Modelo em `queue.rs:4-10,66-68`; a UI nunca chama `set_repeat` (`lib.rs:304-350`) | Repeat existe só no domínio; usuário não alterna off/tudo/uma | Botão que cicla os três modos, com indicador visual e persistência |
| F-03 | Bloqueante | RF-10 (seek) | `crates/rustsound-core/src/control.rs:7-22` expõe `position()` mas não `seek`; `lib.rs:304-350` não usa `position` | Sem barra de progresso nem seek | Adicionar `seek(Duration)` e `duration()` ao `AudioControl`, usar `rodio::Player::try_seek` e desenhar barra na UI |
| F-04 | Bloqueante | RF-10 (mute) | `lib.rs:339-347` tem só slider de volume | Sem botão de mute | Toggle de mute guardando o volume anterior e restaurando ao desmutar |
| F-05 | Bloqueante | RF-10 (anterior) | `queue.rs:114-120` tem `previous()`; `lib.rs:304-350` só tem pausar/parar/próxima | Botão "anterior" ausente | Adicionar botão conectado a `queue.previous()`; reiniciar a faixa se a posição for > 3 s |
| F-06 | Bloqueante | RF-11 / Escopo (fila visível, manual vs contexto) | `queue.rs:78-150` tem `play_next`, `push_back`, `remove`, `clear_upcoming` sem uso; busca substitui a fila (`lib.rs:152`) e playlist substitui (`lib.rs:178`); não há painel de fila | Não há fila visível nem separação entre fila manual e contexto; não se adiciona, remove ou reordena | Modelar contexto + fila manual, painel de fila com remover/reordenar/tocar agora/tocar próximo |
| F-07 | Bloqueante | RF-11 (correção de reprodução) | `lib.rs:141-144` toca sem `queue.select`; clique na lista em `lib.rs:370-377` | Cursor da fila dessincroniza: ao terminar a faixa escolhida, `advance` volta à faixa do cursor antigo | Selecionar o índice correspondente antes de tocar, ou tocar por índice |
| F-08 | Bloqueante | Escopo linha 38 (erro por faixa não derruba a fila) | `lib.rs:155-165` e `lib.rs:202-205` apenas param no erro | Faixa que falha interrompe a reprodução; a fila não avança | Ao falhar, registrar o erro, avançar para a próxima e continuar; só parar se a fila acabar |
| F-09 | Bloqueante (parcial) | RF-15 (retomar faixa/fila/posição) | `crates/rustsound-db/src/lib.rs:28-35` guarda fila/atual/volume, não posição; `crates/rustsound-app/src/main.rs:167-200,271-291`; `lib.rs:185-200,421-451` | Restaura fila e volume, mas não a posição nem retoma a reprodução; só grava ao sair | Persistir posição por faixa, retomar via seek e recarregar a faixa atual no transporte |
| F-10 | Bloqueante | RF-20 (renomear/excluir/remover/reordenar) | `crates/rustsound-db/src/lib.rs:164-209` só cria, adiciona, lista e lê; `lib.rs:233-302` só cria, adiciona e toca | Playlists não podem ser renomeadas, excluídas, ter faixas removidas nem reordenadas | Operações de banco (rename, delete, remove_item, move_item) + UI com confirmação e drag/reorder |
| F-11 | Média | RF-21 (pós-MVP) vs Escopo linha 43 (MVP) | Ausente em `crates/` | Importar/exportar M3U/M3U8 não existe; os dois documentos se contradizem | Decidir o escopo; se MVP, implementar parser/escritor M3U e associação de caminhos |
| F-12 | Média | Não há RF (favoritos) | Ausente; só playlist comum | Sem "favoritos" dedicado | Usar playlist especial ou coluna `favorite`; não é requisito formal do MVP |
| F-13 | Média | Não há RF (histórico) | Gravado em `main.rs:158-160` e `crates/rustsound-db/src/lib.rs:143-158`; sem tela | Histórico é registrado mas nunca exibido | Tela de histórico recente alimentada por `history`; hoje não bloqueia por não ser RF |
| F-14 | Bloqueante | RF-14 (SMTC/teclas de mídia) | Ausente em `lib.rs:381-414`; `crates/rustsound-app/Cargo.toml:8-17` não tem `souvlaki`/`windows` | Sem teclas de mídia nem SMTC | Integrar `souvlaki`/`windows-rs` conforme relatório 06, publicando metadados e recebendo controles |
| F-15 | Bloqueante | RF-30 (bandeja) | Ausente em `main.rs:22-68` e `lib.rs:381-414` | Sem ícone de bandeja nem menu mostrar/ocultar/controles/sair | Implementar bandeja com `tray-icon` + menu, ocultar em vez de fechar quando configurado |
| F-16 | Bloqueante | RF-31 (instância única) | `main.rs:22-68` sempre abre outra janela | Duas instâncias disputam o SQLite e o áudio | Lock/arquivo ou named pipe; encaminhar argumentos à instância existente |
| F-17 | Média | RF-07 (abrir com, associação) | `main.rs:22-68` ignora argumentos de linha de comando | Sem associação nem abertura de arquivo externo | Ler argv/caminho, priorizar "tocar agora"; é pós-MVP pelo RF-07 |
| F-18 | Bloqueante | RF-32 (dispositivo de saída) | `crates/rustsound-audio/src/lib.rs:34-41` abre o dispositivo padrão; `main.rs:47-53` decide uma única vez | Não troca de dispositivo nem trata desconexão | Listar dispositivos, permitir troca em runtime e reabrir o sink em erro |
| F-19 | Bloqueante | RF-32 (configurações) | Ausente em `lib.rs:381-414` | Sem tela de configurações (pastas, tema, dispositivo, atalhos) | Criar tela de configurações com persistência na tabela `settings` (`0001_init.sql:36-39`) |
| F-20 | Alta | RF-33 (tema claro/escuro) | `lib.rs:381-414` usa o default do egui | Sem tema próprio nem alternância claro/escuro com sobreposição manual | Definir `Visuals` claro e escuro, seguir o sistema e permitir override |
| F-21 | Alta | RF-34 / Escopo (Ctrl+K, Ctrl+F) | `lib.rs:210-231`: só Enter no campo de busca | Sem atalhos globais, sem Ctrl+K, Ctrl+F, espaço, próxima/anterior, volume | Mapa de atalhos centralizado na UI, exibido em configurações e documentado |
| F-22 | Alta | Escopo linha 42 (Now Playing com capa) | `lib.rs:334-338` mostra só título/artista; `thumbnail_url` nunca é renderizada | Sem capa nem metadados essenciais no Now Playing | Baixar/armazenar miniatura, exibir no transporte e em uma tela Now Playing |
| F-23 | Bloqueante | RF-04 / Escopo (visões Álbuns, Artistas, Faixas) | `lib.rs:352-378` só lista resultados de busca; `lib.rs:233-302` só playlists | Não há navegação por álbum/artista nem detalhe | Views filtradas sobre `tracks`, com agrupamento album artist + álbum + disco |
| F-24 | Bloqueante | RF-01/02/03 (biblioteca local) | `README.md:3` diz YouTube; `crates/rustsound-db/migrations/0001_init.sql:3-12` modela faixas de YouTube; não há tabela de pastas nem varredura | O MVP documentado exige adicionar pastas, indexar, ler tags e capas; o código é um player de busca do YouTube | Decidir o escopo: revisar o MVP para YouTube-only ou implementar a biblioteca local (pastas, scanner, tags, capas) |
| F-25 | Alta | RF-13 (gapless) | `lib.rs:386-394` só toca a próxima depois que a atual acaba; `main.rs:148-165` baixa sob demanda | Há silêncio de download entre faixas; gapless impossível | Prefetch da próxima faixa e encadeamento no backend; documentar quando o formato não permitir |
| F-26 | Alta | Escopo linha 26 (cancelável) / Qualidade | `main.rs:102-106` processa comandos em série; `crates/rustsound-youtube/src/ytdlp.rs:118-127` é síncrono | Não se cancela busca nem download; um yt-dlp lento bloqueia todos os comandos | Trabalho por faixa em thread/processo cancelável, com token de cancelamento e eventos de progresso |
| F-27 | Baixa | Escopo (estados vazios) | Presentes em `lib.rs:75`, `259-261`, `353-357` | Faltam estados vazios de fila (não existe), detalhe de playlist e Now Playing | Adicionar mensagens vazias coerentes em cada painel novo |
| F-28 | Alta | Funcionalidade do transporte | `lib.rs:315-327` | "Parar" limpa o áudio mas mantém o cursor; depois "Tocar" chama `resume()` no player vazio e não faz nada | "Tocar" deve recarregar a faixa do cursor via `PreparePlayback` quando não há áudio carregado |
| F-29 | Baixa | RF-12 (próxima) | `queue.rs:97-101` com `lib.rs:328-332` | Com repeat-uma, "Próxima" repete a mesma faixa | "Próxima" manual deve ignorar repeat-uma e avançar |
| F-30 | Baixa | Escopo (playlists) | `lib.rs:262-274,295-301` | Selecionar playlist não mostra suas faixas; só "Tocar" | Mostrar detalhe com faixas ao selecionar, habilitando remover/reordenar |
| F-31 | Baixa | Robustez de dispositivo | `crates/rustsound-audio/src/lib.rs:45-54` | Perda do dispositivo só vira erro de texto; não reabre nem escolhe outro | Reabrir sink em erro e informar o usuário com ação de troca |

## Observações de escopo

1. A maior divergência é conceitual (F-24): o Escopo do MVP e os RF-01..04 descrevem uma biblioteca local indexada, enquanto README, banco, UI e fonte de música descrevem um player do YouTube. Sem uma decisão oficial, quase todo requisito de Biblioteca aparece como bloqueante.
2. A fila (F-06) e o transporte (F-03..F-05) são o núcleo da experiência e estão incompletos mesmo no modelo YouTube-only.
3. Persistência e cache estão maduros (`SessionState`, FTS5, cache limitado), mas as funcionalidades que dependem deles (retomada com posição, playlists editáveis, histórico visível) ainda não foram ligadas à UI.
4. Integrações de plataforma (F-14..F-16, F-18) são MVP por RF e estão totalmente ausentes; não há dependência sequer declarada no `Cargo.toml`.

## Lacunas que bloqueiam o MVP

- Transporte incompleto: seek, mute e anterior (F-03..F-05), mais o bug de "Parar/Tocar" (F-28).
- Shuffle e repeat sem controle na UI (F-01, F-02).
- Fila inexistente como funcionalidade: sem visão, sem separação manual/contexto, sem reordenação (F-06), com cursor dessincronizado (F-07).
- Uma faixa ruim interrompe a fila em vez de ser pulada (F-08).
- Retomada de sessão sem posição nem reprodução automática (F-09).
- Playlists sem renomear, excluir, remover ou reordenar (F-10).
- Sem teclas de mídia/SMTC, bandeja e instância única (F-14..F-16).
- Sem troca de dispositivo nem tela de configurações (F-18, F-19).
- Sem visões de Álbuns/Artistas/Faixas (F-23) e sem a biblioteca local exigida pelo Escopo (F-24), que precisa de decisão de escopo.
