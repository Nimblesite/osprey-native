---
layout: layouts/docs.njk
title: "WinUI: Windows"
lead: "OspreyHost.exe loads an application's DLL, leases each frame and draws it with WinUI 3 on Mica, with no XAML anywhere. Each application ships as its own MSIX package running in an AppContainer."
section: "Hosts & Shipping"
prevUrl: /docs/host-swiftui/
prevTitle: "SwiftUI: macOS and iOS"
nextUrl: /docs/host-android/
nextTitle: "Android views"
permalink: /docs/host-winui/
---

`OspreyHost.exe <app.dll> [arguments]` opens one window and draws the Osprey application compiled into `app.dll` with WinUI, the native UI framework of the Windows App SDK. It uses Mica and Segoe Fluent Icons. The host is generic: every application decision, word and screen is Osprey.

| Project | Holds |
| --- | --- |
| `OspreyHost.Core` | The DLL boundary and import slots, the shared-memory bridge and whole-frame leases, the one checked row reader, the scene row reader, the typed host events, the capability adapters, the Windows folder walk and the store. Nothing here needs a window |
| `OspreyHost` | The window, the component renderer, the row view, the scene painter, the frame clock, the pickers and `--self-test`. Published as Native AOT |
| `OspreyHost.Tests` | xUnit v3 on Microsoft.Testing.Platform: the row readers, scenes, asks, events, capabilities, walk, store, guards and boundary |

## Run it

On Windows, with MSYS2 UCRT64's clang and llvm-ar as `OSPREY_CC` and `OSPREY_AR`, build an application into a DLL and pass it to the host:

```sh
./target/release/osprey build src/osprey/examples/storage --target=windows-x64 -o src/osprey/examples/storage/build/storage.dll
./target/release/osprey build src/osprey/examples/tally --target=windows-x64 -o src/osprey/examples/tally/build/tally.dll
dotnet run --project src/toolchain/hosts/winui/OspreyHost -c Release -- src/osprey/examples/tally/build/tally.dll
```

The host is one .NET solution. `Directory.Build.props` sets C# 14, nullable types, every warning an error, and `net10.0-windows10.0.26100.0` on Windows with a minimum platform of 10.0.19041.0. The Core and test projects also build and run on macOS; only the WinUI app project needs Windows.

```xml
<PropertyGroup>
  <LangVersion>14</LangVersion>
  <Nullable>enable</Nullable>
  <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  <TargetFramework Condition="'$(OS)' == 'Windows_NT'">net10.0-windows10.0.26100.0</TargetFramework>
  <TargetFramework Condition="'$(OS)' != 'Windows_NT'">net10.0</TargetFramework>
  <TargetPlatformMinVersion Condition="'$(OS)' == 'Windows_NT'">10.0.19041.0</TargetPlatformMinVersion>
  <Platforms>x64</Platforms>
</PropertyGroup>
```

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the Tally app in a WinUI window on Windows 11, light theme, with the Mica backdrop showing through the title bar</figcaption></figure>

## The one host

Every application exports exactly three calls beside `osprey_main`. The host opens the `osprey_native_bridge` table the DLL exports before its entry runs.

```c
int64 osprey_app_argument(const char *text);                       // one launch argument, in order, before open
int64 osprey_app_open(int64 now, int64 offset, const char *platform, const char *home, bool dark);
int64 osprey_app_event(int64 now, int64 kind, int64 ordinal, const char *words, const char *detail,
                       double x, double y, bool down, bool shift);
```

Every call writes one whole frame, and the host always commits it, even when the application refuses the event and answers 1. The frame is one branch chunk with four sealed leaf runs, leased whole: scene rows (child 0), view rows (child 1), UTF-8 text (child 2) and ask rows (child 3). Nothing is copied per row and nothing is encoded.

| Class | Reads or draws |
| --- | --- |
| `FrameReader` (`Rows.cs`) | The one reader of view and ask rows, with the same checks as the reference host's `rows.rs`: every kind, flag, code and role known; every parent an earlier row; every text range inside the text run on UTF-8 boundaries; every float finite; every count inside the rows that follow it |
| `SceneReader` (`SceneRows.cs`) | The scene rows, checked the same way |
| `Told` (`Nodes.cs`) | A checked frame's `field`, `record` and `list` rows into the component tree: a record is a component with a `kind` and the members the application told, a list its children |
| `RegionStore` (`Regions.cs`) | Each region as its own tree, leaving a region whose tree did not change untouched, so only what moved is drawn again |
| `Renderer`, `Containers`, `Content`, `Controls`, `Panels`, `Styles` | Each component kind with WinUI's own controls and the system's theme resources. A kind this host does not draw is a visible diagnostic, never a guess |
| `Scenery`, `ScenePaint` | A scene component's rows, drawn and painted |
| `SharedViewPage` | A frame of plain view rows: column, line, label, press, entry, gap, scroll, layer, toggle, picker, option, rule, image, canvas, editor, menu and sheet, the last floating in the page's overlay, restyled in place so an entry keeps its focus and caret |

A frame that fails any check is refused whole and the last good view stays. Every colour, size, weight and space comes from the rows; the host holds no style of its own. A press or label hint names its icon, a field's hint is its prompt and an option's hint its key.

Events are typed all the way down: control events, key, pointer, viewed, completed, phase `active`, appearance, and frames while an `animate` ask keeps the clock on. Under `--self-test` the clock is steady, so a script's `frames` step sends exactly that many 1/60-second frames and the window stands still between steps.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the host's diagnostic strip after a frame with an unknown row kind, the previous frame still drawn and the reason in words</figcaption></figure>

## Sandboxed apps

Each application ships as its own MSIX package that runs in an AppContainer. `app.ps1` builds everything, lays the package out from `AppxManifest.xml`, registers it in Developer Mode without signing, and opens it:

```powershell
# from src/toolchain/hosts/winui
./app.ps1 -App flock                               # open Flock in its AppContainer
./app.ps1 -App flock -Test [-Headless] [-Update]   # self-test inside the sandbox; -Update rewrites the goldens
./app.ps1 -App flock -Dll flock.dll                # package a DLL already built instead of building one
```

The manifest says what the application may do. `app.ps1` fills each placeholder from the app's entry in `src/toolchain/targets/windows/apps.json`, and refuses an entry that asks for `runFullTrust`: an Osprey application never leaves its AppContainer.

```xml
<Identity Name="Osprey.{Id}" Publisher="{Publisher}" Version="{Version}" ProcessorArchitecture="x64" />
<!-- … -->
<Application Id="App" Executable="OspreyHost.exe" uap10:TrustLevel="appContainer" uap10:RuntimeBehavior="packagedClassicApp">
  <uap:VisualElements DisplayName="{Name}" Description="{Description}" BackgroundColor="transparent" Square150x150Logo="logo.png" Square44x44Logo="logo.png" />
  <Extensions>
    <uap5:Extension Category="windows.appExecutionAlias">
      <uap5:AppExecutionAlias>
        <uap5:ExecutionAlias Alias="osprey-{Id}.exe" />
      </uap5:AppExecutionAlias>
    </uap5:Extension>
  </Extensions>
</Application>
<!-- … -->
<Capabilities>{Capabilities}</Capabilities>
```

The execution alias is how a self-test reaches the application inside its sandbox: `Test-Package` runs `osprey-<App>.exe` with the self-test flags, and the sandbox may write only its own LocalState, so the pictures are taken there and copied out before they are compared.

What `app.ps1` does, in order:

<ol class="prose-list">
  <li><strong>Builds the helpers</strong> an application runs beside itself, such as a device browser, each one C file compiled by MSYS2's gcc with <code>-Wall -Wextra -Werror</code>.</li>
  <li><strong>Builds the compiler, the MinGW runtime and the application's DLL</strong>, into the package as <code>app\app.dll</code>.</li>
  <li><strong>Publishes the host</strong> as Native AOT and copies it into the layout. Native AOT links with Visual Studio's C++ tools, so <code>vswhere.exe</code> must be on <code>PATH</code>.</li>
  <li><strong>Writes the package</strong>: the application's files, one launch argument a line in <code>app\arguments.txt</code>, a tile with the application's initial, and the manifest with only the capabilities its entry lists. <code>broadFileSystemAccess</code> is a restricted capability; everything else is ordinary.</li>
  <li><strong>Registers it</strong> with <code>Add-AppxPackage -Register</code>. Windows refuses a changed manifest over a development package of the same version, so that registration goes first and the app's LocalState, its store, is kept.</li>
  <li><strong>Opens it</strong> from the Start menu's folder, <code>shell:AppsFolder\&lt;family&gt;!App</code>. An app that reaches a development server on this machine gets a loopback exemption first, because an AppContainer is otherwise kept off loopback whatever its capabilities.</li>
</ol>

The packaged host finds the application as `app\app.dll` beside itself and its default arguments in `app\arguments.txt`, where `{app}` names that folder. It keeps the store in LocalState and opens folders through the broker (`CreateFile2FromApp`), which honours a folder the person picked and `broadFileSystemAccess`. A shell running as a Windows service, such as an SSH session in session 0, can run every test but not the window: the host says so and exits with code 3.

An entry marked `"sandboxed": false` in `apps.json`, whose README says why, is built the same way but runs from its layout, unpackaged. `src/osprey/examples/storage/run.sh --host=winui` does that build and run for Storage.

## Test, publish and self-test

From PowerShell in `src/toolchain/hosts/winui`, after building the DLLs:

```powershell
dotnet test --project OspreyHost.Tests     # the row readers, scenes, asks, events, capabilities, walk, store, guards and boundary
dotnet publish OspreyHost -c Release       # Native AOT; trim and AOT warnings fail the build
./self-test.ps1 -Exe OspreyHost/bin/Release/net10.0-windows10.0.26100.0/win-x64/publish/OspreyHost.exe `
    -Dll ../../../osprey/examples/gpui/flock/build/flock.dll -Script ../../../osprey/examples/gpui/flock/self-test.json -Shots shots
```

Run the tests from PowerShell, not Git Bash. Git Bash's runtime enables the backup privilege, which reads folders their ACLs deny, so under Git Bash the denied-folder test is skipped and says why. `test.ps1 -Coverage <file>` runs the suite under every .NET analyzer and writes Cobertura coverage for the gate.

### The command line

```text
usage: OspreyHost.exe [--headless] [--self-test <script.json> <shots-folder>] [--store <folder>] [--http-double <replies.json>] [--folder-double <folder>] [--patience <seconds>] <app.dll> [arguments...]
```

The arguments after the DLL reach the application's launch context unchanged. A headless window is drawn off screen and never activated, so a test runs without anything appearing or taking focus. The stand-ins put a store folder, a file of model replies answering `http` and a folder answering the folder picker in place of the person's own, and set how long a step may wait, 90 seconds by default.

`--self-test` drives the real window from a script beside each application and keeps a picture of the window after each `shot` step. Its clock is steady, so the same script takes the same pictures on every run. `invoke` and `set` reach a scene's elements through the real controls UI Automation sees, `choose` picks a row or a picker item, and `drag` moves a movable element by a distance in scene units. The steps are listed on the [self-tests and goldens](/docs/self-tests-and-goldens/) page; every host plays the same file.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>shots</code> folder after a self-test: <code>1-started.png</code>, <code>2-counted-and-typed.png</code>, <code>3-loaded.png</code>, their <code>.access.txt</code> outlines, <code>scale.txt</code> and <code>self-test.txt</code> reading PASS</figcaption></figure>

### Goldens, per display scale

`app.ps1 -App <app> -Test` runs the self-test inside the app's sandbox, then `goldens.ps1` compares each picture of the window's content with `<app>/goldens/windows/<shot>.png` and writes a diff picture for any that differs. `-Update` rewrites the goldens. The probe keeps three:

```text
src/toolchain/hosts/gpui/probe/goldens/windows/100/1-started.png
src/toolchain/hosts/gpui/probe/goldens/windows/100/2-counted-and-typed.png
src/toolchain/hosts/gpui/probe/goldens/windows/100/3-loaded.png
src/toolchain/hosts/gpui/probe/goldens/windows/150/…
```

WinUI draws at the display's scale, so a scale's goldens sit under the percent the self-test wrote to `scale.txt`. The comparison allows any pixel to land one pixel over, since WinUI's rounding of layout can move text and edges between runs. A pixel differs when any channel is off by more than the tolerance, 24; a picture fails when more than a fraction of its pixels, 0.002, differ or its size differs.

```powershell
./goldens.ps1 -Shots target/winui-shots/flock -Goldens src/osprey/examples/gpui/flock/goldens/windows
./goldens.ps1 -Shots target/winui-shots/flock -Goldens src/osprey/examples/gpui/flock/goldens/windows -Update
./goldens.ps1 -Shots shots -Goldens goldens/windows -Tolerance 24 -Fraction 0.002
```

A self-test on screen also keeps `<name>-screen.png`, the window's client area as the screen shows it. It is held to the same golden drawn over the backdrop, every pixel: where the content is clear the screen shows the Mica backdrop, which follows the wallpaper, so the backdrop is taken from the screen itself. So what a person sees is checked too. A `live.json` beside a scale's goldens lists rectangles of the golden that show the machine rather than the app, such as how full its disk is; those pixels are not compared, and `-Update` keeps the file.

<img src="/assets/images/windows-storage.png" alt="The Storage app running in WinUI on Windows: a sidebar list of folders, a detail pane and a toolbar, drawn with Windows App SDK controls" width="1164" height="741" loading="lazy">

## What this host answers

`Capabilities.Answered` names every capability the host completes: `list-directories`, `read-texts`, `measure-folders`, `reveal`, `choose-folder`, `choose-file`, `save-file`, `run`, `cancel`, the four store kinds, `http`, `host-call` in its `process` namespace, and the long-lived process kinds. Every other capability completes with an error naming it. `Coverage.cs` is this host's column of the coverage matrix: every row kind, every told row, every component kind drawn or refused by name, and every capability answered or refused by name. The tests read the framework's sources, so a capability added to `@osprey/native` fails them until this host answers or refuses it.

```powershell
# A folder walk on the whole C drive, through the real broker, in a real window
./app.ps1 -App storage -Test -Arguments 'C:\'
```

CI runs every app this way on the runner's desktop and keeps the pictures, then runs Storage unpackaged on the whole C drive with `self-test-drive.json`.

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> <code>app.ps1 -App storage</code> from a clean checkout to the Start menu entry opening in its AppContainer, then <code>-Test</code> taking three shots and <code>goldens.ps1</code> passing at 150 percent</figcaption></figure>

Next: [Android views →](/docs/host-android/)
