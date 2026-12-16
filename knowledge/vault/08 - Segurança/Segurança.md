---
type: seguranca
status: referencia
updated: 2026-12-16
tags:
  - rustsound
  - seguranca
---
# Segurança

Documento detalhado: [[Agente 10 - Segurança e Privacidade]] (relatório independente do especialista, com 24 fontes primárias). Esta nota é o índice e as regras operacionais do projeto.

## Modelo em uma frase
App desktop local que processa arquivos não confiáveis do usuário: a fronteira de confiança é **todo parser de entrada** (áudio, metadados, capas, playlists, configurações, banco), e o princípio é **mínimo privilégio, sem rede por padrão**.

## Superfícies de ataque mapeadas (detalhe no relatório)
1. Decodificadores de áudio (Symphonia) - fuzz obrigatório.
2. Metadados e capas (Lofty, decodificação de imagem) - limites de tamanho/dimensão.
3. Caminhos, symlinks e junctions - não seguir por padrão.
4. Biblioteca, playlists e "abrir com" - validação de caminhos.
5. Banco local SQLite - queries parametrizadas, sem SQL dinâmico.
6. Importação de configurações - validação com serde e limites.
7. Atualização - assinatura e HTTPS (pós-MVP).
8. Plugins futuros - só com sandbox/contrato claro; não no MVP.
9. Logs e crash dumps - sem envio automático.
10. Atalhos globais - registrar só o que o usuário pedir.

## Regras obrigatórias
- Nenhuma conexão de rede no uso normal; qualquer recurso de rede futuro é opt-in explícito ([[ADR-0009 - Privacidade e rede]]).
- Parsers tratados como código hostil: `catch_unwind`, limites de recursos, fuzzing em CI periódico.
- SQL sempre parametrizado; sem `format!` em queries.
- Caminhos canonicalizados e verificados antes de abrir; nada fora das pastas do usuário sem intenção.
- Cargo.lock versionado; cargo-audit e cargo-deny no CI; revisão de novas dependências.
- Instalador e updates assinados (Authenticode) com verificação no cliente.
- `unsafe` proibido nos crates próprios por padrão; revisão obrigatória quando inevitável.

## Checklist do MVP
- [ ] Fuzz de probe/decoder e capa executado.
- [ ] Limites de tamanho/dimensão em metadados/capas.
- [ ] Banco com prepared statements e verificação de integridade.
- [ ] Sem rede (verificado com monitor).
- [ ] Logs locais sem segredos.
- [ ] Assinatura do binário/instalador no release.
- [ ] cargo-audit/deny limpos.

## Riscos residuais
Ver seção 10 do [[Agente 10 - Segurança e Privacidade]] e [[Riscos Técnicos]].
