---
type: revisao
rodada: 1
status: em-correcao
data: 2026-12-16
tags: [rustsound, revisao, agentes]
---
# Revisão Round 1

10 revisores independentes leram o projeto inteiro em 2026-12-16, cada um numa dimensão. Relatórios completos em `10 - Pesquisa/Revisões/Round 1/`.

## Relatórios

| Agente | Dimensão | Relatório |
|---|---|---|
| 01 | Front-end egui | pendente (agente ainda não retornou) |
| 02 | Back-end/controlador | [[02-backend]] |
| 03 | Acessibilidade | [[03-acessibilidade]] |
| 04 | Funcionalidades | [[04-funcionalidades]] |
| 05 | UX | [[05-ux]] |
| 06 | Visual | [[06-visual]] |
| 07 | Áudio | [[07-audio]] |
| 08 | YouTube | [[08-youtube]] |
| 09 | Banco/persistência | [[09-banco]] |
| 10 | Segurança/performance | [[10-seguranca-perf]] |

## Corrigidos nesta rodada (commit `a062bcf`)

| ID | Correção | Teste |
|---|---|---|
| BE-01 / DB-01 | `data_dir` criado antes de abrir o SQLite | abertura em diretório novo |
| DB-02 | migração em transação `IMMEDIATE` (corrida entre instâncias) | migrações idempotentes |
| YT-01 / YT-02 | cache rejeita arquivo vazio e extensão desconhecida; removido `--no-part` | cache com arquivo válido |
| YT-03 | `resolve_stream` rejeita WebM/Opus com mensagem clara | `resolve_rejects_opus_webm_streams` |
| YT-04 / S-05 | execução do yt-dlp com timeout de 300 s, `stdin` nulo e kill | revisão + clippy |
| YT-05 / S-02 | corpo do InnerTube limitado a 8 MB | clippy |
| BE-09 / A-09 | `Failed` não interrompe mais o áudio em reprodução | testes de UI |
| DB-04 | sessão vazia não sobrescreve a anterior | testes de UI |

## Abertos de alta severidade

- **A-01** `Player::clear()` pode bloquear a thread da UI.
- **A11Y-01** lista virtualizada sem navegação por teclado/contagem.
- **A11Y-02** status/erros sem live region.
- **UX-01..04** sessão não retoma a faixa, busca substitui a fila, fila invisível, cursor dessincronizado.
- **YT-06..10** corrida no cache, config global do yt-dlp, URL sem validação, erros mal classificados.
- **DB-03 / DB-05 / DB-06** integridade/backup, histórico sem poda, versão de esquema duplicada.
- **S-01 / S-03 / S-04 / S-06** features de codec, cargo-deny/audit, checksum do yt-dlp, canais limitados.
- **V-01** o design system não é aplicado em runtime.

## Próximo passo

Corrigir os abertos, rodar a Round 2 com os mesmos revisores e só então cortar o release.
