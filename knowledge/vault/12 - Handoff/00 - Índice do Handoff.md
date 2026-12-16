---
type: indice
status: completo
updated: 2026-12-16
tags: [rustsound, handoff, documentacao]
---
# Handoff do RustSound

Documentação de transferência para o próximo agente. Leia primeiro o `AGENT_ONBOARDING.md` na raiz do repositório.

| Documento | Conteúdo |
|---|---|
| [[01-arquitetura-e-modulos]] | Visão do sistema, crates, fluxos (Mermaid), desktop vs Android |
| [[02-funcionalidades]] | Matriz de estado real por funcionalidade e plataforma |
| [[03-audio-e-banco]] | Áudio desktop/Android, formatos, schema SQLite e ER |
| [[04-build-execucao-testes]] | Comandos reproduzíveis, toolchain, Codespaces, problemas comuns |
| [[05-seguranca-performance-divida]] | Segurança, performance (sem medições) e dívida P0–P3 |

## Estado verificado na produção destes documentos
- `cargo test --workspace` → 74 aprovados, 1 ignorado; clippy limpo.
- `flutter test` → 2 aprovados; `flutter analyze` → 0 erros.
- APK existente: ~62 MB, debug-signed, 3 ABIs.

## O que permanece sem verificação
- APK em dispositivo real, reprodução YouTube no Android, áudio em background.
- Build Windows local, teste ao vivo do YouTube, assinatura de release e benchmarks.

## Bloqueios externos
Dispositivo Android real e keystore de release.
