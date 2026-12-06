---
layout: layouts/docs.njk
title: "Capabilities"
lead: "The typed, bounded requests an application makes of its host: files, the app store, processes, the network, pickers, measured folders and the frame clock. What each one carries, what its completion brings back, and which host answers it."
section: "Guides"
prevUrl: /docs/state-and-update/
prevTitle: "State and Update"
nextUrl: /docs/canvas-and-scenes/
nextTitle: "Canvas and Scenes"
permalink: /docs/capabilities/
---

An Osprey Native application cannot open a file, start a process or send a request by itself. It asks its host. A capability is a typed value that `update` returns in its step, and the host answers it with one completion. Nothing else crosses: no callback, no handle, no path the application was not given.

Every capability is one constructor of `Capability` in `capability.ospml`. Each one states its own limits: a byte count, an entry count or a deadline. The host honours them and never invents more work.

## A request, end to end

The Storage example measures a folder. Each walk gets a new ticket with a generation in it, a walk still running is cancelled, and only the new ticket's completion is accepted:

```ospml
(** Opens `folder` and asks the host to measure it under a new ticket, cancelling a walk still running; only the new ticket's completion is accepted. *)
export measure (store, folder) =
    number = satAdd store.walk.walkNumber 1
    ticket = "walk:${number}"
    place = store.place
    asked = Requests::ask (ticket, ui::MeasureFolders(measureFolders = [folder], measureLimit = walkLimit (), measureDeadline = walkDeadline (), measureSlice = "measured"))
    Runtime::asking (store(place = place(openFolder = folder), walk = Walk(walkTicket = ticket, walkNumber = number, walkStage = "measuring", walkProblem = "")), listAppend (cancelling store.walk) asked)

cancelling walk = match walk.walkStage == "measuring"
    true => [Requests::ask ("cancel:${walk.walkNumber}", ui::Cancel(cancelled = walk.walkTicket))]
    false => []
```

Five things happen in order:

1. `update` returns the step. Its requests ride beside the view as **ask rows**: one row naming the capability by its code and carrying the ticket, then its arguments by position.
2. The host reads the frame, checks every row and hands each ask to its adapter, off the UI thread.
3. The adapter runs within the limits Osprey named. Large output goes into a **host-held slice** the request named, such as `measured` above.
4. The host sends one `completed` event with the same ticket, a success flag and a result text.
5. `update` receives `Completed (ticket, outcome)`: `Success text` or `Error reason`.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> Storage on macOS after a folder is measured: the disk's segments, the largest items ranked, and "42.7 GB measured here"</figcaption></figure>

## The rules

<ul class="prose-list">
  <li><strong>Bounded.</strong> Every capability carries its limits. A file past its byte limit, a walk past its deadline or a reply past its response limit completes with an error, never with a partial result.</li>
  <li><strong>Mechanical.</strong> An adapter returns facts or a typed error. It sorts nothing, decides nothing, chooses no path beyond the one Osprey named and never retries.</li>
  <li><strong>Bulk stays with the host.</strong> Output lands in a slice the application fetches with <code>Slices.fetch</code>. The completion's text stays small.</li>
  <li><strong>Only <code>update</code> starts work.</strong> Rendering never asks for anything. A tap, a lifecycle message or a completion produces requests.</li>
  <li><strong>Tickets are yours.</strong> Put a generation in one and ignore a completion whose ticket no longer matches. Stale, cancelled and superseded work never overwrites newer state.</li>
  <li><strong>Nothing is left waiting.</strong> A kind the host does not answer completes with an error naming it, and the reason shows on the host's diagnostic strip.</li>
</ul>

## Build a request

`Requests::ask` pairs a ticket with a capability. `Runtime::asking` puts the requests in the step. `Requests::kind` names a capability as logs and tests spell it, such as `store-read` or `choose-file`:

```ospml
Runtime::asking (store, [Requests::ask ("load:1", ui::StoreRead(readName = "memo.txt", readLimit = 100, readSlice = "memo"))])
Runtime::asking (store, [Requests::ask ("choose", ui::ChooseFolder)])

Requests::kind ui::ChooseFolder                                  // "choose-folder"
```

A step can also write a host-held slice before its requests run. Slice writes cross first, so a request finds the text it names. `SaveFile` and `StoreWrite` read their text from a slice this way:

```ospml
ui::Step(stepStore = store, requests = [Requests::ask ("save:1", ui::SaveFile(suggested = "notes.json", exportSlice = "save-file"))], writes = [Requests::write ("save-file", Doc::write document)])
```

## Files and folders

| Capability | Carries | The host writes | The completion says |
| --- | --- | --- | --- |
| `ListDirectories` | `directories`, `entryLimit`, `listSlice` | `{"paths":[…]}` into the slice | `{}` |
| `ReadTexts` | `texts`, `textLimit`, `textSlice` | `{"files":[…]}` into the slice | `{}` |
| `ReadPropertyLists` | `plists`, `plistKeys`, `plistSuffixes`, `plistLimit`, `plistSlice` | `{"files":[…]}` into the slice | `{}` |
| `Fingerprint` | `file`, `fileLimit` | nothing | `{"path","sha256","bytes","device","inode"}` |
| `MeasureFolders` | `measureFolders`, `measureLimit`, `measureDeadline`, `measureSlice` | `{"folders":[…]}` into the slice | `null` |
| `Reveal` | `revealPath` | nothing | `{}` |

A listing never descends. Each path answers on its own, and an inaccessible folder is reported, never mistaken for absence:

```json
{"paths":[{"path":"/Users/ada/Music","error":"","missing":false,"truncated":false,
  "entries":[{"name":"Sunroom.mp3","path":"/Users/ada/Music/Sunroom.mp3","directory":false,"link":false,"hidden":false}]}]}
```

`ReadTexts` reads regular files only, refuses a link, and reads strict UTF-8 up to `textLimit` bytes. On Apple a relative path resolves inside the application's own resources, so a lesson or catalogue can travel with it. `ReadPropertyLists` reads a macOS property list and returns the keys and key suffixes asked for; only the macOS SwiftUI host answers it. `Fingerprint` returns the SHA-256 of one file; only that host answers it too.

`MeasureFolders` walks each folder's children to the bottom, by the same rules on every host:

- `bytes` are allocated bytes, and a file with several hard links counts once per walk. `visible` leaves out hidden items and everything below a hidden folder.
- A link is listed and never followed, so the walk stays on its volume. A cloud placeholder is never opened, so nothing downloads.
- A folder that cannot be read adds one to `unreadable`. More children than `measureLimit` sets `truncated`, as does a walk that reaches `measureDeadline` milliseconds.
- SwiftUI and WinUI cap the walk at 100,000 entries and ten minutes, however larger the request.

The application reads the result with `Doc`'s total readers:

```ospml
measured = Doc::parse (perform ui::Slices.fetch "measured")
firstFolder = Doc::at (Doc::field (measured, "folders"), 0)
bytes = Doc::number (firstFolder, "bytes")
truncated = Doc::flag (firstFolder, "truncated")
entries = Doc::fieldItems (firstFolder, "entries")
```

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the Storage app on Windows (WinUI) with a folder tree ranked by size after a <code>measure-folders</code> completion</figcaption></figure>

## The app-private store

Four capabilities manage files only the application can see. A name is a relative path inside the store and never escapes it: no absolute path, no `..`, and a link planted inside the store never redirects a read, a listing, a write or a deletion.

```ospml
Requests::ask ("providers", ui::StoreRead(readName = "providers.json", readLimit = 1000000, readSlice = "providers-file"))
Requests::ask ("save:1", ui::StoreWrite(writeName = "notes.json", writeSlice = "save-file"))   // the text comes from the slice
Requests::ask ("listing", ui::StoreList(folder = "chats"))
Requests::ask ("gone", ui::StoreDelete(deleteName = "draft.txt"))
```

| Host | Where the store lives |
| --- | --- |
| GPUI | `~/Library/Application Support/Osprey/<app>` on macOS, `$XDG_DATA_HOME/osprey/<app>` (or `~/.local/share/osprey/<app>`) on Linux, `%APPDATA%\Osprey\<app>` on Windows |
| SwiftUI | `Application Support/<bundle identifier>`; the folder is `0700` and files `0600` |
| WinUI | `LocalState\store` in a packaged app, or `%APPDATA%\Osprey\<app>` unpackaged |
| Android views | The app's private `files/store` folder |

A read puts the file's text into `readSlice` and refuses a file larger than `readLimit`. A write is atomic: the host writes a temporary sibling and renames it over the target. The result documents differ by host, so read them with `Doc::has` and `Doc::flag` rather than by matching text:

| Request | SwiftUI and Android views | GPUI and WinUI |
| --- | --- | --- |
| read | `{"found":true}` or `{"found":false}`; the text is in the slice | the text is in the slice; a missing entry completes with the error `no such store entry <name>` |
| write | `{"path":"<full path>"}` | `null`, or an empty result |
| list | `{"names":[…]}`, sorted | a JSON array of names, sorted |
| delete | `{}` | an empty result; WinUI refuses a missing entry by name |

<div class="prose-callout">
  <p><strong>A write and a read in one step.</strong> The host applies slice writes before it runs requests, so a step can <code>Requests::write</code> a slice and ask for <code>StoreWrite</code> naming it in the same update. A read pending in the same update wins over the host's copy, so <code>Slices.fetch</code> sees the fresher text.</p>
</div>

## Processes

`Run` runs one executable with arguments, with no shell. `timeout` is in milliseconds and `outputLimit` bounds the standard output in bytes. The output lands in `runSlice`; the completion is the receipt.

```ospml
Requests::ask ("ls:1", ui::Run(executable = "/bin/ls", arguments = ["-la", folder], timeout = 5000, outputLimit = 65536, plist = false, runSlice = "ls:1"))
```

```json
{"status":0,"stderr":""}
```

- The executable must be an absolute path on GPUI, WinUI and the SwiftUI host.
- Standard output and standard error are drained concurrently, so neither can fill and block the child. Standard error is kept in its own bounded buffer.
- The deadline applies after the output closes, because a child may still be alive then. A child that runs past it completes with `Timed out after <timeout> ms`.
- Always send the `plist` flag, `false` included. The SwiftUI host refuses `true` with "This host does not convert property lists".

Four more capabilities run one long-lived child process by an application-chosen handle, for an MCP stdio server:

```ospml
Requests::ask ("start:docs", ui::ProcessStart(processCommand = "npx", processArguments = ["-y", "@modelcontextprotocol/server-everything"], processEnv = [ui::EnvVar(envName = "HOME", envValue = home)], processHandle = "mcp:docs"))
Requests::ask ("write:docs", ui::ProcessWrite(writeHandle = "mcp:docs", writeBytes = requestText))
Requests::ask ("read:docs", ui::ProcessRead(readHandle = "mcp:docs", readBytesLimit = 65536, readDeadline = 2000))
Requests::ask ("stop:docs", ui::ProcessStop(stopHandle = "mcp:docs"))
```

| Request | The completion says |
| --- | --- |
| `ProcessStart` | `{"pid":<number>}`; a missing command is a typed error, never a crash. On Apple a command may be a name found on the host's extended `PATH` |
| `ProcessWrite` | `{"written":<bytes>}` sent to the process's standard input |
| `ProcessRead` | `{"output","stderr","exited","status"}`: the standard output so far, at most `readBytesLimit` bytes, after output, the exit or `readDeadline`, whichever comes first |
| `ProcessStop` | `{"stopped":<bool>}`; stopping an unknown or exited process is harmless |

The host stops every process when the application quits. No mobile host and no browser runs child processes: there the request completes with a typed error.

## Network

`Http` sends one request and brings back a receipt. The body lands in `responseSlice`.

```ospml
Requests::ask ("models:1", ui::Http(method = "GET", url = "https://api.example.test/v1/models", headers = [ui::Header(headerName = "Authorization", headerValue = "Bearer ${key}")], body = "", responseLimit = 4000000, deadline = 30000, responseSlice = "models:1"))
```

```json
{"status":200,"headers":[{"name":"content-type","value":"application/json"}]}
```

The same rules hold on every host that answers it:

- `https` anywhere, or plain `http` only to this machine (`localhost`, `127.0.0.1`, `::1`); the browser host also allows the page's own origin. Anything else completes with "Only https URLs, or http on this machine, are allowed".
- No redirect is followed: a redirect is reported as the status the application sees. No cookies, no cache and nothing retried or published partially.
- `deadline` is a total resource deadline in milliseconds. `responseLimit` is a streamed byte limit: the read cancels at the first byte past it. Response metadata is bounded too (100 headers, 16 KiB).

The GPUI host does not answer `http` yet. The request completes with `unsupported capability http (<ticket>)` and the reason appears on the diagnostic strip, so the application can say so instead of failing silently.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the GPUI host's diagnostic strip reading "unsupported capability http (models:1)" with the previous frame still on screen</figcaption></figure>

## Pickers

A chooser puts the person between the application and the file system. Its completion is the **bare path** the person chose, or the empty string when they cancelled: no JSON around it.

| Capability | Carries | What else happens |
| --- | --- | --- |
| `ChooseFile` | `types` (extensions), `chosenLimit`, `chosenSlice` | When the slice is non-empty and the limit positive, the chosen file's text, within the limit, is written to the slice |
| `ChooseFolder` | nothing | The completion is the folder's path |
| `SaveFile` | `suggested` name, `exportSlice` | The host writes the slice's text to the chosen file, then completes with its path |

```ospml
PickFolder => Runtime::asking (store, [Requests::ask ("choose", ui::ChooseFolder)])
ShowIn path => Runtime::asking (store, [Requests::ask ("reveal", ui::Reveal(revealPath = path))])

// The completion: an empty path means cancelled, and nothing changes.
chosen (store, path) = match path == ""
    true => Runtime::step store
    false => measure (store, path)
```

GPUI's prompt offers no extension filter, so a chosen file outside `types` is refused once chosen. On iOS, `choose-file` opens the system document picker and a copy is imported into the application's storage before the path is returned. On Android it runs through the Storage Access Framework, completes with the imported copy's path, and refuses a request with no types. On Android a storage-access tree is not a folder an application could walk, so `choose-folder` and `save-file` are refused there and on iOS.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the macOS open panel after a <code>choose-file</code> ask limited to <code>mp3</code>, then the Android document picker for the same ask</figcaption></figure>

## The frame clock, cancellation and the platform

| Capability | Carries | Meaning |
| --- | --- | --- |
| `Animate` | `animated` | Turns the host's frame clock on or off. While it runs, every display refresh reaches `update` as a `Frame` message with the seconds since the last one |
| `Cancel` | `cancelled`: the ticket to stop | Stops the request's in-flight work. That request then completes with an error, `cancelled` on SwiftUI, WinUI and Android. The cancel itself completes at once |
| `Recognise` | `strokeSlices`, `recogniseLimit` | Reads strokes the host holds with the platform's handwriting recognition and completes with `{"text":"…"}`, or an error on a host without one |
| `RunningApplications` | nothing | Not answered by any host in this repository yet |
| `OpenSettings` | `pane` | Not answered by any host in this repository yet |

Flock turns the clock on when it launches and never misses a frame:

```ospml
(** Starts round one, the frame clock and the bounded high-score read. *)
export initial context = Runtime::asking (Simulation::sizedStore (Simulation::launchSize context.arguments), [Requests::ask ("clock", ui::Animate(animated = true)), Requests::ask ("scores:read", ui::StoreRead(readName = "flock-scores.json", readLimit = 4096, readSlice = "scores"))])
```

The [canvas and scenes](/docs/canvas-and-scenes/) page follows the `Frame` messages from there.

## Host calls

Some work belongs to one host only: reading an operating system's settings, or the clipboard. `HostCall` carries a namespace, an operation, name/value argument pairs, a timeout, a limit and a slice. Only the host that registered the namespace answers; any other completes with an error.

| Host | Namespace and operations |
| --- | --- |
| FerroUI and GPUI | `process`: `input` runs a child with bounded stdin taken from a `stdinSlice` argument and shares `Run`'s receipt; `session-open`, `session-exchange` and `session-close` keep a child alive between exchanges |
| SwiftUI, macOS | `apple`: `open-url` opens an `https` URL in the default browser; `clipboard` reads or writes the system pasteboard |
| WinUI | `process`: `session-open`, `session-exchange`, `session-close` |
| Android views | `android`: `open-url` hands an `https` page to the browser; `clipboard` reads the person's clipboard, or writes it when given text |
| Web | `browser`: `open-url` opens an `https` page in a new tab with `noopener,noreferrer`; `clipboard` reads or writes the browser clipboard |

```ospml
Requests::ask ("paste:1", ui::HostCall(hostNamespace = "android", hostOperation = "clipboard", hostArguments = [], hostTimeout = 1000, hostLimit = 4096, hostSlice = "clipboard"))
```

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> Storage choosing a folder, measuring it, cancelling a second walk and reading the ranked result out of the host-held slice</figcaption></figure>

## Read a completion

A completion arrives in `update` as the `Completed` message. `Messages::dispatch` hands it to the `onCompleted` handler with the ticket and the outcome. Check the ticket against the store first: a completion for older work changes nothing.

```ospml
finished (store, outcome) =
    walk = store.walk
    match outcome
        Success _ => Runtime::step (store(walk = walk(walkStage = "ready")))
        Error problem => Runtime::step (store(walk = walk(walkStage = "failed", walkProblem = problem)))

(** Applies a completion: the open folder's walk or a chosen folder. A completion under any other ticket is stale or needs no answer, and changes nothing. *)
export completed (store, ticket, outcome) = match ticket == store.walk.walkTicket
    true => finished (store, outcome)
    false => match ticket == "choose"
        false => Runtime::step store
        true => match outcome
            Success path => chosen (store, path)
            Error _ => Runtime::step store
```

The package's suite drives the same path with no window: a tap asks, a fabricated completion lands, and the store is read back.

```ospml
asked = Probes::tapped (Probes::started (), 3)
expect (Probes::asked asked, "store-read")
expect (Probes::tickets asked, "load:1")
done = Probes::finished (asked, "load:1", true, "from disk")
expectMemo (done, "from disk")
```

In a test there is no host, so supply each completion yourself and fetch slices from fixtures. Run the suite with `osprey test test`, under `--memory=arc` and `--memory=gc`.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-agent-native-poster.jpg">
    <source src="/assets/videos/osprey-agent-native.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-agent-native.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Typed effects at the host boundary</strong><span>Osprey Agent on macOS runs the tests, reads and edits files and calls a model. Every tool call and model request is a capability the host answers; nothing runs inside the application library.</span></figcaption>
</figure>

## What each host answers

A tick means the host answers the capability. A dash means the request completes with an error naming it, and the reason shows on the host's diagnostic strip.

| Capability | GPUI | SwiftUI, macOS | SwiftUI, iOS | WinUI | Android views | Web |
| --- | --- | --- | --- | --- | --- | --- |
| `run` | ✓ | ✓ | — | ✓ | — | — |
| `process-start`, `-write`, `-read`, `-stop` | — | ✓ | — | ✓ | — | — |
| `host-call` | `process` | `apple` (`open-url`, `clipboard`) | — | `process` | `android` (`open-url`, `clipboard`) | `browser` (`open-url`, `clipboard`) |
| `list-directories` | ✓ | ✓ | ✓ | ✓ | — | — |
| `read-texts` | ✓ | ✓ | ✓ | ✓ | imported files only | — |
| `read-plists` | — | ✓ | — | — | — | — |
| `fingerprint` | — | ✓ | — | — | — | — |
| `store-read`, `-write`, `-list`, `-delete` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `http` | — | ✓ | ✓ | ✓ | ✓ | ✓ |
| `choose-file` | ✓ | ✓ | document picker | ✓ | Storage Access Framework | the file's name; bytes base64 in the slice |
| `choose-folder` | ✓ | ✓ | — | ✓ | — | — |
| `save-file` | ✓ | ✓ | — | ✓ | — | browser download |
| `measure-folders` | — | ✓ | ✓ | ✓ | ✓ | — |
| `reveal` | ✓ | ✓ | — | ✓ | — | — |
| `recognise` | — | ✓ | — | — | — | — |
| `animate` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `cancel` | acknowledged | ✓ | ✓ | ✓ | ✓ | ✓ |
| `running-applications`, `open-settings` | — | — | — | — | — | — |

The FerroUI host matches GPUI's full capability set: it shares the GPUI adapters for `run`, `list-directories`, `read-texts` and `host-call`, and answers `choose-file`, `choose-folder`, `save-file`, `reveal`, the four store kinds, `animate` and `cancel` itself.

The hosts' coverage tests read `capability.ospml`, so a capability added to `@osprey/native` fails every host's suite until that host answers or refuses it by name.

Next: [Canvas and scenes →](/docs/canvas-and-scenes/)
