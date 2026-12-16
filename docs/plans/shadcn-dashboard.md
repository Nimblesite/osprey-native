# Plan: shadcn's Dashboard, in Osprey [SHADCN-DASHBOARD]

Port shadcn's standard sample app, the `dashboard-01` block at the release pinned in `tests/oracle/stage.ospml`, to
`src/osprey/examples/shadcn_dashboard`: sidebar, header, four metric cards, the visitors chart and the documents table.

**Not started (16 December 2026).** The [gallery](shadcn-gallery.md) comes first, and its painter is what will draw this.

## Rules

- **[SHADCN-DASHBOARD-ANYWHERE] It MUST run in a browser and out of one.** One source tree opens as a native window on
  the FerroUI host and as a page on the web host. No host-specific code in the app, no feature missing from either, and the
  same journey passes on both. A change that breaks one is not done.
- **[SHADCN-DASHBOARD-STYLE]** Every size, colour, corner, weight and state comes from `@osprey/shadcn`. ❌ a copied number
  where the package has one; a style the package lacks is a gap to fix there.
- **[SHADCN-DASHBOARD-DATA]** The words, figures, 91 days of visitors and 68 documents are upstream's own, unchanged.
- **[SHADCN-DASHBOARD-A11Y]** WCAG 2.2 AA. Every control has a plain, unique label, a keyboard way in and a visible focus
  ring; the chart can be read without seeing it. An agent can do everything a person can ([UI-MACHINE-A11Y]).
- **[SHADCN-DASHBOARD-GOLDENS]** Light, dark, sidebar closed, filtered and narrow screens have goldens on each host,
  taken by tests and held by `osprey-native goldens` ([NATIVE-GOLDENS]).

## How it is drawn

On a `Scene`, which both hosts draw, because `@osprey/shadcn` returns style data and no host maps it to its own controls yet.
Text entry uses the host's own fields, for input methods and screen readers. When `Styled` lands
([design-native-styled](design-native-styled.md)), controls move onto it.

## Checklist

- [ ] FerroUI draws scene text weight, measured alignment, gradients and dashes (#87)
- [ ] The styles the block needs and `@osprey/shadcn` lacks: sidebar, chart, drawer, avatar, toggle group
- [ ] Data, sorting, filtering, paging and selection, tested with no host
- [ ] Sidebar, header, cards, chart and table drawn from the package's styles
- [ ] Pointer, keyboard and labels reach every control
- [ ] The journey and goldens pass on FerroUI's headless window
- [ ] The same journey and goldens pass in a browser
- [ ] CI runs both; the website shows it
