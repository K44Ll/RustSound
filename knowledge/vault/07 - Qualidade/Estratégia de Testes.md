---
type: qualidade
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - qualidade
  - testes
---
# Estratégia de Testes

## Pirâmide
1. **Unitários** (muitos): domínio, fila/shuffle/repeat, parsing de metadados, consultas, migrações, utilidades.
2. **Integração** (médios): rs-library com banco temporário; rs-audio com backend simulado; contrato comandos/eventos entre app shell e serviços.
3. **UI** (poucos, mas reais): egui_kittest - renderiza, consulta a árvore AccessKit, simula cliques/teclas, snapshots de tela se estável.
4. **End-to-end** (mínimos): binário real em Windows CI abrindo, varrendo pasta de fixtures, tocando backend nulo, fechando limpo.
5. **Não funcionais**: soak, fuzz, benchmarks, acessibilidade manual (NVDA/Narrator).

## Áudio sem hardware
- Backend de saída simulado (trait OutputDevice) que consome o ring buffer em tempo virtual: determinístico e rápido em CI.
- Testes de gapless comparando amostras concatenadas com o esperado.
- Contadores de underrun em teste de estresse (produtor lento artificialmente).

## Ferramentas
- cargo-nextest para paralelismo e relatórios.
- proptest: round-trip de fila, posições de playlist, ordenação estável.
- cargo-fuzz: probe/decoder Symphonia e parser de imagens de capa.
- insta para snapshots de UI/texto quando apropriado.
- Mock de filesystem via `tempfile` + árvore criada no teste.

## Matriz
- Windows 11 x64 (principal) e Windows 10 22H2 (mínimo) em CI/VMs.
- Debug/Release; com e sem acessibilidade; DPI 100/150/200%.
- Linux CI para crates portáveis (mesmo sem UI final).

## Regras
- Todo bug corrigido ganha teste de regressão.
- Sem touch em arquivos do usuário em testes: sempre pastas temporárias.
- Testes de UI e áudio não podem ser "pulados silenciosamente": falha se o backend não existir.
- Cobertura é orientação, não meta: priorizar caminhos críticos (reprodução, fila, persistência, indexação).

## CI (proposta)
fmt → clippy → test (nextest) → cargo-deny/audit → benchmark smoke → build release assinável. Detalhes de critérios em [[Critérios de Aceitação]].
