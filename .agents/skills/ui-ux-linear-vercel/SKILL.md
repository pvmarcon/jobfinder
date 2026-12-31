---
name: ui-ux-linear-vercel
description: Design system and visual architecture rules for JobFinder inspired by Linear, Orca, and Vercel. Use whenever creating or styling frontend components, tokens, layouts, or interactions.
---
# UI/UX Design System — Linear / Orca / Vercel

## Visual Direction
- **Dark-first** with crisp optional light theme (`[data-theme="light"]`).
- **Surfaces (Dark):**
  - Canvas: `#0A0A0C`
  - Surface 1 (panels/cards): `#111114`
  - Surface 2 (elevated/hover): `#18181C`
  - Hairline borders: `1px solid rgba(255, 255, 255, 0.08)` (hover: `rgba(255, 255, 255, 0.14)`)
- **Typography:**
  - UI: `'Inter', system-ui, -apple-system, sans-serif` with tight heading tracking (`-0.02em`).
  - Metadata / chips / timestamps / scores: `'JetBrains Mono', ui-monospace, monospace`.
- **Semantic Match Accents (restrained, never neon):**
  - `ALTO`: `#22C55E` text on `rgba(34, 197, 94, 0.12)` surface
  - `MÉDIO`: `#F59E0B` text on `rgba(245, 158, 11, 0.12)` surface
  - `BAIXO`: `#A1A1AA` text on `rgba(161, 161, 170, 0.10)` surface

## Strictly Forbidden Clichés
- No purple/violet accents on dark backgrounds.
- No glowing neon borders, gradient headline text, or decorative grid/mesh backgrounds.
- No icon-stuffed bento boxes or over-nested cards (max 1 card surface level).
- No heavy CSS frameworks unless explicitly requested — use Vanilla CSS with `frontend/src/styles/tokens.css`.

## Layout Architecture
- **Mobile (< 1024px):** single-column scannable feed, sticky top bar with horizontal filter chips, compact 4-line job cards.
- **Desktop (>= 1024px):** Linear-style **master-detail split** (compact list on left, rich detail & evidence drawer on right) + Command Palette (`⌘K` / `Ctrl+K`) + keyboard shortcuts (`J`/`K`, `O`, `S`, `X`).
