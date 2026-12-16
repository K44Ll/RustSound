---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
  - diagramas
---
# Diagramas

## Contexto (C4 nível 1)
    [Usuário] --> [RustSound (desktop)]
    [RustSound] --> [Sistema de arquivos local]
    [RustSound] --> [Saída de áudio do Windows (WASAPI)]
    [RustSound] --> [Windows Shell: bandeja, SMTC, Explorer]
    [RustSound] -. rede: nenhuma por padrão .-> [Internet]

## Containers/componentes (C4 nível 2)
    subgraph RustSound
      UI[rs-ui / egui] --> APP[App Shell: comandos e eventos]
      APP --> AUD[rs-audio: motor]
      APP --> LIB[rs-library: biblioteca]
      APP --> PLAT[rs-platform: Windows]
      LIB --> DB[(SQLite)]
      LIB --> FS[Arquivos de música]
      AUD --> OUT[cpal/WASAPI]
      PLAT --> SHELL[Bandeja, SMTC]
    end

## Fluxo de reprodução
    UI --Play(track_id)--> App Shell --LoadQueue + Play--> rs-audio
    rs-audio --abre arquivo--> FS
    rs-audio --decodifica--> prefetch --ring buffer--> callback WASAPI --> alto-falantes
    rs-audio --StateChanged/TrackEnded--> App Shell --> UI

## Fluxo de indexação
    UI --ScanFolder--> App Shell --> rs-library
    rs-library --walkdir--> FS
    rs-library --rayon/lofty--> metadados
    rs-library --lotes--> SQLite (WAL)
    rs-library --ScanProgress/IndexBatch--> App Shell --> UI (virtualizada)

## Propriedade de estado (resumo)
    Playback: rs-audio --> (eventos) --> UI reflete
    Library:  SQLite --> (consultas) --> UI exibe
    UI local: navegação, seleção, busca

## Máquina de estados da reprodução
    Stopped --Play--> Playing --Pause--> Paused --Play--> Playing
    Playing --TrackEnded--> Playing(next) | Stopped(fim da fila)
    Playing --Error--> Error --Next/Retry--> Playing
    Qualquer --DeviceLost--> DeviceLost --Reconfigurar--> Paused

## Estado da varredura
    Idle --Scan--> Scanning --Cancel--> Cancelling --> Idle
    Scanning --Done--> Idle (com resumo) | Error --> Idle (com erro)

> Diagramas em Mermaid podem ser adotados no vault quando o Obsidian renderizar; a versão em texto acima é a fonte canônica.
