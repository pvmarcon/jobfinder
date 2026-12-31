---
name: mobile-ux-ergonomics
description: Mobile-first UX ergonomics, 4-line card contract, touch targets, PWA readiness, and 24h empty-state rules for JobFinder. Use when designing or modifying mobile feed cards, digest outputs, or responsive flows.
---
# Mobile-First UX Ergonomics

## 4-Line Job Card Contract
Every job card in the mobile feed and text digest MUST fit within **4 compact scannable lines**:
1. `[ALTO|MÉDIO|BAIXO] Título • Empresa (Remoto / Marília-SP)`
2. `Req.: resumo curto + motivo do match`
3. `Link: URL direta limpa | Fonte | Prazo (se houver)`
4. *(Optional in UI only)* Quick action row: `Abrir vaga` (primary), `Salvar`, `Descartar`, `Copiar`.

## Touch & Readability Rules
- Minimum touch target: **44×44px** on all primary buttons, filter pills, and links.
- Clean URLs only: strip `utm_*`, `fbclid`, `gclid`, `ref`, and tracking params before rendering.
- Zero layout shift: use fixed-height skeletons during loading.
- Fast scanning: highlight `24h` freshness indicator clearly; default view prioritizes last 24h with 1-tap toggle to 7d.

## Empty 24h Fallback Contract
When there are zero new relevant jobs in the last 24 hours:
- Show the exact message: `Sem novidades relevantes nas últimas 24h`
- List **at most 2 recently updated channels** with direct tappable links.
- Provide a 1-tap button to switch to the `7 dias` window.
