---
type: pesquisa
status: referencia
updated: 2026-12-16
tags:
  - rustsound
  - pesquisa
  - prior-art
---
# Projetos Semelhantes

> [!info] Uso
> Referências de **produto e experiência**, não evidência de manutenção atual. O estado de cada projeto deve ser re-verificado antes de qualquer conclusão técnica.

## Players desktop relevantes
| Projeto | Plataforma | Lição aproveitável | O que evitar |
|---|---|---|---|
| MusicBee | Windows | Biblioteca local profunda, personalização, atalhos, muitos formatos | Configuração excessiva/legacy visual |
| foobar2000 | Windows | Extrema leveza e modularidade, DSP, listas rápidas | Interface árida para iniciantes |
| Dopamine | Windows | Visual limpo, foco em simplicidade, animações agradáveis | Pouca extensibilidade |
| Elisa | KDE / multiplataforma | Integração com o sistema, consistência | Complexidade de stack |
| Amberol | GNOME | Minimalismo bonito, foco em tocar | Pouco poder de biblioteca |
| Tauon Music Box | Desktop | Leveza com bibliotecas grandes, foco em uso por teclado | Densidade de informação |
| Harmony (Rust) | Desktop | Prova de conceito de player em Rust/egui (a verificar stack atual) | Escopo limitado |

## Lições para o RustSound
1. **Velocidade de biblioteca** é o diferencial percebido: busca instantânea e listas que não travam.
2. **Teclado + mouse** juntos: usuários de biblioteca grande operam por atalhos.
3. **Fila visível e previsível** evita frustração (shuffle que "esconde" a ordem é antipadrão).
4. **Bandeja + SMTC** são obrigatórios para uso diário no Windows.
5. **Menos configuração, mais padrões excelentes** no MVP; poder depois.
6. **Temas**: identidade própria importa mais que imitar gigantes de streaming.

## O que evitamos copiar
- Layouts de marketing de serviços de streaming.
- Player que depende de webview.
- Recursos que só fazem sentido com conta online.

## A verificar
Maturidade, licença e arquitetura de cada projeto - fora do escopo desta sessão.
