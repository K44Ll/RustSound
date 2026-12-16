---
type: qualidade
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - qualidade
  - estabilidade
---
# Estabilidade

## Objetivo
O RustSound deve sobreviver a bibliotecas hostis (arquivos corrompidos, pastas instáveis, dispositivos removidos) sem perder dados nem travar.

## Princípios de recuperação
- **Fronteira de panic**: parsers e threads de serviço isolados; panics capturados e convertidos em erro de item, nunca no callback de áudio.
- **Estado sempre válido**: enums de estado, `Option` em vez de sentinelas; banco em transações.
- **Degradação graciosa**: sem capa? placeholder. Sem device? pausa + aviso. Sem banco? reconstruir.
- **Sem perda silenciosa**: erros visíveis em relatório de scan/log e na UI.

## Soak tests
- 24 h contínuas (mínimo antes de release): reprodução em loop + interações automatizadas + scan periódico.
- Métricas: RSS, handles/GDI, threads, contadores de underrun, erros.
- Critério: RSS estável (dentro da meta de [[Metas e Métricas]]), zero deadlocks, áudio íntegro.

## Caos / injeção de falhas
- Matar processo durante escrita (WAL deve proteger).
- Disco cheio durante scan/cache.
- Suspensão/retomada do Windows e troca de sessão.
- Dispositivo de áudio removido no meio.
- Pasta em rede desconectando.
- Relógio do sistema mudando.

## Crash reports
- Local-first: nenhum envio automático. Logs locais rotativos e, no futuro, geração de relatório que o usuário revisa e decide enviar por conta própria ([[Privacidade]]).
- Caminhos nos logs locais são úteis para diagnóstico; nada sai da máquina sem ação do usuário.

## Métricas
- Taxa de crashes em uso interno; episódios de erro por scan; tempo de recuperação.
- Sem métricas de usuário (sem telemetria).
