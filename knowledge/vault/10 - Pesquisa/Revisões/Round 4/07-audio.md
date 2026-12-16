# Revisão 07 - Motor de áudio (Round 4)

- **Escopo**: `crates/rustsound-audio/`, uso em `crates/rustsound-ui/src/lib.rs`, testes de UI e `crates/rustsound-app/src/main.rs`.
- **Modo**: somente leitura (nenhum `cargo` executado).
- **Estado revisado**: `fa4ec32` (HEAD), lido em 2026-12-16. O crate de áudio não mudou desde `7c03ae3`; a UI mudou em `77ecc75`.
- **Referências**: Round 3 `07-audio.md`, Round 2/1 `07-audio.md`, `rodio-0.23.0` e `egui-0.38.1` no registry.

## Fixes verificados

- **Fade-in** (`7c03ae3`): segue em `crates/rustsound-audio/src/lib.rs:54-56`, sem regressão. R2-A-02 continua aberto apenas pelo fade-out (não repetido).
- **Preparação única** (`efd5654`): guard em `crates/rustsound-ui/src/lib.rs:157-166`; nada mudou nesse caminho, então R3-A-01..04 seguem no mesmo estado (não repetidos).
- **Sessão** (`efd5654`): sem regressão no caminho salvar/restaurar (`crates/rustsound-ui/src/lib.rs:214-232`, `:614-659`; `crates/rustsound-app/src/main.rs:294-314`).

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R4-A-01 | **média** | `crates/rustsound-ui/src/lib.rs:275-289`, `:418-453` | **[errado]** O fix de R3-FE-01/R3-A11Y-01 só cobriu o campo de busca: Enter no campo "Nome" da playlist também vaza para a lista de faixas e dispara `PreparePlayback` da faixa selecionada. | O `TextEdit` singleline entrega o foco no Enter (`egui-0.38.1/src/widgets/text_edit/builder.rs:1357`) sem consumir a tecla; `text_focus \|= name_field.has_focus()` já é falso no mesmo frame (`:281`); a lista lê Enter (`:425`) com `enter_consumed == false` e chama `queue.select` + `play` (`:451-452`). `enter_consumed` só é setado no campo de busca (`:259-263`). | Tratar Enter na resposta do campo de nome (setar `enter_consumed` ou consumir a tecla) como no campo de busca; teste kittest com resultados carregados: Enter no nome ⇒ nenhum `PreparePlayback`. |
