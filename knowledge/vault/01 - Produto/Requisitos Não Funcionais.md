---
type: requisitos
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - produto
  - requisitos
  - performance
---
# Requisitos Não Funcionais

## Desempenho (metas propostas - ver [[Metas e Métricas]])
- Abrir até a janela interativa em < 1,5 s (máquina esperada) e < 3 s (máquina mínima), a medir.
- RAM em repouso < 80 MB (esperada) / < 150 MB (mínima), a medir.
- CPU em repouso ~0% (nenhum repaint contínuo quando ocioso).
- Reprodução de áudio sem cortes mesmo sob carga de indexação.
- Interface responsiva: entrada do usuário refletida em < 50 ms p95.
- Biblioteca de 100 mil faixas navegável e pesquisável.

## Confiabilidade
- Nenhuma falha de um arquivo corrompido derruba o player; erro é apresentado e a reprodução continua.
- Banco corrompido: detectar, informar e reconstruir a partir dos arquivos.
- Soak test de 24 h+ sem vazamento de memória/handles crescente.

## Compatibilidade
- Windows 10 22H2 x64 e Windows 11 x64 (MVP); Linux na arquitetura futura.
- Áudio integrado, USB DAC, headsets; dispositivos removidos/trocados em tempo de execução.
- DPI 100-200%, múltiplos monitores, tema claro/escuro/alto contraste.

## Usabilidade e acessibilidade
- Navegação completa por teclado; suporte a leitores de tela via UIA/AccessKit; contraste AA; texto escalável; respeito a "reduzir movimento" - ver [[Acessibilidade]].
- Primeira utilização guiada: escolher pasta, varrer, tocar em até 3 ações.

## Segurança e privacidade
- Local-first; sem telemetria; rede desligada por padrão.
- Parsers tratados como fronteira de confiança (limites de tamanho/recursos, fuzzing).
- Instalador/atualizações assinados - ver [[Segurança]].

## Manutenibilidade
- Workspace com fronteiras claras ([[Estrutura de Módulos]]).
- Erros tipados nas bibliotecas (thiserror), contexto no binário (anyhow).
- Testes em camadas ([[Estratégia de Testes]]); Clippy/rustfmt no CI.
- Dependências com licença compatível e manutenção verificada ([[Dependências]]).

## Portabilidade
- Código de SO isolado atrás de adaptadores; núcleo independente de plataforma.
- Nada de APIs exclusivas do Windows fora dos módulos de plataforma.
