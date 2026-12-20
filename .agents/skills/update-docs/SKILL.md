---
name: update-docs
description: Brings Osprey Native's docs, mostly the website docs, in line with the code and the messaging brief. Fixes wrong and stale facts first, runs every documented step, cuts fluff, and structures each page concept → examples → screenshots. Use when the user says "update docs" or "fix the docs", after a feature lands, and from /submit-pr before every push.
---
# Update Docs 📝

🎯 Accuracy first: wrong docs are bugs. Fluff second, style last. 📣 Read [the Osprey Native messaging brief](../../../docs/messaging/osprey-native.md) (its line, answer and pillars) first; every word follows it.

**Scope:** the branch's diff (`git diff origin/main...HEAD --stat`): each changed behaviour needs its page. Standalone: everything since the docs last changed. **Mostly** the website docs, `src/toolchain/osprey-native-website/src/docs/` (bridge, hosts, capabilities, first app), its homepage and blog; then `README.md`, package READMEs, `docs/specs/`.

1. 🔎 **Facts** from the code, never memory:
- **APIs:** `@osprey/native` exports and the `native.td` bridge schema; **hosts and platforms:** what each host kit actually ships
- **Commands:** `make help` and the released `osprey` CLI; **versions:** `gh release view --json tagName`
   Wrong → fix. Removed → delete. Not shipped → `🚧 not released yet` or remove
2. ✅ **Run every step** exactly as written: every code sample builds and runs on the hosts it claims (macOS, iOS, Windows, Android, web). A failing step is a doc bug or a `/fix-bug`
3. 🧱 **Each page:** the concept in 1–3 sentences, then real examples with real output, then screenshots or video where there is UI (descriptive `alt`), then rules
4. ✂️ **Cut** filler ("seamlessly", "robust", "powerful", "leverage", "simply", "comprehensive"), hedges and repetition. Numbers over adjectives
5. 🌐 **Light audit** of changed pages: title and meta description, links, headings, `alt` text. `make website` passes
6. 📋 Commit with explicit paths; report facts fixed, steps run, pages changed
