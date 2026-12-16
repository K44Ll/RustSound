---
agente: 10
tema: Segurança e Privacidade
projeto: RustSound
data_referencia: 2026-12-16
status: pesquisa (sem implementação)
---

# Agente 10 — Segurança e Privacidade

**Projeto:** RustSound — player desktop em Rust, Windows primeiro, local-first. **Data de referência:** 2026-12-16. Nenhum código foi escrito.

## 0. Legenda e método

**[F] Fato** (fonte primária, URL no §11) · **[H] Hipótese** · **[R] Recomendação** · **[Ri] Risco**.

Adversário assumido: arquivos vindos de fontes não confiáveis (download, pendrive, compartilhamento); outro processo na mesma conta; servidor de atualização comprometido; erro honesto do próprio código. **Fora de escopo:** Administrador/SYSTEM ou kernel — nesse cenário não há garantia possível para um app em espaço de usuário.

## 1. Ativos e fronteiras de confiança

| Ativo | Por que importa | Confiança |
|---|---|---|
| Biblioteca (caminhos, tags, capas) | Conteúdo hostil entra no processo | **Não confiável** |
| Estado (playlists, fila, histórico, favoritos) | Revela gosto e rotina — dado pessoal | Escrita confiável, **leitura não** (backup/corrupção) |
| Tokens futuros (scrobbling) | Vazamento posta em nome do usuário | **Sensível** |
| Binário e updates | Compromisso = execução de código | **Crítico** |
| Configuração importada | Pode redirecionar caminhos e endpoints | **Não confiável** |
| Logs e crash dumps | Contêm caminhos, nomes, histórico | **Sensível** |
| Crates de terceiros | Rodam com todos os privilégios do app | **Parcialmente confiável** |

Fronteiras: arquivo→parser (a mais crítica); usuário→UI; app→rede (fechada por padrão); app→SO (ACL, registro, associação); build→binário distribuído; plugin→núcleo.

## 2. Superfícies de ataque

### 2.1 Decodificadores de áudio

**[F]** O RustSec registra avisos reais em crates de mídia: `claxon` RUSTSEC-2018-0004 (CVE-2018-20992) expunha memória não inicializada a partir de bitstream malicioso; `image` RUSTSEC-2020-0073; e `zip` RUSTSEC-2025-0168 (CVE-2025-29787), em que symlinks no arquivo permitiam escrita arbitrária na extração.

**[F]** Em 2026-12-16 o advisory-db **não tem entradas** para `lofty` nem `symphonia` — ausência de aviso, não de bug.

**[R]** Tratar todo decoder como hostil: thread separada, `catch_unwind`, limites do §7, e nunca confiar em duração/canais/taxa declarados no cabeçalho — validar contra o fluxo real. **[Ri]** Um decoder inseguro transforma "abrir música" em execução de código.

### 2.2 Metadados e capas

Ameaças: strings gigantes, caracteres de controle, override bidirecional (U+202E) falsificando nomes na UI, markup injetado em letras, SVG com referências externas, bombas de descompressão em PNG/JPEG.

**[R]** Normalizar Unicode (NFC), remover C0/C1 e U+202A–U+202E/U+2066–U+2069, truncar em 64 KB por campo e 4 MB por arquivo. **Não renderizar SVG**; converter para bitmap com limites. Texto renderizado como texto, nunca como markup.

### 2.3 Caminhos, symlinks e junctions

**[F]** O Windows tem caracteres reservados, nomes de dispositivo (`CON`, `NUL`, `COM1`…) e MAX_PATH de 260 caracteres, removível só por configuração explícita. **[F]** `std::fs::canonicalize` usa `CreateFile`/`GetFinalPathNameByHandle` e devolve o formato estendido (`\\?\`), incompatível ao repassar o caminho a outro processo.

Ameaças: CWE-22 (path traversal) e CWE-59 ("Zip Slip") — um link dentro da biblioteca aponta para `C:\Windows\System32` e uma operação de organizar arquivos escreve fora do escopo.

**[R]** Resolver o caminho real antes de escrever; comparar **componentes** com a raiz canônica (não `starts_with` de string); recusar destino fora da raiz; detectar reparse points com `FILE_FLAG_OPEN_REPARSE_POINT` e decidir explicitamente se segue; nunca usar `%TEMP%` para estado.

### 2.4 Biblioteca, playlists e "abrir com"

`.m3u`/`.pls` podem conter URLs, caminhos absolutos e `file://`. Se o app resolve URLs, vira cliente HTTP acionado por arquivo — quebra do local-first.

**[R]** No MVP, playlists só aceitam caminhos locais; URL é ignorada com aviso, salvo opt-in. Limitar a 100 mil entradas e 16 MB. Argumentos de CLI/associação são não confiáveis: sem expansão de variáveis, sem shell, sem curingas.

### 2.5 Banco local (SQLite)

**[F]** O SQLite exige, para SQL/banco não confiáveis, `SQLITE_DBCONFIG_DEFENSIVE`, `PRAGMA trusted_schema=OFF` e limites via `sqlite3_limit()`; é fuzzado extensivamente, mas "bugs acontecem".

**[R]** Banco defensivo, `trusted_schema=OFF`, sem funções/virtual tables customizadas, limites de página/SQL/anexos, migrações versionadas e transacionais, esquema validado ao restaurar backup. **[Ri]** CWE-502 aplica-se a qualquer estado que o app desserialize.

### 2.6 Importação de configurações

Ameaças: `library_roots` apontando para `C:\`, endpoint de scrobbling para host do atacante, plugins habilitados, atalhos sequestrados.

**[R]** Esquema fechado e versionado (`deny_unknown_fields`), validação por campo, allowlist de hosts, e **confirmação explícita** para mudanças de rede, caminhos de escrita ou execução. Importação nunca liga telemetria ou rede.

### 2.7 Atualização

Ver §5: assinatura do manifesto **e** do instalador, HTTPS, rollout escalonado, rollback testado.

### 2.8 Plugins futuros

**[R]** Apenas WebAssembly (wasmtime) com modelo de capacidades: sem FS/rede por padrão, host functions explícitas, limites de memória/CPU/saída, manifesto assinado com permissões exibidas. **Nunca** carregar DLL nativa de diretório do usuário.

### 2.9 Logs e crash dumps

**[F]** O OWASP Logging Cheat Sheet veda logar tokens, senhas, PII sensível, chaves e strings de conexão; CWE-532 é exatamente isso.

**[R]** Nível configurável, rotação, retenção curta; caminhos reduzidos a hash ou nome de arquivo; nunca logar tags, histórico ou tokens. Crash dumps **desligados por padrão**, locais, com prévia do conteúdo antes de qualquer envio manual.

### 2.10 Atalhos globais

**[F]** `RegisterHotKey` associa a combinação a janela/thread e entrega `WM_HOTKEY`. **[R]** Só combinações escolhidas pelo usuário, sem padrão que sequestre teclas; detectar conflito e falhar visivelmente; nunca logar teclas.

## 3. Local-first e privacidade por padrão

1. **Rede é opt-in e granular**: o binário base não tem cliente HTTP ativo; cada finalidade (update, scrobbling, capas online) tem consentimento próprio.
2. **Sem telemetria por padrão** — nem "anônima"; coleta opcional com prévia exata do payload.
3. **Nada externo no caminho crítico**: tocar música não depende de API, CDN ou fonte web.
4. **Scrobbling opt-in explícito**, com escopo visível ("artista, faixa, álbum, horário"), pausa e remoção do token.
5. **Privilégio mínimo**: instalação por usuário, sem admin, serviço, driver ou tarefa privilegiada.
6. **Transparência**: tela "Privacidade" com o que é gravado, onde, por quanto tempo e o que sai da máquina (nada, por padrão).

**[Ri]** Com qualquer cliente HTTP embutido, "local-first" passa a depender de disciplina, não de arquitetura. Módulo/feature flag separado é o que torna a promessa verificável.

## 4. Onde armazenar dados no Windows

**[F]** `FOLDERID_LocalAppData` = `%LOCALAPPDATA%` (`%USERPROFILE%\AppData\Local`); `FOLDERID_RoamingAppData` = `%APPDATA%`; `FOLDERID_LocalAppDataLow` = `%USERPROFILE%\AppData\LocalLow`.

| Dado | Caminho | Motivo |
|---|---|---|
| Banco | `%LOCALAPPDATA%\RustSound\library.db` | Específico da máquina; não sincronizar |
| Config | `%LOCALAPPDATA%\RustSound\config.toml` | Evita roaming de caminhos absolutos |
| Cache de capas | `%LOCALAPPDATA%\RustSound\cache\` | Descartável |
| Logs / dumps | `...\logs\` e `...\crashes\` | Retenção curta; dumps opt-in |
| Instalação | `%LOCALAPPDATA%\Programs\RustSound\` ou MSIX | Sem elevação |
| Segredos | Arquivo cifrado com DPAPI | Ver abaixo |

**[F]** `CryptProtectData` (DPAPI) cifra dados que, tipicamente, só o mesmo usuário logado — e na mesma máquina — decifra. **[R]** Usar DPAPI com entropia por app para tokens; nunca texto claro, nunca em exportação de config.

**[R]** DACL explícita nos diretórios (usuário, SYSTEM, Administradores com controle total; remover `Users`/`Everyone` herdados). **[H]** A herança de `%USERPROFILE%` já restringe à conta, mas a ACL explícita protege contra herança alterada. Não usar `%PROGRAMDATA%` (admin, gravável por outros) nem `%TEMP%` para estado, e não gravar ao lado das músicas (pastas podem ser somente leitura ou de rede).

## 5. Integridade de atualização e code signing

**[F]** O CA/Browser Forum exige validade máxima de **460 dias** para certificados de code signing emitidos a partir de **2026-03-01**, e, desde **2023-06-01**, chave privada em módulo criptográfico de hardware. **[F]** O `signtool` exige `/fd` e `/td` e recomenda SHA-256.

**[F]** O SmartScreen avalia reputação de URL, arquivo, app e certificado; sem reputação, trata como risco maior e avisa. **[F]** O Smart App Control bloqueia por padrão código desconhecido/não assinado. **[F]** A Microsoft renomeou "Trusted Signing" para "Artifact Signing".

**[F]** Para MSIX/App Installer: pacote assinado por certificado confiável no dispositivo, identidade/publisher consistentes, URLs HTTPS que devolvem o arquivo real e URL do `.appinstaller` estável. **[F]** O updater do Tauri exige assinatura (não desabilitável), força HTTPS em produção e avisa que perder a chave privada impede atualizar quem já instalou.

**[R]** Camadas: (1) manifesto de release (versão, SHA-256, tamanho, notas) assinado com Ed25519/minisign, chave pública embutida; (2) instalador com Authenticode + timestamp RFC 3161, para a assinatura sobreviver à expiração dos 460 dias; (3) verificação independente de TLS — HTTPS **e** hash/assinatura, pois TLS não protege contra servidor comprometido; (4) rollout 1%→10%→50%→100%, canais stable/beta e kill switch no manifesto; (5) rollback com versão anterior retida, troca atômica, migrações compatíveis nos dois sentidos e backup do banco antes de migrar; (6) chaves em HSM/token offline, dois responsáveis, rotação documentada.

**[Ri]** Sem assinatura, o Smart App Control pode bloquear silenciosamente em máquinas novas e o SmartScreen exibirá aviso.

## 6. Cadeia de suprimentos

**[F]** `cargo-audit` audita o `Cargo.lock`; `cargo-deny` faz lint do grafo com *advisories*, *bans*, *licenses* e *sources*; `cargo-vet` garante auditoria de dependências com auditorias importadas e publishers confiáveis. **[F]** O NIST SSDF (SP 800-218 v1.1) é a referência de processo, e o OWASP Top 10:2025 inclui **A03 Software Supply Chain Failures** e **A08 Software and Data Integrity Failures**.

**[R]** `Cargo.lock` versionado e CI com `--locked`; nenhuma dependência `git` ou de registry alternativo sem justificativa registrada; `cargo-deny` bloqueante para avisos, licenças fora da allowlist (MIT/Apache-2.0/BSD/ISC/MPL-2.0) e fontes desconhecidas; `cargo-audit` **diário**, não só no PR, porque avisos surgem sem mudança de código. Fixar versão exata (`=`) nos crates que fazem parsing (`symphonia`, `lofty`, `image`) e atualizar deliberadamente; desligar *default features* não usadas (cada codec é superfície). Antes de adicionar crate: repositório de origem, mantenedor, histórico de avisos, atualidade e risco de typosquatting. `cargo-vet` para o conjunto que toca bytes não confiáveis. Builds reprodutíveis (`--remap-path-prefix`, `SOURCE_DATE_EPOCH`) com hash publicado e, idealmente, atestação de proveniência (SLSA); nenhum segredo de assinatura em builds de PR.

**[Ri]** CWE-1104: decoder abandonado vira vulnerabilidade permanente. Critério: 12 meses sem atualização → substituir.

## 7. Isolamento de parsers e limites de recursos

CWE-400 é o risco mais provável no dia a dia: um arquivo de 4 KB pode declarar duração infinita ou capa de dimensões enormes.

| Recurso | Limite (MVP) |
|---|---|
| Áudio | 1 GB; 6 h; ≤ 384 kHz; ≤ 8 canais |
| Capa | 32 MB comprimido; 8192×8192; 256 MB decodificado; sem SVG |
| Tags | 64 KB por campo; 4 MB total |
| Playlist | 100 mil entradas; 16 MB |
| Banco | 2 GB; cache limitado; timeout de consulta |
| Decode | watchdog de 30 s no *probe*; cancelamento cooperativo |
| Concorrência | 1 thread de decode no MVP, fila com prioridade |

**[R]** MVP: thread dedicada, `catch_unwind`, limites acima, cancelamento ao trocar de faixa. Pós-MVP: **processo separado** de decodificação com Job Object (limite de memória/CPU, kill ao estourar) e, se possível, token de baixa integridade/AppContainer — um exploit no decoder não compromete o processo que tem o banco aberto.

## 8. Política de retenção

| Dado | Padrão | Controle |
|---|---|---|
| Logs | 7 dias / 10 MB, rolando | Apagar agora; nível |
| Crash dumps | desligado; se ligado, 30 dias, local | Revisar e apagar |
| Histórico | mantido até o usuário limpar | "Limpar histórico" em 1 clique |
| Cache de capas | LRU 500 MB | Limpar cache |
| Backups de migração | 2 versões, 30 dias | Apagar |
| Update baixado | removido após instalar | — |
| Desinstalação | pergunta se remove todos os dados | Sim/Não explícito |

## 9. Checklists

**MVP (bloqueante para release):** (1) nenhum cliente HTTP no binário base, rede desligada por construção; (2) limites do §7 testados com arquivos malformados; (3) sanitização de tags e proibição de SVG; (4) canonicalização + checagem de raiz antes de escrever, symlinks recusados por padrão; (5) SQLite defensivo com `trusted_schema=OFF` e migrações transacionais; (6) DACL explícita em `%LOCALAPPDATA%\RustSound`, nada em `%PROGRAMDATA%`/`%TEMP%`; (7) logs sem PII/tokens, dump desligado; (8) `Cargo.lock` + `cargo-audit` + `cargo-deny` bloqueantes no CI; (9) instalador assinado com timestamp e manifesto de update verificado; (10) importação de config com esquema fechado e confirmação para rede/caminhos; (11) fuzz *smoke* nos parsers de tag/capa; (12) tela de privacidade com coleta e retenção.

**Pós-MVP:** (13) processo de decode isolado com Job Object; (14) scrobbling opt-in com token em DPAPI e prévia do payload; (15) rollout escalonado com kill switch e rollback automatizado; (16) builds reprodutíveis + proveniência; (17) plugins apenas WASM com capacidades; (18) auditoria externa dos parsers e `cargo-vet` completo; (19) corpus de arquivos hostis na CI; (20) revisão anual do modelo de ameaças.

## 10. Riscos residuais

- **[Ri]** Rust reduz, mas não elimina corrupção de memória: dependências `unsafe` e bindings C seguem expostos.
- **[Ri]** Assinatura protege a distribuição, não a máquina: atacante na mesma conta pode substituir o binário.
- **[Ri]** Criptografar o banco (SQLCipher) com chave no mesmo perfil gera falsa segurança; preferir ACL + DPAPI e documentar com honestidade.
- **[Ri]** Certificado de 460 dias e assinatura em hardware exigem processo; sem ele, releases atrasam e usuários ficam em versões vulneráveis.
- **[H]** A ausência de avisos RustSec para `symphonia`/`lofty` pode refletir baixa cobertura de auditoria, não segurança comprovada.

## 11. Fontes (acesso em 2026-12-16)

1. RustSec — https://rustsec.org/ ; RUSTSEC-2018-0004, RUSTSEC-2020-0073, RUSTSEC-2025-0168, RUSTSEC-2026-0367 — https://rustsec.org/advisories/
2. SQLite, "Security" — https://www.sqlite.org/security.html
3. Known Folder IDs — https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid
4. `CryptProtectData` — https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata
5. Naming Files, Paths, and Namespaces — https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
6. Smart App Control — https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview
7. Microsoft Defender SmartScreen — https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/
8. App Installer (MSIX) — https://learn.microsoft.com/en-us/windows/msix/app-installer/app-installer-file-overview
9. Artifact Signing (ex-Trusted Signing) — https://learn.microsoft.com/en-us/azure/trusted-signing/overview
10. SignTool — https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool
11. RegisterHotKey — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey
12. CA/Browser Forum, Code Signing BRs — https://cabforum.org/working-groups/code-signing/requirements/
13. OWASP Top 10:2025 — https://owasp.org/Top10/2025/
14. OWASP ASVS 5.0.0 — https://owasp.org/www-project-application-security-verification-standard/
15. OWASP Logging Cheat Sheet — https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html
16. OWASP Deserialization Cheat Sheet — https://cheatsheetseries.owasp.org/cheatsheets/Deserialization_Cheat_Sheet.html
17. OWASP File Upload Cheat Sheet — https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html
18. CWE-22/59/400/502/532/1104 — https://cwe.mitre.org/data/definitions/22.html
19. cargo-deny — https://embarkstudios.github.io/cargo-deny/
20. cargo-vet — https://mozilla.github.io/cargo-vet/
21. Tauri v2 Updater — https://v2.tauri.app/plugin/updater/
22. Reproducible Builds — https://reproducible-builds.org/docs/
23. NIST SP 800-218 (SSDF v1.1) — https://csrc.nist.gov/pubs/sp/800/218/final
24. Rust `fs::canonicalize` — https://doc.rust-lang.org/std/fs/fn.canonicalize.html
