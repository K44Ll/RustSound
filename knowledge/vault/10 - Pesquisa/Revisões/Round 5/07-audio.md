# Revisor 07 - Áudio (Round 5) - main 9ee4152 (avançou para 142d8ae durante a revisão): sem regressão, nenhum achado novo.
- Somente leitura, nenhum `cargo` executado. `crates/rustsound-audio/` não mudou desde `7c03ae3`; o único diff no caminho de reprodução desde o Round 4 é `de198ab` (UI), já coberto por R5-UX-01/02/03, R5-A11Y-01 e R5-FN-01.
- Fixes verificados em `9ee4152`+`de198ab`: `enter_consumed` zerado por frame (lib.rs:624; R4-A-01/R4-FE-06), Enter da lista sob `no_widget_focus` (:426, :458), primeira seta seleciona 0 e Enter grava `selected_track` (:437-462; R4-FE-04), offset de rolagem com passo do `show_rows` (:474-476; R4-UX-03).
- Clique em faixa durante `preparing` não move mais o cursor da fila (3352141, lib.rs:506-511).
- Seguem abertos e não repetidos: R3-A-01..04, R2-A-02, R4-A11Y-01 (setas com slider focado), A-01..A-17.
