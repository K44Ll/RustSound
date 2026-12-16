---
agente: 12 — Critical Reviewer
projeto: RustSound
data: 2026-12-16
status: auditoria-crítica
---

# Agente 12 — Revisão crítica independente do planejamento

**Método.** Li os relatórios 01 (UI/UX), 03 (Performance), 07 (PM), 08 (QA) e 10 (Segurança) em `10 - Pesquisa/Relatórios dos Agentes/`. O relatório 02 (Visual) não existe no vault. Não refiz pesquisa externa; cada crítica aponta a seção de onde vem a evidência. Não concordo por consenso: onde os relatórios concordam sem prova, digo.

## Veredito

Individualmente, os relatórios são bons e disciplinados: o 03 é exemplar ao separar **meta** de **medido**, e o 08 e o 10 são rigorosos nas bordas (arquivo, device, banco). O conjunto, porém, ainda não é um plano. Há uma decisão central adiada (GUI), escalas incompatíveis (12 mil? 50 mil? 100 mil? 1 milhão?), um MVP que descreve um player maduro e nenhum `Cargo.toml`. O maior risco não é escolher o framework errado: é o projeto continuar produzindo relatórios em vez de software. O segundo é congelar arquitetura irreversível (banco, identidade de faixa, decoders) por omissão, não por decisão.

## Tabela de achados

| ID | Sev. | Achado | Evidência | Recomendação concreta (o que eu decidiria) |
|---|---|---|---|---|
| RC-01 | Alta | GUI nativa não decidida; egui, Slint e iced seguem empatados. | Perf §5 exige spike e diz que sem ele "a decisão é estética"; QA §2 prepara os três harnesses; UI/UX §3 só cita AccessKit no egui. | Spike de 1 dia: lista virtualizada de 100k, capa, CJK, Narrator. Eu decidiria egui apenas se a a11y mínima passar; senão Slint, com licença verificada antes. |
| RC-02 | Alta | Quatro escalas de biblioteca incompatíveis. | Persona com 12 mil faixas (PM §3); 50k em UI/UX §10; 100k em Perf §2.6; 100k–1M em QA §4. | Fixar **100k como oficial** (p95) e 1M só como stress. Rebasear personas e testes nesse número. |
| RC-03 | Alta | Sem modelo de identidade de faixa nem decisão catálogo-em-RAM vs SQLite paginado. | Perf §2.2: "Decisão pendente"; PM §6 promete playlists que sobrevivem a arquivos movidos ("relink quando possível"), mas nenhum relatório define o ID estável. | ADR: SQLite como fonte da verdade, janela em RAM; ID = volume serial + file ID, com path e hash como fallback de relink. |
| RC-04 | Média | Orçamento de RAM do Perf não fecha consigo mesmo. | Perf §2.2: base 90 MB → 110/140/175 MB para 10k/50k/100k implica 2,0/1,0/0,85 KB por faixa, mas a margem declarada é 0,6 KB. | Derivar as metas de um único modelo (linha × páginas de cache) ou rotulá-las explicitamente como placeholders até medir. |
| RC-05 | Alta | MVP grande demais; viola o próprio critério de inclusão. | PM §6–7 lista M3U, mini player, tray, temas, instalador, a11y, múltiplas raízes; UI/UX §11 tem 13 telas mais painéis. O critério (3) exige "equipe pequena e prazo curto", sem prazo definido em lugar algum. | Cortar (ver abaixo), definir deadline e tamanho de equipe. Eu congelaria o MVP em: indexar pasta, tocar, fila, busca, playlist simples, instalador. |
| RC-06 | Alta | Pilha de áudio e decoders indecisos. | PM §6: "decisão final de decoders conforme validação técnica"; QA F5 assume cpal; Perf §2.4 assume WASAPI. | Spike curto com cpal+WASAPI e um arquivo real; escrever a lista fechada de formatos do MVP. Eu escolheria cpal sobre WASAPI compartilhado, sem modo exclusivo no MVP. |
| RC-07 | Alta | Licenciamento ignorado: AAC/M4A, Slint e a licença do próprio projeto. | PM §6 inclui AAC/M4A; Segurança §6 trata só licenças de crates; nenhum relatório menciona patentes de codec ou a licença do RustSound. | Revisão legal antes da Fase 0. Se AAC for exigido, usar o codec do Media Foundation do Windows em vez de embutir decodificador; senão, cortar AAC do MVP. |
| RC-08 | Média | Windows 10 é persona, mas não é alvo de teste. | Persona Rafael usa Windows 10 (PM §3); QA F8/§8 recomenda Win10 como "melhor esforço"; Perf usa piso do Windows 11 na M0. | Declarar Windows 11 como suportado no 1.0 e Win10 como não suportado, ou aceitar o custo da matriz. Eu escolheria Win11-only. |
| RC-09 | Média | Gapless tem três estados distintos. | "Quando o backend suportar" no MVP (PM §6–7); P1 (UI/UX §12); critério de aceite obrigatório (QA §9, item 3). | Remover do MVP e do aceite; manter como P1 com teste de áudio determinístico. |
| RC-10 | Média | Mini player, tray e teclas de mídia divergem. | MVP no PM §7; P1 no UI/UX §12; "P0 de experiência" no UI/UX §7. | Só teclas globais se forem baratas; tray e mini player em P1. Integração Win32/SMTC não está orçada. |
| RC-11 | Média | M3U e reordenação de playlist divergem e têm custo de segurança. | MVP no PM §6–7; P1 no UI/UX; Segurança §2.4 exige que M3U aceite só caminhos locais. | Exportar M3U no MVP; importar depois, com parser fuzzado e allowlist local. Reordenar é P1. |
| RC-12 | Média | Gates de performance em CI hospedado contradizem o método do próprio Perf. | Perf §4/§7 exige mediana N≥10, desvio <5% e cold start com reinício; QA §9 usa runners GitHub hospedados. | Nenhum gate de startup em runner hospedado. Perf só em máquina dedicada; CI fica com microbenchmark e alocação. |
| RC-13 | Média | Excesso de ferramentas e processos antes de existir código. | QA §2/§9: nextest, proptest-state-machine, insta, três harnesses de UI, cargo-fuzz, mutants, Miri, llvm-cov, soak 8h; Perf: criterion **e** divan, dhat, WPA. | Começar com nextest + proptest + insta + um harness de UI. Fuzz, mutants, Miri e soak entram no alpha. Corte divan ou criterion, não os dois. |
| RC-14 | Média | WASAPI real fica fora de todos os testes automatizados. | QA F5/§3: `CustomHost` testa o adapter, não o host WASAPI (device roles, formato, exclusivo, sessão). | Uma máquina física de referência no loop semanal, com traces ETW arquivados e checklist de dispositivos com dono. |
| RC-15 | Média | Desenvolvimento em Linux, produto GUI/áudio Windows; ninguém define onde se compila e testa. | Repositório em `/workspaces` (Linux); QA depende de runners Windows; Perf usa WPR/WPA. | Definir dev em Windows nativo ou WSL2 + VM Windows com áudio virtual; documentar no README. |
| RC-16 | Média | Métricas de produto inmensuráveis sob a postura de privacidade. | PM §9 pede ativação, retenção semanal, NPS/CSAT; Segurança §3 veda telemetria por padrão. | Pesquisa de beta + telemetria opt-in mínima com prévia, ou reduzir as métricas às observáveis localmente e a entrevistas. |
| RC-17 | Média | "Rede desligada por construção" é retórica enquanto updater e capas online existirem. | Segurança §3/§5 vs PM §6 ("atualização/canal definido antes da beta"). | Inventário de rede por finalidade, feature flags e updater como módulo separado. Medir "sessões sem chamada de rede". |
| RC-18 | Média | Concorrência e runtime não decididos. | Perf §6 cita thread pool; Segurança §7 fixa 1 thread de decode; QA L4 injeta fakes. Ninguém escolhe tokio vs std threads. | ADR: std threads + canais; callback de áudio sem alocação e sem lock; tokio só se houver cliente HTTP. |
| RC-19 | Média | Primeira varredura de 100k em ≤8 min assume 1–5 ms/arquivo, mas a persona usa HD externo. | Perf §2.6–2.7 vs persona com HD externo (PM §3); a M0 é SSD/eMMC. | Adicionar cenário HDD e rebasear para dezenas de minutos, com retomada e cancelamento como requisitos, não como bônus. |
| RC-20 | Alta | Planejamento sem timebox, dono ou artefato executável. | Perf §warning: o repositório só tem README, agentes e `opencode.json`; PM §10 é um roadmap sem prazos nem equipe. | Timebox: decisões congeladas até uma data e um *walking skeleton* em duas semanas (janela, abrir pasta, listar, tocar um arquivo). |

## Três críticas que exigem argumento

**1. A promessa visual/acessível depende de uma decisão que ninguém tomou.** O UI/UX promete diálogos nativos, Narrator, foco e atalhos completos; o Perf admite que a GUI é decisão estética sem spike; o QA prepara três harnesses. Isso é o oposto de decidir cedo demais: é adiar uma decisão irreversível até que três relatórios dependam dela. egui é rápido de iterar, mas acessibilidade imediata e tipografia fina são justamente o ponto fraco histórico de frameworks imediatos; Slint e iced mudam o modelo mental e o custo de teste. Sem spike, qualquer escolha é fé.

**2. Números de conforto viraram metas de engenharia sem medição.** O Perf acerta ao rotular tudo, mas as metas de RAM, startup e scan já influenciam decisões (SQLite, paginação, thread pool) e algumas são internamente inconsistentes (RC-04) ou otimistas (RC-19). O UI/UX também propõe busca em ≤100 ms para 50k faixas e memória <150 MB com 20k. Nada disso foi medido; a única máquina de referência real ainda não existe. O risco é o projeto otimizar contra números inventados.

**3. O planejamento já é maior que o produto.** Doze agentes, cinco relatórios densos, nenhum executável. O PM pede entrevistas, protótipo visual, arquitetura e orçamento antes da UI; o QA quer CI de 12 minutos e soak de 8 horas antes da primeira linha. Boa parte disso é certa, mas a sequência está invertida: processos caros estão sendo definidos antes do que eles vão medir. O critério de saída do planejamento precisa ser explícito.

## As 5 decisões que bloqueiam a implementação

1. **GUI** (egui, Slint ou iced), após spike com a11y, tipografia CJK e licença. Sem isso não há UI, testes de UI nem tema.
2. **Áudio e formatos**: cpal vs WASAPI direto, decoders (symphonia vs Media Foundation) e lista fechada de formatos, com revisão de licença do AAC.
3. **Escala e dados**: 100k oficial, SQLite paginado, identidade/relink de faixa e regra de deduplicação.
4. **Plataforma e distribuição**: Windows 11-only ou com Win10, MSIX vs instalador EXE, e início imediato da assinatura de código (hardware token e certificado de 460 dias são itens de prazo longo).
5. **Escopo congelado do MVP com deadline e dono**, incluindo o critério de saída do planejamento.

## As 3 coisas a remover do escopo

1. **Mini player, bandeja e SMTC/teclas de mídia** → P1. É integração Win32 com pouco retorno no primeiro uso.
2. **Importação M3U e reordenação de playlists** → P1. Exportar M3U basta no MVP; importar é superfície de ataque e parser extra.
3. **Gapless no MVP** (e o critério de aceite correspondente no QA) → P1. É propriedade do backend de áudio, não da biblioteca, e o teste determinístico já está desenhado para quando voltar.

Se ainda faltar fôlego: a tela dedicada de Saúde da biblioteca pode virar seção de Configurações, e múltiplas raízes podem esperar a segunda release.

## Fontes consultadas

Apenas documentos internos: Agente 01 (UI/UX), Agente 03 (Performance), Agente 07 (PM), Agente 08 (QA) e Agente 10 (Segurança), todos em `knowledge/vault/10 - Pesquisa/Relatórios dos Agentes/`. Nenhuma pesquisa externa nova foi feita; o relatório do Agente 02 (Visual) não foi encontrado no vault.
