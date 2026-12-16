---
paths:
  - "src/toolchain/osprey-native-website/**"
---

# Website 🌐

- Follow `design-system.md` and the tokens in `src/css/tokens.css`. ❌ new colours, fonts or Tailwind. `/shadcn/` pages take theirs from `src/css/shadcn.css`, held equal to the `@osprey/shadcn` package
- Prose pages use `.prose` classes; CSS budget ≤ 2,000 LOC
- Every page and script path has a Playwright journey; `src/js/site.js` stays at its coverage threshold
- Media lives in `src/assets` (Git LFS) and is used by a page. ❌ unused media
