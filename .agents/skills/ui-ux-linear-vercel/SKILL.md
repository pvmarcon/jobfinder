---
name: ui-ux-linear-vercel
description: Design system and visual architecture rules for JobFinder inspired by X (Twitter), orca.dev, and Linear. Use whenever creating or styling frontend components, tokens, layouts, or interactions.
---
# UI/UX Design System — X + orca.dev Startup Aesthetic

## Visual Direction
- **Pure-black Dark-first (`#000000`)** inspired by X, with elevated rounded startup surfaces (`#0E1014`) and crisp optional light mode (`[data-theme="light"]`).
- **Surfaces (Dark):**
  - Canvas: `#000000`
  - Card / Panel surface: `#0E1014` (`border-radius: 18px`)
  - Elevated / Hover surface: `#15181F`
  - Hairline borders: `1px solid rgba(255, 255, 255, 0.09)` (hover: `rgba(255, 255, 255, 0.18)`)
  - High-contrast solid pill CTA (`Abrir`, `Copiar Digest`): `#FFFFFF` background, `#09090B` text (`border-radius: 999px`)
- **Typography:**
  - UI & Headings: `'Plus Jakarta Sans', -apple-system, BlinkMacSystemFont, sans-serif` (`-0.02em` heading tracking).
  - Metadata / chips / badges / shortcuts: `'Geist Mono', ui-monospace, monospace`.
- **Semantic Match Accents (restrained, never neon):**
  - `ALTO`: `#22C55E` text on `rgba(34, 197, 94, 0.12)` pill
  - `MÉDIO`: `#F59E0B` text on `rgba(245, 158, 11, 0.12)` pill
  - `BAIXO`: `#A1A1AA` text on `rgba(161, 161, 170, 0.10)` pill

## Strictly Forbidden Clichés
- No purple/violet accents on dark backgrounds.
- No glowing neon borders, gradient headline text, or decorative grid/mesh backgrounds.
- No icon-stuffed bento boxes or over-nested cards.
- Use Vanilla CSS with `frontend/src/styles/tokens.css` (no heavy CSS frameworks).

## Layout Architecture
- **Desktop (>= 1180px):** 3-column X-style layout — sticky left filter/nav rail (`236px`), central rounded card timeline (`<= 640px`), and sticky right `DetailPane` card + Command Palette (`⌘K`) + keyboard shortcuts (`J`/`K`, `O`, `S`, `X`).
- **Mobile (< 1024px):** clean sticky topbar, horizontal pill filter bar, X-style rounded cards (`18px`) with company monogram avatar + inline action bar, and a `20px` rounded Bottom Sheet on card tap.
