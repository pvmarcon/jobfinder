---
name: regional-marilia-radar
description: Domain knowledge and regional detection rules for IT internships in Marília (SP) and nearby cities plus ASSERTI and local employers. Use when tuning location detection or regional company connectors.
---
# Regional Marília (SP) Radar

## Target Municipalities
Accept onsite or hybrid IT internships located in:
- **Marília (SP)**
- **Oriente (SP)**
- **Vera Cruz (SP)**
- **Garça (SP)**
- **Pompeia (SP)**
- **Bauru (SP)**

## Priority Regional Sources
- **Mural ASSERTI:** `https://asserti.org.br/category/vagas/` (WordPress REST API + RSS fallback)
- **Key Regional Companies:**
  - Tray / LWSA (Marília)
  - DSIN (Marília)
  - STi3 (Marília)
  - Persys (Marília)
  - Jacto (Pompeia)
  - Marilan (Marília)
  - Paschoalotto (Bauru / Marília)
  - Prefeitura de Marília (editais/estágio TI)

## Detection Rules
- Normalize accents (`marília` == `marilia`, `garça` == `garca`, `pompéia` == `pompeia`).
- If a source has `region_hint` in `contracts/sources.toml` and the job text does not explicitly state another distant city, infer `LocationScope::MariliaRegion`.
- Apply `regional_marilia_bonus` from `contracts/profile.toml` to prioritize local opportunities alongside Brazil-wide remote internships.
