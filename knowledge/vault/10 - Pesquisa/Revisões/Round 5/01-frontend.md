# Revisão 01 — Front-end egui (`rustsound-ui`) · Rodada 5

Revisor: REVISOR 01 (front-end egui) · Rodada 5 · 2026-12-16
Escopo: `crates/rustsound-ui/src/lib.rs`, `crates/rustsound-ui/tests/` e os fixes da Rodada 4 que tocam a UI (`da630ca`, `3352141`, `de198ab`).
Modo: somente leitura; nenhum `cargo` executado, nenhum arquivo do projeto alterado.
Base: a main pedida era `9ee4152`. Durante a revisão a main compartilhada avançou (`6893ad4` → `de198ab` → `0aca0ee`); as linhas abaixo são de `9ee4152` e, quando `de198ab` desloca o código, indico `HEAD: n`.
Regra: itens abertos nas Rodadas 1–4 não são repetidos; só entram achados novos ou correções declaradas que não valem.

## Verificação das correções da Rodada 4

| ID | Veredito |
|---|---|
| R4-FE-01 / R4-A11Y-01 / R4-FN-02 (Enter com widget focado) | **Corrigido para o Enter.** `no_widget_focus` impede a dupla ação (`lib.rs:424-425`; `HEAD: 426`). O egui só gera o clique sintético em widgets com `Sense::click` (`context.rs:1777-1784`), e a guarda cobre esse caso. A parte das setas/slider segue aberta (ver R5-FE-02 e R4-A11Y-01). |
| R4-FE-02 / R4-A11Y-02 / R4-FN-01 (passo da rolagem) | **Corrigido.** O offset usa `row_height + item_spacing.y` (`lib.rs:471-474`), o mesmo passo de `show_rows` (`scroll_area.rs:1094-1097`). A outra metade de R4-A11Y-02 (saltar mesmo com a linha já visível) continua aberta. |
| R4-FE-03 / R4-V-01 / R4-A11Y-03 (contraste da borda) | **Não aplicado.** `da630ca` cita "border contrast"/R4-V-01 na mensagem, mas `noninteractive.bg_stroke` continua sendo `selection` (`lib.rs:572`; `HEAD: 575`) e nenhum commit tocou a paleta desde `77ecc75` (`git log -S bg_stroke`). O defeito segue aberto; não abro ID novo. |
| R4-FE-04 / R4-FN-05 (primeira seleção) | **Corrigido.** Com `had_selection == false`, a primeira seta grava 0 (`lib.rs:435-443`) e o Enter grava a seleção antes de tocar (`:459-461`). |
| R4-FE-05 (`moved` no limite) | **Não corrigido.** `moved` continua verdadeiro quando o índice não muda e rearma `scroll_target` (`lib.rs:437, 450-454`). Aberto. |
| R4-FE-06 (flag do Enter entre frames) | **Regressão em `9ee4152`, já corrigida em `de198ab`.** Em `9ee4152` o reset do fim de `track_list` foi removido e `enter_consumed` fica `true` para sempre após o primeiro Enter em campo de texto (`:261`, `:284`, `:455-459`), desligando o Enter da lista. `de198ab` repôs o reset por frame (`HEAD: 624`). Já reportado como R5-UX-01 (05-ux); não repito. |
| R4-FE-07 (offset antigo após troca de lista) | **Não corrigido.** `scroll_target` é limpo, mas o offset salvo do `ScrollArea` permanece (`lib.rs:176-177, 207-208, 469-477`). Aberto. |
| R4-FN-04 (cursor da fila × `play`) | **Parcial.** `3352141` guardou só o clique (`lib.rs:502-511`). O Enter continua fazendo `queue.select` antes de `play` (`:460-461`) e "⏭ Próxima" continua em `queue.advance()` antes (`:385-387`), então durante uma preparação o cursor ainda anda sem tocar. |
| R4-A11Y-01 (setas com foco alheio) | **Parcial.** Em `HEAD` as setas voltaram a rodar com qualquer foco (`de198ab`), o que devolve a navegação da lista mas mantém a seleção da lista reagindo a setas/Home/End enquanto outro widget (slider, linha de playlist) tem foco. Segue R4-A11Y-01. |

## Achados novos

| ID | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R5-FE-01 | baixa | `crates/rustsound-ui/src/lib.rs:484` (`HEAD: 487`), com `:214-231` | Quando a lista tem o mesmo `video_id` mais de uma vez, as linhas recebem o **mesmo ID**: `push_id` usa só o id do vídeo. A sessão persistida aceita faixas repetidas de propósito, então ao restaurar uma sessão assim as duas linhas compartilham foco/estado de widget e o egui acusa choque de ID (overlay 🔥 em debug). Clicar numa delas pode ativar a última ocorrência. | `crates/rustsound-db/migrations/0002_session.sql:10-14` ("the same video may legitimately repeat", sem `UNIQUE` em `video_id`); `crates/rustsound-app/src/main.rs:322-329` empurra um `Track` por ocorrência; `SessionRestored` copia para `tracks` (`lib.rs:214-231`); `push_id(track.video_id.as_str())` (`:484`); egui `context.rs:1451-1466` detecta o choque e `memory/mod.rs:347` liga o aviso em debug. | Incluir a ocorrência no salt (contador por `video_id` na lista), ex.: `push_id((track.video_id.as_str(), occurrence))`; extrair um helper `row_id` testável e cobrir com sessão restaurada contendo a mesma faixa duas vezes (Tab/clique na segunda linha, ids distintos). |
| R5-FE-02 | baixa | `crates/rustsound-ui/src/lib.rs:424-425`, `:455-462` (`HEAD: 426`, `:458-465`) | A guarda `no_widget_focus` desliga o Enter da lista sempre que **qualquer** widget tem foco, mas o egui só sintetiza clique para widgets com `Sense::click`. Com foco no slider de volume (`Sense::drag`) ou num label focável, Enter não faz nada nem no widget nem na lista; o comentário "egui already turns Enter into a synthetic click there" não vale para eles. | egui `context.rs:1777-1784` exige `sense.senses_click()`; `widgets/slider.rs:594` usa `Sense::drag()`; `sense.rs:64-68` (`drag` = `DRAG \| FOCUSABLE`, sem `CLICK`); `widgets/label.rs:148` (`focusable_noninteractive`); `lib.rs:424-425` só consulta `focused().is_some()`. | Consumir o Enter no widget que o atende (`input_mut(\|i\| i.consume_key(Modifiers::NONE, Key::Enter))` depois de um `clicked()`/`has_focus()` de botão/linha) ou restringir a guarda a widgets com `Sense::click`. Teste kittest: Tab até o slider, Enter, exigir `PreparePlayback` da faixa selecionada. |

## Verificado sem achado novo

- `de198ab` (`HEAD`): reset do Enter por frame (`:624`) e Enter no campo Nome cria a playlist (`:282-292`); o latch de `9ee4152` não existe mais.
- Volume inicial (`:101`), truncamento (`:391`, `:488-492`) e preenchimento da linha selecionada (`:489-492`, via `CLASS_SELECTED`) sem regressão.
- IDs estáveis nas faixas continuam corretos no caso normal (ids únicos); a lista de playlists segue sem `push_id` (R3-FE-05 aberto, não repetido).
- `crates/rustsound-ui/tests/` não mudou nesta rodada: continua sem teste de teclado (R3-FE-08 aberto, não repetido).
- Nenhuma alocação, I/O ou repaint novo no frame loop além dos já abertos (UI-13/UI-14).

## Resumo por severidade

- Alta: 0
- Média: 0
- Baixa: 2 (R5-FE-01 IDs duplicados em faixas repetidas; R5-FE-02 Enter engolido com foco em widget que não aceita clique)
