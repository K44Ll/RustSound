---
type: adr
id: ADR-0012
status: proposta
updated: 2026-12-22
tags:
  - rustsound
  - adr
  - design
  - icone
---
# ADR-0012 - Identidade visual e ícone

- **Estado**: proposta (aguarda aprovação)
- **Data**: 2026-12-22

## Contexto
O app não tinha ícone próprio: o desktop mostrava o ícone padrão do eframe (um "e" branco em fundo preto) e o Android o ícone padrão do Flutter. A UI está sendo reestilizada para a linguagem editorial Ratio/Talha (papel `#f5f1e8`, tinta `#141413`, argila `#b05a3f`, musgo `#2f4436`, 4 temas). Precisamos de uma marca original que remeta a Rust e a música sem clichês (nota, fone, engrenagem, play).

## Problema
Qual marca representa um player de música nativo em Rust, sobrevive de 16 px a 512 px e funciona sem cor?

## Alternativas
| Alternativa | Vantagens | Desvantagens |
|---|---|---|
| **Diapasão ("O Diapasão")** | Ferramenta de precisão + afinação (música) + R implícito; silhueta de 2 traços | Pode ler como afinador se sem contexto |
| Triângulo de play + R | Imediato como player | É o clichê mais gasto; furo da contraforma fecha a 16 px |
| Garra de caranguejo | Remete a Ferris/Rust | Lê como app de captura/download; detalhe fino some |
| Estrela/bússola da família Ratio | Coerência de família | Não é própria; seria cópia do mark Ratio |

## Decisão
Adotar **"O Diapasão"**: grid 32, margem 4, eixo x=16, só preenchimentos sólidos.
- Haste esquerda 6×13u em y=4; haste direita 6×11u em y=6 (2u mais curta: leitura secundária de "R" acima de 32 px).
- Ponte 18×4u em y=17 - **único acento argila** (`#b05a3f` no claro, `#d08166` no escuro).
- Cabo 6×7u em y=21, corpo em tinta.
- 16/24 px são monocromáticos (tinta sobre papel): argila vira marrom sujo.
- Android: adaptive 108 dp com glifo em 60 dp, fundo papel chapado, `<monochrome>` de 1 path; legado 48–192 com variante óptica em 48/72; notificação 24 dp branca; splash em papel (ou tinta no tema escuro).
- Desktop: `with_icon` a partir de `crates/rustsound-app/assets/icon.png` (compilado no binário) e `.ico` multi-tamanho em `assets/`.

Tokens da identidade: fundo inverte entre papel e tinta; a marca nunca troca de matiz; musgo nunca na marca; uma cor de acento por ícone.

## Justificativa
Entre as 5 leituras da equipe de design, o diapasão é a única que diz "ferramenta + música + R" sem clichê e mantém silhueta legível a 16 px. O "R" é consequência da assimetria, não um desenho de letra, o que evita o triângulo de play genérico.

## Consequências
- Wordmark `rustsound` (Source Serif SemiBold, −0,01 em) fica pendente: nenhuma fonte está embarcada no repositório.
- O ícone do `.exe` no Explorer (recurso Windows) não está embutido; só o ícone da janela/taskbar em tempo de execução. Falta um passo de build com `winres`/`embed-resource`.
- O SVG mestre fica em `crates/rustsound-app/assets/rustsound-mark.svg`; mudanças de geometria devem ser refeitas a partir dele.
- Reversível: trocar o PNG/ICO e o vetor não toca em código de domínio.
