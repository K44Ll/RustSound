---
type: privacidade
status: politica
updated: 2026-12-16
tags:
  - rustsound
  - privacidade
---
# Privacidade

## Política
Local-first e silencioso: o RustSound não coleta telemetria, não faz analytics e não acessa a rede no uso normal. Se um dia houver recurso online (ex.: scrobbling), será opt-in, desligado por padrão, com texto claro sobre o que sai da máquina.

## Inventário de dados
| Dado | Onde fica | Por quê | Retenção |
|---|---|---|---|
| Caminhos e metadados da biblioteca | library.db local | Indexar e tocar | Até o usuário remover |
| Playlists | library.db | Organização | Até remoção |
| Histórico de reprodução | library.db | Funcionalidade local | Limitado e podável |
| Configurações (tema, pastas, atalhos, janela) | config.toml | Preferências | Até remoção |
| Capas em cache | cache/covers | Desempenho | LRU |
| Logs | pasta de logs local | Diagnóstico | Rotação (ex.: 7 arquivos) |
| Relatórios de crash | gerados localmente | Diagnóstico | Só saem por ação do usuário |

Nada é enviado a servidores. Não há conta, anúncio nem rastreamento.

## Direitos do usuário no produto
- Abrir/exportar o banco e configurações.
- Apagar todos os dados locais (desinstalador + "limpar dados").
- Desligar qualquer recurso futuro de rede.

## Logs
- Locais, com rotação. Caminhos de arquivos podem aparecer (útil para suporte) mas permanecem na máquina.
- Nunca logar conteúdo de arquivos de áudio, tokens futuros ou dados de conta.

## Futuro opt-in (não no MVP)
Scrobbling, verificação de atualização (consulta anônima de versão), letras online: cada um exige texto próprio e consentimento. Preferir soluções que não identifiquem o usuário.

## Windows
Dados sob `%LOCALAPPDATA%\RustSound\` (não em `Documents`), com ACL do usuário; detalhes na seção 4 do [[Agente 10 - Segurança e Privacidade]].

## Relacionados
[[Segurança]] · [[ADR-0009 - Privacidade e rede]] · [[Persistência]]
