---
type: revisao-agente
agente: "UI Desktop Player"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Desktop Player - Onda 2 (superfície de reprodução)

Branch `agent/ui-desktop-player`, worktree `/tmp/opencode/wt-ui-desktop-player`, base `agent/ui-desktop-base` (7c72356). Escopo: barra de transporte inferior, cabeçalho da faixa atual, progresso, volume e estados de carregamento/erro. Nenhuma tela além do player foi redesenhada.

## O que mudou

- **Novo `crates/rustsound-ui/src/views/mod.rs`:** módulo de views; hoje só `player`.
- **Novo `crates/rustsound-ui/src/views/player.rs`:** a barra inferior inteira.
- **`crates/rustsound-ui/src/lib.rs`:** apenas `pub mod views;` e a chamada do painel inferior, que passou de `self.transport(ui)` para `views::player::transport(self, ui)`; o método antigo foi removido. Nenhum campo, comando ou evento do app mudou.

### Barra inferior

- **Cabeçalho:** capa gerada de 48 px (quadrado `inverse`, inicial do título em `on_inverse`, régua de acento determinística por hash FNV-1a do `video_id`); título + artista em um único rótulo; linha de estado sempre em texto: `Tocando`, `Pausado` ou `Preparando…` com spinner.
- **Controles:** Tocar/Pausar, Parar e Próxima, com as mesmas ações e as mesmas chamadas a `AudioControl` de antes. "Próxima" agora fica visível e desabilitada durante a preparação (antes o botão desaparecia e a linha pulava); o motivo aparece em tooltip.
- **Progresso:** medidor fino de 4 px (trilho `line`, preenchimento `signal`) somente leitura, com relógios em mono de largura fixa (`{:>7}` / `{:<7}`) para o layout não pular.
- **Volume:** rótulo acessível "Volume" (`labelled_by`), slider de 80 px e leitura mono em porcentagem.
- **Teclado:** botões e slider são focáveis por Tab e usam o anel de foco de 2 px do tema; o texto dos botões serve de nome acessível.
- **Contraste:** o estado `Tocando` usa `signal_deep` (o `signal` do tema Claro fica em 4,25:1 sobre papel, abaixo de AA para texto pequeno). A régua da capa usa `signal` apenas como elemento decorativo.
- **Testes preservados:** os rótulos exatos `"Nada tocando"` e `"Título — Artista"` continuam existindo, porque `tests/search.rs` e `tests/playback.rs` os consultam por nome acessível.

## Achados

| ID | Severidade | Status | Descrição |
|---|---|---|---|
| PLY-01 | alta | aberto | **Sem toolchain Rust no sandbox** (`cargo`, `rustc`, `rustfmt` ausentes). Nada foi compilado, testado ou passado por clippy. Rodar `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets -- -D warnings` antes do merge. |
| PLY-02 | média | aberto | **Seek não existe.** `AudioControl` expõe `position()` mas não `seek`, então o progresso é somente leitura: um slider arrastável prometeria algo que o motor não faz. Proposta: `fn seek(&mut self, position: Duration)` no trait + evento de posição, na onda do motor de áudio. |
| PLY-03 | média | aberto | **Erro não chega estruturado ao player.** `Event::Failed` só vira a string `status`, então a barra inferior não distingue erro de sucesso sem heurística de texto. Proposta: guardar `last_error: Option<String>` no app (limpo em `PlaybackReady`/`SearchResults`) ou manter o último `Event::Failed`; hoje o erro aparece apenas na linha de status central. |
| PLY-04 | média | aberto | **Capa placeholder é limitada.** Só `inverse`/`on_inverse` garante AA nos quatro temas, então o hash varia a largura da régua, não o matiz. Também não há loader de imagem nem download de `thumbnail_url`; quando houver, usar a miniatura real e manter o placeholder como fallback. |
| PLY-05 | baixa | aberto | **Altura da barra ~96 px** (capa 48 + duas linhas), acima da meta de ~72 px do [[Design System]]. É meta, não medição: validar com render real e reduzir se necessário. |
| PLY-06 | baixa | aberto | **Sem anterior, shuffle, repeat ou mute.** `Queue` já tem `Repeat`, mas nenhuma UI o expõe; `previous()`, shuffle e mute não existem no app. Adicioná-los mudaria comportamento, então ficam como proposta para outra onda. |
| PLY-07 | baixa | aberto | **Atalhos globais não implementados.** [[Navegação]] propõe Espaço, Ctrl+←/→, M e setas para volume; isso mudaria comportamento e colidiria com a lista de faixas, que já consome setas/Home/End/Enter. Hoje o teclado alcança o player por Tab + Enter/Espaço. |
| PLY-08 | baixa | aberto | **Formatação não verificada por `rustfmt`.** Alguns blocos podem ser reordenados pelo fmt; é cosmético e some no primeiro `cargo fmt --all`. |
| PLY-09 | baixa | aberto | **Larguras reservadas são estimativas** (`VOLUME_WIDTH` 180, `TIME_WIDTH` 56). A conta fecha em 960 px e no orçamento de 150% de zoom no papel, mas não foi vista em tela: validar com janela real e zoom 150%. |

## Riscos

- Sem compilação não há garantia de que a API do egui 0.38 usada (`allocate_exact_size`, `painter.text`, `spacing_mut().slider_width`, `on_disabled_hover_text`) está exatamente como o esperado; todas foram escolhidas por já existirem no repositório ou por serem estáveis há várias versões.
- O progresso depende de `Track::duration_secs`; quando o YouTube não informa a duração, o total mostra `--:--` e a barra fica vazia mesmo tocando.
- A medição de posição vem do `AudioControl`; em `UnavailableAudio` (sem dispositivo) é sempre zero.
