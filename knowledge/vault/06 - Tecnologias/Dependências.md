---
type: tecnologia
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - dependencias
---
# Dependências

Versões e licenças verificadas na API do crates.io em 2026-12-16. Manutenção = release recente na data; revisar a cada atualização.

## Núcleo proposto
| Crate | Finalidade | Versão | Licença | Observação |
|---|---|---|---|---|
| eframe / egui | GUI | 0.38.1 | MIT/Apache-2.0 | Ativo; API em evolução |
| cpal | Saída de áudio | 0.18.2 | Apache-2.0 | WASAPI no Windows (Win10+) |
| symphonia | Demux/decode | 0.6.1 | MPL-2.0 | Rust puro, fuzz-tested (README) |
| rubato | Reamostragem | 5.1.1 | MIT/Apache-2.0 | Usar quando taxa difere |
| lofty | Metadados | 0.26.0 | MIT/Apache-2.0 | Ativo (release 2026-12) |
| rtrb | Ring buffer SPSC | 0.4.1 | MIT/Apache-2.0 | Tempo real seguro |
| rusqlite (bundled) | Persistência | 0.44.0 | MIT | Muito maduro |
| walkdir | Varredura | 3.1.1 | Unlicense/MIT | Simples e estável |
| notify | Watcher de FS | 9.0.0 | CC0-1.0 | Incremental |
| rayon | Paralelismo | 1.12.0 | MIT/Apache-2.0 | Pool de indexação |
| serde + toml | Configurações | 1.0.230 / 1.2.3 | MIT/Apache-2.0 | TOML legível |
| crossbeam-channel | Comandos/eventos | 0.5.17 | MIT/Apache-2.0 | Bounded |
| thiserror / anyhow | Erros | 2.0.21 / 1.0.105 | MIT/Apache-2.0 | Tipado + contexto |
| tracing | Logs estruturados | 0.1.45 | MIT | Com tracing-subscriber |
| tray-icon | Bandeja | 0.28.0 | MIT/Apache-2.0 | Tauri-adjacent |
| global-hotkey | Atalhos globais | 0.11.0 | Apache/MIT | Exige event loop |
| souvlaki | SMTC/mídia | 0.9.3 | MIT | Manutenção: 1.0 branch instável (README) |
| windows | APIs Win32/WinRT | 0.101.0 | MIT/Apache-2.0 | Oficial Microsoft |
| accesskit (via egui) | Acessibilidade | 0.25.2 | MIT/Apache-2.0 | UIA no Windows |
| image / resvg | Capas/ícones | 0.25.10 / 0.51.0 | MIT-Apache / Apache-MIT | Limitar decodificação |
| directories | Caminhos de dados | 6.0.0 | MIT/Apache-2.0 | %LOCALAPPDATA% |

## Desenvolvimento
| Crate | Uso | Licença |
|---|---|---|
| egui_kittest | Testes de UI | MIT/Apache |
| proptest | Propriedades | MIT/Apache |
| cargo-fuzz | Fuzz de parsers | MIT/Apache |
| criterion ou divan | Benchmarks | Apache-MIT / MIT-Apache |

## Rejeitadas no MVP
| Crate | Motivo |
|---|---|
| sqlx | Async e peso sem necessidade |
| sled | Sem release recente (última 2024-10) |
| single-instance | Última release 2021-12; usar mutex nomeado via windows |
| tokio | Sem rede no MVP |
| kira | Foco em jogos |

## Regras
- Cargo.lock versionado; cargo-deny (licenças, advisories, bans); cargo-audit no CI.
- Toda nova dependência exige justificativa no PR (finalidade, licença, tamanho, alternativas).
- Preferir dependências com uma responsabilidade clara.
