---
type: revisao
rodada: 4-5
status: convergida-por-severidade
data: 2026-12-16
tags: [rustsound, revisao, pendencias]
---
# Revisão Round 4 e 5 - pendências

Relatórios completos em `Round 4/` e `Round 5/`.

## Corrigidos
R4-BE-03, R4-DB-01, R4-FN-04, R4-S-05, R4-V-01, R4-FE-01/02/04, R4-UX-01/02/03, R4-FN-01/02/03/05, R4-A-01, R4-S-02, R4-YT-01, R5-DB-01, R5-UX-01/02/03, R5-BE-01/02, R5-YT-01/03, R5-S-02, R5-S-03, R5-V-01, R5-A11Y-02.

## Abertos
| ID | Severidade | Pendência | Bloqueio |
|---|---|---|---|
| R4-S-03 | Média | APK assinado com debug keystore | precisa de keystore do usuário |
| R5-S-01 | Baixa | retomada mobile re-resolve o stream e reinicia a posição | dispositivo para validar |
| R5-FE-02 | Baixa | Enter ignorado quando widget focado não é clicável | - |
| A-01 | Média | `Player::clear()` pode bloquear a thread da UI | requer motor de áudio próprio |
| A11Y-02 | Média | anúncios/live regions via AccessKit | - |
| R3-S-01 | Média | busca serial bloqueia o controlador | - |
| R3-DB-01 | Média | cursor de sessão com vídeo duplicado | migração de esquema |
| V-01 | Média | tokens visuais parcialmente aplicados | - |

## Convergência
A rodada 5 não trouxe achado novo de severidade alta/média que permaneça aberto. Critério adotado: convergência por severidade, não "zero achados" (revisores adversariais sempre encontram algo).

## Bloqueios externos
- Validação em dispositivo Android real (emulador sem DNS).
- Keystore de release para assinatura.
- Rodada 6 ainda não executada.
