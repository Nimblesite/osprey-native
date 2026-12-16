# @osprey/design

The kit a design system is built on: a style model, interaction states, colour maths, ARIA roles, a description of what components are made of, and a conformance suite. It names no design system.

| Module | What it does |
| --- | --- |
| `Styles` | Starts a style and applies a list of edits to it; a later edit wins |
| `States` | Names the seven states, and gives a host its six hover, press and focus styles |
| `Colours` | Reads `oklch()` text, fades, layers and measures contrast |
| `Roles` | Says which roles are controls, need a name or draw words |
| `Conformance` | Checks every part in every prop, state and appearance, and names each fault |

[@osprey/shadcn](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/packages/shadcn/README.md) is built on it, and so is the small Material Design 3 package in `tests/material`.

## Tests

```sh
osprey test src/osprey/packages/design/tests/kit
osprey test src/osprey/packages/design/tests/material
```

## Origin and license

Original Osprey code. MIT; see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
