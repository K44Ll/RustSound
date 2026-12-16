---
type: performance
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - performance
  - metas
---
# Metas e Métricas

> [!warning] Todas as linhas são **METAS PROPOSTAS** (ou "Desconhecido"). Nada foi medido ainda - não há código. Ver [[Benchmarks]].

## Máquinas de referência (proposta)
| Máquina | Especificação | Papel |
|---|---|---|
| Mínima | 4 núcleos (2018), 8 GB RAM, SSD SATA, áudio integrado, Windows 10 22H2, tela 1080p | Experiência aceitável |
| Esperada | 6-8 núcleos (ex.: Ryzen 5 5600 / i5-12400), 16 GB, NVMe, Windows 11, 1440p | Alvo principal |

## Metas (propostas)
| Métrica | Esperada | Mínima | Categoria |
|---|---|---|---|
| Inicialização fria até interativa | ≤ 1,5 s | ≤ 3,0 s | Meta |
| Inicialização quente (DB existente) | ≤ 0,8 s | ≤ 1,5 s | Meta |
| CPU ociosa (média 60 s) | < 0,1% | < 0,5% | Meta |
| RAM ociosa (RSS, 1000 faixas) | ≤ 80 MB | ≤ 150 MB | Meta |
| RAM em reprodução | ≤ 120 MB | ≤ 200 MB | Meta |
| CPU em reprodução (média 60 s) | ≤ 2% de um núcleo | ≤ 5% | Meta |
| Latência de entrada → frame (p95) | ≤ 50 ms | ≤ 100 ms | Meta |
| Frame p95 rolando 100k linhas | ≤ 16,7 ms | ≤ 33 ms | Meta |
| Busca em 100k faixas (p95) | ≤ 100 ms | ≤ 250 ms | Meta |
| Varredura 10k faixas (SSD, tags locais) | ≤ 60 s | ≤ 5 min | Meta |
| Varredura incremental (100 novos) | ≤ 5 s | ≤ 15 s | Meta |
| Crescimento de RSS após soak 24 h | ≤ 5 MB | ≤ 20 MB | Meta |
| Underruns de áudio durante scan | 0 | 0 | Meta |

## Justificativa das metas (não são fatos)
- Inicialização: binário nativo sem rede e com carregamento lazy deve ser rápido; o número exato depende da GUI e do DB e será validado no spike.
- RAM: depende do backend gráfico (wgpu/glow), atlas de fontes e cache de capas; 80 MB é ambicioso e pode mudar após medição.
- CPU em reprodução: decodificação FLAC/MP3 é barata em CPU moderna, mas o buffer e a taxa do dispositivo influenciam.
- Varredura: dominada por I/O; HDD/NAS devem ser muito mais lentos - por isso a coluna Mínima.

## Métricas de acompanhamento contínuo
- Frame time p95/p99, RSS, CPU, underruns, tempo de scan por 1k arquivos, consultas SQL lentas (>50 ms), tamanho do binário.

## Métricas rejeitadas
- FPS máximo "quanto mais melhor": o alvo é fluidez a 60 Hz com custo ocioso zero.
- Tempo de build como métrica de produto (secundário).
