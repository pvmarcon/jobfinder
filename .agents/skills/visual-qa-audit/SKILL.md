---
name: visual-qa-audit
description: Visual, responsive, accessibility, and bundle-size verification checklist for the JobFinder Preact PWA. Use before finishing any frontend milestone.
---
# Visual & UX QA Audit

## Viewports to Validate
- **Mobile:** `390×844` (iPhone 14/15 class) — verify zero horizontal overflow, 4-line card compactness, >= 44px touch targets.
- **Desktop:** `1440×900` — verify Linear-style master-detail split, readable line lengths, hairline borders, and Command Palette (`⌘K`).

## Functional & A11y Checks
- Keyboard navigation works end-to-end (`J`/`K` select job, `O` open direct link, `S` save, `X` dismiss, `/` or `⌘K` search).
- Dark and Light themes both pass WCAG AA text contrast.
- Empty 24h state renders `"Sem novidades relevantes nas últimas 24h"` and at most 2 updated channels.
- Production Preact JS bundle stays lean (target < 50 KB gzipped).
