---
layout: layouts/docs.njk
title: "Build Your First App"
lead: "Build a complete Osprey Native app from scratch — typed state slices, compiler-derived signals, semantic views, pure update, capability requests, and headless tests."
section: "Getting Started"
prevUrl: /docs/
prevTitle: "Overview & Get Started"
permalink: /docs/first-app/
nextUrl: /docs/install/
nextTitle: "Install Osprey Native"
---

Every Osprey Native application follows the same deterministic loop. A host event arrives, `@osprey/native` resolves the control's binding ordinal to your typed action, your pure `update` function produces the next store and any capability requests, and keyed regions rebuild only the parts of the view whose signal slices changed.

Below is a complete walkthrough of the minimal two-slice app (`src/toolchain/hosts/gpui/probe/src/probe.ospml`) that runs on every host.

## 1. Declare state slices and actions

Each slice in your store gets its own record type because a slice's type is its `Signal<T>` identity. Actions form a closed union so every `match` is verified exhaustively at compile time.

```ospml
namespace probe

import ui::Ui
import ui::Keyed
import ui::Runtime
import ui::Symbols
import ui::Requests
import ui::Messages

type Tally =
    tally : int

type Memo =
    memo : string

type Store =
    counter : Tally
    note : Memo

type Act = Increment | Typed | Load
```

## 2. Read slices through compiler-derived signals

Instead of passing callbacks or declaring manual dependency arrays, read each slice with `perform Signal<T>.read ()`. The compiler records which slice each region depends on.

```ospml
tallySlice () = perform Signal<Tally>.read ()
memoSlice ()  = perform Signal<Memo>.read ()

tallied () = (tallySlice ()).tally
memoed ()  = (memoSlice ()).memo

actioned (label, symbol, act) = Ui::button (label, (Symbols::name symbol), act)

rootView () = Ui::column [
    Ui::text "Count ${tallied ()}",
    actioned ("Add", ui::Add, Increment),
    Ui::slot "note",
]

noteView () = Ui::column [
    ui::Field(
        label = "Note",
        value = memoed (),
        prompt = "Type here",
        secure = false,
        multiline = false,
        commit = ui::OnEdit,
        bind = Typed,
    ),
    actioned ("Load", ui::Inbox, Load),
]
```

Notice `Ui::slot "note"` inside `rootView`: when the user types in the text field, only `Memo` changes, so only the `"note"` region rebuilds. The `"root"` region keeps its revision untouched.

## 3. Bind keyed regions

`regions` handles the static `Signal<T>` effects against the current store, computes which slices changed since `before`, and returns the refreshed `Keyed::region` list:

```ospml
export regions (before, store, frames, _) =
    handle static Signal<Tally>
        read => store.counter
    handle static Signal<Memo>
        read => store.note
    changed = listConcat
        (signalChanges before.counter store.counter countJson (signalDependencies tallySlice))
        (signalChanges before.note store.note memoJson (signalDependencies memoSlice))
    [Keyed::region (frames, "root", changed, rootView), Keyed::region (frames, "note", changed, noteView)]
```

## 4. Write the pure `update` function

`update` never mutates state and never performs raw I/O directly. It returns a `Step` via `Runtime::step` or `Runtime::asking` (for typed capability requests like `StoreRead`), and uses `satAdd` so arithmetic saturates without panicking.

```ospml
export make count text = Store(counter = Tally(tally = count), note = Memo(memo = text))
stored (count, note) = Runtime::step (make count note)

export initial context = stored (0, context.platform)

loaded outcome = match outcome
    Success text => text
    Error problem => problem

typed (store, text) = ui::Step(
    stepStore = make store.counter.tally text,
    requests = [],
    writes = [Requests::write ("echo", text)],
)

tapped (store, action) = match action
    Increment => stored (satAdd store.counter.tally 1, store.note.memo)
    Load => Runtime::asking (store, [Requests::ask ("load:1", ui::StoreRead(readName = "memo.txt", readLimit = 100, readSlice = "memo"))])
    Typed => Runtime::step store

export update (_, store, message) =
    idle = \(_, _) => Runtime::step store
    still = \_ => Runtime::step store
    Messages::route (
        message,
        \action => tapped (store, action),
        \(_, text) => typed (store, text),
        idle, idle,
        \(_, outcome) => stored (store.counter.tally, loaded outcome),
        still, idle, idle, still, idle,
    )
```

## 5. Attach a theme and export the program

Your theme defines semantic color tokens for both light and dark appearance, spacing steps, and motion durations. `Surfaces::themed` wires `initial`, `update`, `regions`, and `theme` together for the shared host entry (`hosts/kit/app/entry.ospml`):

```ospml
export theme () = ui::Theme(
    tokens = [
        ui::Token(tokenName = "accent", tokenLight = "#2563EB", tokenDark = "#60A5FA"),
        ui::Token(tokenName = "background", tokenLight = "#FFFFFF", tokenDark = "#1E1E1E"),
        ui::Token(tokenName = "text", tokenLight = "#111111", tokenDark = "#EEEEEE"),
    ],
    spacing = [4, 8, 12, 20, 28, 36],
    feedback = 120,
    settle = 220,
)

export program () = ui::Surfaces::themed (initial, update, regions, theme ())
```

And your `main.ospml` boundary file stays just a few lines:

```ospml
namespace app

import probe::App

effect Keep
    keep : ui::Surface<probe::Store, probe::Act> => Unit

initial () = App::make 0 ""
program () = App::program ()
```

## 6. Test headlessly and run on every platform

Because `update` is pure and `Views::render` writes into the `ViewStream` effect, you can test every click, text edit, and color token without opening a window or booting a simulator:

```sh
# Run the @osprey/native test suite headlessly
make test

# Run a single app on desktop or web with host kits (once the first release is published)
osprey-native new my-app
cd my-app && osprey-native run
osprey-native run --host web
osprey-native run --host winui
```

From a clone of the repository today, every host has a dedicated target — see [Install Osprey Native](/docs/install/) and [Get a Host](/docs/host-kits/) for exact build commands on macOS, Windows, iOS, Android, and Web.

Next: [Install Osprey Native &rarr;](/docs/install/)
