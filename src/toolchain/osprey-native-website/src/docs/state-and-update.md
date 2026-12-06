---
layout: layouts/docs.njk
title: "State and Update"
lead: "Typed actions, a store of state slices and one pure update: how a control's number becomes a typed message, how capability requests leave the update, and how their answers come back."
section: "Guides"
prevUrl: /docs/views/
prevTitle: "Views: Every Control"
nextUrl: /docs/capabilities/
nextTitle: "Capabilities"
permalink: /docs/state-and-update/
---

Every Osprey Native application is the same loop. A host event arrives. The framework resolves it through a binding the view issued. Your `update` turns the current store and the typed message into the next store. The framework draws that store.

Nothing else touches the store. Components never own application state, and neither do capability adapters. The only state a host keeps is what Osprey cannot observe, such as an in-progress keyboard composition or a scroll offset.

## The store is a record of slices

The GPUI probe keeps two slices. Each slice has its own record type, because a slice's type is its signal identity. Two slices must never share a payload type.

```ospml
type Tally =
    tally : int

type Memo =
    memo : string

type Store =
    counter : Tally
    note : Memo
```

The store lives in the library between host calls. It is never saved, sent or restored. Large data stays **host-held**: the host keeps the bytes by key, and the application reads them through the `Slices.fetch` effect.

## Actions are a closed union

```ospml
type Act = Increment | Typed | Load
```

A control's binding is a typed action value, not a callback. The host can only reach actions the application issued. A program has one action union today, so group its bindings by the value they deliver: taps in one group, text fields in another, and so on, so each handler matches exhaustively.

## The pure update

`update` takes the host facts, the current store and one message. It returns a `Step`: the next store, the capability requests to run and the host-held slices to write.

```ospml
type Step S =
    stepStore : S
    requests : List<Request>
    writes : List<SliceWrite>
```

`Runtime` builds steps:

```ospml
Runtime::step store                                  // change the store, ask for nothing
Runtime::asking (store, [Requests::ask ("load:1", capability)])  // change the store and ask the host
ui::Step(stepStore = store, requests = [], writes = [Requests::write ("echo", text)])
```

Here is the probe's whole `update`. It never mutates: every branch returns a new store.

```ospml
loaded outcome = match outcome
    Success text => text
    Error problem => problem

typed (store, text) = ui::Step(stepStore = make store.counter.tally text, requests = [], writes = [Requests::write ("echo", text)])

tapped (store, action) = match action
    Increment => stored (satAdd store.counter.tally 1, store.note.memo)
    Load => Runtime::asking (store, [Requests::ask ("load:1", ui::StoreRead(readName = "memo.txt", readLimit = 100, readSlice = "memo"))])
    Typed => Runtime::step store

(** Applies one message: a tap, typed text or a completed store read; the rest leave the store alone. *)
export update (_, store, message) =
    still = Messages::ignoring (message, Runtime::step store)
    Messages::dispatch (message, still(onTap = \action => tapped (store, action), onText = \(_, text) => typed (store, text), onCompleted = \(_, outcome) => stored (store.counter.tally, (loaded outcome))))
```

`satAdd` saturates instead of overflowing. For arithmetic that is not counters and coordinates, `Runtime::guarded` resolves integer faults at the boundary: an overflow keeps its wrapped result, a division by zero keeps its dividend and a remainder by zero is zero.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the probe app before and after one tap on Add: "Count 0" becomes "Count 1" and one Go button disappears, GPUI host, macOS</figcaption></figure>

## Messages

A `Message<A>` is a framework union. Your code never constructs one: the framework builds it from the binding.

| Message | Carries | Comes from |
| --- | --- | --- |
| `Act` | the action | a button |
| `Entered` | the action and the text | a field, an editor |
| `Switched` | the action and a flag | a toggle, a disclosure |
| `Chose` | the action and the chosen key | a picker, tabs, rows |
| `Resized` | the action and a width in points | an aside's splitter |
| `Placed` | the action, a UTF-8 byte offset and its reach; the router hands `update` the offset | an editor's caret |
| `Stroked`, `Lassoed` | the action and the stroke, or the enclosed stroke indices | a board |
| `Completed` | a ticket and `Result<string, string>` | a capability |
| `Phase` | `active`, `background` | the host's lifecycle |
| `Frame` | seconds since the last display refresh | the frame clock `Animate` turned on |
| `Controlled` | the action and a scene's `Input` | a scene's key, pointer or size |

Osprey cannot yet match a constructor declared in another namespace, so applications take a message apart with `Messages::dispatch`. `Messages::ignoring (message, fallback)` gives a `Handlers` record that answers every kind with the fallback; replace only the handlers you need: `onTap`, `onText`, `onToggle`, `onSize`, `onCompleted`, `onPhase`, `onStroke`, `onLasso`, `onFrame`, `onControl`. A scene's input comes apart the same way:

```ospml
Inputs::route (input,
    \(name, down) => keyed (store, name, down),          // a key
    \(x, y, down, shift) => pointed (store, x, y, down), // the pointer, in scene units
    \(width, height) => viewed (store, width, height),   // the region's size
    \(x, y) => secondary (store, x, y))                  // a secondary click
```

## How a control's number becomes a message

When drawing a frame, the framework numbers each control that delivers a binding, in drawing order, and keeps the bindings. The host sends back only that number and the control's words. `Surfaces::told` turns them into a message by the binding's kind:

| Binding | Words from the host | Message |
| --- | --- | --- |
| `Tap` | ignored | `Act` |
| `TextInput` | the text | `Entered` |
| `FlagInput` | `true` | `Switched` with `true`; anything else is `false` |
| `ChoiceInput` | the key | `Chose` |
| `SizeInput` | a whole number | `Resized`, clamped to the splitter's limits |
| `PlaceInput` | a byte offset, or `start end` | `Placed`: a negative offset clamps to zero, and the reach never falls before the start |
| `StrokeInput`, `LassoInput`, `SceneInput` | refused here | they arrive through their own typed events, never as text |

An unknown number, or a value of the wrong kind for that control, is refused. The same store is drawn again, the reason goes to the host as a diagnostic ask, and the boundary's `event` returns 1. The host cannot construct an arbitrary action, and a control number is never an authorization token.

The package's suite spells out the contract:

```ospml
said (binding, words) = delivered (Surfaces::told (binding, words))

saidValueCases () = [
    { binding = ui::Tap(action = Load), words = "ignored", expected = "tap load" },
    { binding = ui::FlagInput(action = Load), words = "yes", expected = "flag load:false" },
    { binding = ui::ChoiceInput(action = Load), words = "b", expected = "text load:b" },
    { binding = ui::TextInput(action = Typed), words = "Zoë", expected = "text typed:Zoë" },
    { binding = ui::SizeInput(action = Load), words = "99999", expected = "integer load:${Splitters::most}" },
    { binding = ui::PlaceInput(action = Load), words = "-4", expected = "integer load:0" },
]
```

A number follows the frame that drew it. In the suite, a tap at count 0 removes one of two Go buttons, so at count 1 control 0 now means the other action, and the note field shifts from control 2 to control 1. Its edits still arrive, and a number no frame drew, such as the withdrawn button's, refuses.

```ospml
first = Probes::started ()
gone = tappedClean first                            // tap control 0 at count 0
expect (Probes::tickets (Probes::tapped (gone, 0)), "load:1")   // control 0 now means Load
postedMemo (gone, 1, "hello")                       // the note field is control 1 now
refusedJust (Probes::posted (gone, 4, ""), "Unknown control 4")
```

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a host's diagnostic strip after a refused event, reading "Unknown control 4", with the previous frame still on screen</figcaption></figure>

## Context

`Context` carries the host facts: the clock in Unix seconds, the local UTC offset in seconds, the platform's name (`macos`, `ios`, `linux`, `windows`, `android` or `web`), the home folder, the launch arguments and whether the host shows the dark appearance.

```ospml
Runtime::host (now, offset, platform, home, arguments)
Symbols::platform "macos"     // the typed Platform; an unknown name becomes OtherPlatform with its text kept
```

`open` runs `init` once with these facts, passing the appearance as `hostDark`. Every later `update` gets the same context with the clock advanced. A change of appearance redraws the same store and delivers no message; the surface records it in `surfaceDark`.

## Signals and regions

A region is a keyed view function returning `Node<A>`. Each region is one `Keyed::region` call inside the application's one `handle static` block per slice. The compiler derives which signals each region reads, so nobody maintains a dependency list.

```ospml
tallySlice () = perform Signal<Tally>.read ()
memoSlice () = perform Signal<Memo>.read ()

export regions (before, store, frames, _) =
    handle static Signal<Tally>
        read => store.counter
    handle static Signal<Memo>
        read => store.note
    changed = listConcat (signalChanges before.counter store.counter countJson (signalDependencies tallySlice)) (signalChanges before.note store.note memoJson (signalDependencies memoSlice))
    [Keyed::region (frames, "root", changed, rootView), Keyed::region (frames, "note", changed, noteView)]
```

- **The root region is always present.** Another region appears where a `Ui::slot "note"` names it.
- **A region rebuilds only when a signal it read is in `changed`.** A retained region's node is never re-sent, so a `Spacer` stands in for it. In the suite, a tap on Add changes the tally slice only, and the note region's rows cross again word for word.
- **Keys are stable and semantic.** Identity is never a row index or a visible label. A key that disappears is no longer drawn, and its controls lose their numbers. Reconciliation in the host preserves editing, selection, expanded groups, scroll anchors and focus for surviving keys.
- **Conservative by design.** Both arms of a runtime choice count as possible reads. An unresolved callback forces a refresh, which is safer than ever keeping a stale view.

`handle static` must lexically enclose the region refreshes, so the application, not the framework, writes the signal-providing block.

## Host-held slices

Text too large for the store stays with the host. A step writes a slice with `Requests::write (key, text)`; it crosses as an ask row with code 100, and the host keeps it until it is written again. The application reads it back through `Slices.fetch`, answered by the `native_slice` import in a native build and by fixtures in tests.

```ospml
export written : (List<SliceWrite>, string, List<string>) -> List<string>   // Signals::written
Signals::written ([Requests::write ("echo", "x")], "echo", ["Memo"])        // ["Memo"]: the slice counts as changed
```

A write pending in the same update wins over the host's copy.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-rust-ui-framework-without-rust-poster.jpg">
    <source src="/assets/videos/osprey-rust-ui-framework-without-rust.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>The store, the rules, the view</strong><span>The Painting port's store is plain typed data, its update a set of pure rules, and its view a list of shapes. The chapters jump to the store and to a change made in one place.</span></figcaption>
</figure>

## Requests leave, completions return

Platform work is a typed, bounded `Request`: a `Capability` with an application-chosen ticket.

```ospml
type Request =
    ticket : string
    capability : Capability
```

The frame carries requests as ask rows. The host runs each one and completes it with a `completed` event carrying the same ticket and its result text. That arrives in `update` as `Completed (ticket, outcome)`. Put a generation in the ticket, and ignore a completion whose ticket no longer matches: stale, cancelled and superseded work never overwrites newer state. Bulk results land in a host-held slice the request named, so large outputs never travel back through an event.

The probe's Load button asks for a store read, and its completion becomes the note:

```ospml
Load => Runtime::asking (store, [Requests::ask ("load:1", ui::StoreRead(readName = "memo.txt", readLimit = 100, readSlice = "memo"))])

// In the suite: the tap asks, the completion lands.
asked = Probes::tapped (Probes::started (), 3)
expect (Probes::asked asked, "store-read")
expect (Probes::tickets asked, "load:1")
done = Probes::finished (asked, "load:1", true, "from disk")
expectMemo (done, "from disk")
```

Rendering never starts work. Only an explicit action, a lifecycle message or a completion produces requests. The [capabilities](/docs/capabilities/) page lists every capability and what each host answers.

## Test it with no window

Because updates are pure and the boundary is typed, a test drives the real application through the same calls a host makes. `Views::quiet` runs a boundary call with every frame dropped, and `Probes` wraps the real `Surfaces::open` and `Hosting::event`:

```ospml
first = Probes::started ()                       // open on a Linux host at clock 1
second = Probes::posted (first, 2, "hello")      // control 2 delivers "hello"
expect (Probes::written second, "echo=hello")    // the step wrote a host-held slice
night = Probes::sent (first, touchOf (Hosting::appearance, 0, "", true))
expect (night.surfaceDark, true)                 // an appearance change redraws dark
```

Run the package's own suite with `make test`, or your project's with `osprey test test`. Repeat with `--memory=arc` and `--memory=gc`.

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> one tap followed end to end: a control's number resolves through its binding, <code>update</code> returns a new store, and only the region that read the changed slice redraws</figcaption></figure>

Next: [Capabilities →](/docs/capabilities/)
