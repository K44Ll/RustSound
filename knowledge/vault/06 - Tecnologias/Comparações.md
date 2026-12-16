---
type: tecnologia
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - tecnologia
  - comparacao
---
# Comparações

Resumo das decisões tecnológicas; detalhes nas notas de cada área.

## GUI
| Critério | egui | Slint | iced | GPUI |
|---|---|---|---|---|
| Acessibilidade estável hoje | **Sim (AccessKit)** | Parcial | Não em 0.14 | A validar |
| Licença para app proprietário | MIT/Apache | Atribuição/GPLv3/Comercial | MIT | Apache |
| Personalização visual | **Total (pintada)** | Alta (declarativa) | Média | Média |
| Maturidade/ecossistema | **Alta** | Alta | Alta | Média-baixa |
| Custo de UI pesada | Imediata (repaint sob demanda) | Retained | Elm | GPU |

→ Proposta: **egui**. Ver [[GUI]] e [[ADR-0001 - Escolha da GUI]].

## Áudio
| Opção | Prós | Contras |
|---|---|---|
| **cpal + Symphonia + Rubato (próprio)** | controle do callback, decode fora do realtime, DSP futuro | mais código (fila, devices) |
| rodio 0.23 | pronto, maduro | decodifica dentro do callback do CPAL (evidência no código) |
| kira 0.12 | jogos, mixer | foco em jogos; menos adequado a biblioteca |
→ Proposta: **motor próprio** sobre cpal/symphonia. Ver [[Motor de Áudio]] e [[ADR-0002 - Motor de áudio]].

## Persistência
| Opção | Prós | Contras |
|---|---|---|
| **SQLite (rusqlite, bundled)** | SQL, índices, FTS5, WAL, maduro, ferramentas | C em build (bundled compila) |
| redb | puro Rust, KV transacional | sem SQL; mais código de consulta |
| sqlx | async, queries checadas | runtime async desnecessário |
| JSON/TOML para biblioteca | simples | não escala para 100k faixas |
→ Proposta: **SQLite** para biblioteca/playlists/histórico; **TOML** para configurações.

## Concorrência
| Opção | Prós | Contras |
|---|---|---|
| **Threads + crossbeam** | simples, previsível, realtime-friendly | mais código manual |
| Tokio | ecossistema, async | overhead/dependência sem rede no MVP |
→ Proposta: **threads**. Ver [[ADR-0004 - Concorrência]].

## O que ainda não pode ser comparado
Consumo real de RAM/CPU/inicialização de cada GUI: **desconhecido** até o spike de medição.
