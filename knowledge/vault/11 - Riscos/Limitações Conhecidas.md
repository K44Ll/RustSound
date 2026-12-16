---
type: riscos
status: vivo
updated: 2026-12-16
tags:
  - rustsound
  - limitacoes
---
# Limitações Conhecidas

## Do planejamento atual
- **Nenhum código existe**: todas as metas de performance são propostas, não medidas.
- **Comparações de GUI sem medição**: RAM/CPU/inicialização de egui, Slint e iced na máquina de referência são **desconhecidos** até o spike.
- **Revisão cruzada incompleta**: o ambiente atingiu o limite de subagentes; apenas o Agente 10 concluiu de forma independente. A auditoria final do Critical Reviewer precisa de nova passada.
- **Fontes de acessibilidade por versão**: o suporte a leitor de tela muda a cada release; os fatos datam de 2026-12-16.

## Do produto (MVP)
- Opus e HE-AAC não são suportados pelo Symphonia 0.6 (não prometer).
- AAC em M4A não tem gapless real no Symphonia 0.6.
- WMA/DSD/APE/WavPack fora do MVP.
- Sem equalizador, letras, scrobbling, sync ou plugins no MVP.
- Sem assinatura de auto-update no MVP (instalador manual assinado é meta de release).
- Sem Linux no MVP (arquitetura preparada).

## Das tecnologias
- egui: API em evolução; alguns widgets têm lacunas de acessibilidade; refinamento visual exige trabalho.
- Slint (se adotado): licença com atribuição ou GPLv3; bugs de acessibilidade abertos; MSRV alta.
- souvlaki: reescrita 1.0 instável; fallback windows-rs necessário.
- Windows 10 é suportado pelo WASAPI do cpal, mas validar em CI real.

## Regra
Toda limitação que afetar a experiência do usuário deve aparecer no guia do produto; toda limitação técnica que afetar uma decisão deve ser ligada a um [[Riscos Técnicos|risco]] ou ADR.

- **Incidente de documentação (2026-12-16)**: relatórios independentes dos agentes 01, 03, 07 e 08 foram sobrescritos por versões consolidadas antes de sua existência ser descoberta; sem Git/lixeira no vault, não são recuperáveis. O Agente 12 atesta que existiam.
- **Processo tardio**: notas de um subagente continuaram aparecendo após os resultados de erro (ver [[Consolidação do Arquiteto-Chefe]]); a autoria exata não é rastreável.