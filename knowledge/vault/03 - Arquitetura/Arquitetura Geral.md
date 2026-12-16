---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
---
# Arquitetura Geral

## Princípio
A UI desenha e envia comandos; os serviços executam e publicam eventos. A UI **nunca** acessa detalhes internos do motor de áudio, do banco ou do SO diretamente.

## Camadas
1. **Apresentação (UI, egui)** - views, tema, estado de tela, atalhos. Thread principal.
2. **Aplicação (App Shell)** - fachada de comandos/eventos, roteamento, ciclo de vida. Traduz intenções da UI em comandos de serviço.
3. **Domínio/Serviços** - motor de áudio, biblioteca/indexador, playlists, configurações. Independentes de GUI.
4. **Infraestrutura** - SQLite, sistema de arquivos, saída de áudio (cpal/WASAPI), integração Windows (bandeja, SMTC, instância única).

## Regras de dependência
- UI → App Shell → Serviços → Infraestrutura (nunca o inverso).
- O domínio não conhece egui, SQLite nem Windows (traços/adaptadores onde necessário).
- O callback de áudio não aloca, não bloqueia e não faz I/O.

## Processo e threads
- Um processo, várias threads (detalhes em [[Concorrência]]).
- Estado de reprodução é propriedade do motor de áudio; a UI apenas o reflete.
- Estado da biblioteca é propriedade do banco; a UI consulta e recebe eventos.

## Escolha chave
GUI, motor de áudio, persistência e concorrência registrados em ADRs: [[ADR-0001 - Escolha da GUI]], [[ADR-0002 - Motor de áudio]], [[ADR-0003 - Persistência]], [[ADR-0004 - Concorrência]].

## Qualidades arquiteturais
- **Testabilidade**: serviços testáveis sem UI e sem dispositivo de áudio real (backend simulado).
- **Portabilidade**: tudo específico de Windows em rs-platform.
- **Evolução**: DSP pós-MVP entra no pipeline do motor sem tocar na UI.
- **Simplicidade**: sem framework de injeção de dependência, sem barramento genérico de eventos; enums tipados e canais.

## Alternativas descartadas
- UI acessando o banco diretamente: acopla e bloqueia a thread principal.
- Ator framework genérico (ex.: actix): abstração desnecessária para este porte.
- Async/Tokio no MVP: ver [[ADR-0004 - Concorrência]].
- Múltiplos processos (UI + serviço): complexidade de IPC sem benefício no MVP.
