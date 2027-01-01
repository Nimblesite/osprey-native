# Flock

Flock is an arcade herding game written entirely in Osprey with `@osprey/native`. Steer the sheepdog, guide boids into the translucent pen on the right, and avoid the hawks. Rescued birds score one point. Each cleared round adds 500 birds and one hawk, up to 20,000 birds and six hawks; the best five scores persist in `flock-scores.json`.

## Controls

- **Arrow keys:** move the sheepdog while held.
- **Pointer:** hold to steer toward a position in the field.
- **P** or **Escape:** pause or resume.
- **Settings:** choose the flock size for the next round. Your best five rounds are kept between runs.

## Run

From the root of an Osprey workspace, ospreylang with this repository laid over it by `make _workspace` at its root, with the compiler built:

```sh
make -C src/toolchain/targets/macos flock                                          # 1,000 birds
make -C src/toolchain/targets/windows flock                                        # Windows: the same, sandboxed on the WinUI host
```

From this repository's root, on the FerroUI host:

```sh
make _ferroui-run APP_DIR=src/osprey/examples/flock ARGS="--flock 5000"    # any size from 1 to 20,000
make _ferroui-app-self-test FERROUI_APPS=src/osprey/examples/flock         # self-test.json, with no window
```

## How it stays fast

- **Resident session.** [`main.ospml`](main.ospml) keeps the framework's `Surface` in a file-scope cell between the host's `argument`, `open` and `event` calls, so a frame never serializes or parses the flock ([NATIVE-SHM-BOUNDARY](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/packages/native/README.md)).
- **Shared frame.** The field, HUD and panel cross as the view rows the host reads in place, and each bird's disc rides beside them as a scene row of the canvas it belongs to; nothing is encoded in either direction ([NATIVE-SHM-VIEW](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/packages/native/README.md), [NATIVE-SHM-SCENE](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/packages/native/README.md)).
- **Bounded steering.** [`steering.ospml`](src/steering.ospml) reads the flock as float lists sorted by cell, and each bird steers by its first seven flockmates within eight units, the topological rule real starling flocks follow (Ballerini et al., PNAS 2008). The walk carries its sums as arguments and allocates once per bird; alternate halves of the flock look for flockmates each frame.

## Test

```sh
./target/release/osprey test src/osprey/examples/flock/test
```

The tests drive the typed host event boundary every host calls ([NATIVE-SHM-EVENT](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/packages/native/README.md)), including movement, rescue, predation, pause, rounds, the scene the field drew, score loading, launch sizes and the steering rules.

`make _desktop-app-suites` at this repository's root runs it with the other desktop apps' suites, with line coverage.
