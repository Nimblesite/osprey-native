# Orrery

The Solar System on any day from 1800 to 2050, drawn from NASA JPL's orbital elements. Watch it turn, visit the day Jupiter met Saturn, or tell it what you want to see.

You can drive all of it in plain words, so a voice or an AI agent can too:

> Show me Mars on 27 August 2003
>
> Go faster
>
> Take me to the transit of Venus

It answers in a sentence that says what it did. When it does not understand, it says so and changes nothing.

## Run it

From this folder:

```sh
osprey test test          # the suite: no window, no host
osprey . --check          # type-check the app
```

`self-test.json` drives the app through a real host by label and takes the pictures in `goldens/`.

## How it is built

| File | What it does |
| --- | --- |
| [`src/planets.ospml`](src/planets.ospml) | The eight orbits, Kepler's equation and the angles between planets |
| [`src/days.ospml`](src/days.ospml) | Calendar days to days since J2000, and back |
| [`src/voyage.ospml`](src/voyage.ospml) | The store and every change to it |
| [`src/talk.ospml`](src/talk.ospml) | Commands in plain words |
| [`src/say.ospml`](src/say.ospml) | Distances, light time and where to look, in sentences |
| [`src/view.ospml`](src/view.ospml) | The sky, the panel, the controls and the theme |

## Accessible by design

- Every planet is a named button in the accessibility tree, at least 24 units across, though Mercury is drawn 8 wide.
- The planet you follow has a white ring and a heavier name, never colour alone.
- Every text colour meets WCAG AA in light and dark. The suite works out the ratios.
- Time can always be paused.

## How right is it?

The suite checks it against the astronomical record: how close Mars came in 2003, 2018 and 2020, Earth's nearest and farthest points from the Sun in 2020, the 2012 transit of Venus and the 2020 meeting of Jupiter and Saturn. Distances there agree to within 0.001 AU. Orbits are drawn with distances shrunk by their square root, or Neptune would leave Mercury no room.

Elements: E. M. Standish, *Keplerian Elements for Approximate Positions of the Major Planets*, JPL.
