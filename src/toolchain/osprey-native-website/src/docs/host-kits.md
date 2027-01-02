---
layout: layouts/docs.njk
title: "Get a Host"
lead: "How a host reaches your machine: a host kit the osprey-native command downloads and checks on first use. No clone of the Osprey Native repository, and no Rust, .NET or Node toolchain."
section: "Getting Started"
prevUrl: /docs/install/
prevTitle: "Install Osprey Native"
nextUrl: /docs/views/
nextTitle: "Views: Every Control"
permalink: /docs/host-kits/
---

A host is the native shell that draws your app: a window on a desktop, an activity on Android, a page in a browser. You should never have to build one. The `osprey-native` command fetches the host you ask for, checks it, and opens your app in it.

## Three commands to a window

```sh
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew install nimblesite/tap/osprey-native    # or: scoop install osprey-native
osprey-native new my-app
cd my-app && osprey-native run
```

<ul class="prose-list">
  <li><strong>The install</strong> brings the <code>osprey</code> compiler and the <code>osprey-pkg</code> package client with it.</li>
  <li><strong><code>osprey-native new</code></strong> writes the project and downloads the default host for your machine.</li>
  <li><strong><code>osprey-native run</code></strong> compiles the app and opens it in that host.</li>
</ul>

The new project is a working app: a counter, a text field and one store read.

```text
my-app/
  osprey.toml        # the project and its @osprey/native dependency
  native.toml        # the [native] hosts this project runs in
  src/main.ospml     # the boundary: initial and program
  src/probe.ospml    # the app: its store, its views and its update
  host/              # the shared host entry (entry.ospml, slices.ospml)
  .gitignore         # build/ and fetched package sources
```

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> an empty terminal, the three commands, and the counter's window opening</figcaption></figure>

## What a host kit is

A **host kit** is one host in one archive, with a manifest that says how to build an app for it and how to start it. `osprey-host-ferroui-macos-arm64.tar.gz` is an example.

<ul class="prose-list">
  <li><strong>Where it comes from:</strong> a release of the Osprey Native repository. Each release lists every kit with its SHA-256.</li>
  <li><strong>Where it goes:</strong> <code>~/.osprey/hosts/&lt;host&gt;/&lt;version&gt;/</code>. Every project on the machine shares it.</li>
  <li><strong>How it is checked:</strong> the command compares the download's SHA-256 with the release's list and deletes a download that differs, without unpacking it.</li>
</ul>

Each release also publishes its checksums signed with cosign and a build attestation for every archive, so you can check a kit yourself with `gh attestation verify`.

### Why a host is not a package

`@osprey/native` is an ordinary Osprey package, and Osprey packages hold Osprey source and declared data only. A package can never carry a native binary or run an installer. That rule is what makes a dependency safe to add.

So a host is a part of the toolchain instead, the way a compile target is. Adding a dependency never downloads a host; only you do, by running an `osprey-native` command.

The FerroUI kits follow the same split. FerroUI writes the C library and its Osprey bindings. Osprey tests the bindings, with and without a window, publishes the `@osprey/ferroui` package through the registry, and holds the FerroUI pin. Each Osprey Native release takes `@osprey/ferroui` and builds `libferroui_capi` from FerroUI at that Osprey pin into its host kits, so it keeps up with Osprey rather than with FerroUI. Found a problem? Report it where it lives: [FerroUI](https://github.com/wieslawsoltes/FerroUI/issues) for the C library, [Osprey](https://github.com/Nimblesite/osprey/issues) for the bindings, [Osprey Native](https://github.com/Nimblesite/osprey-native/issues) for the hosts.

## Choosing a host

`osprey-native run` uses the first host in your project's `native.toml` `[native] hosts` list. Name another with `--host`.

| Host | `--host` | Default on | Runs on |
| --- | --- | --- | --- |
| FerroUI | `ferroui` | macOS, Linux | macOS, Linux, Windows |
| FerroUI on its C ABI (preview: no scenes, images or slices yet) | `ferroui-capi` | | macOS, Linux |
| WinUI | `winui` | Windows | Windows |
| SwiftUI | `swift` | | macOS |
| Android views | `android` | | Android |
| Web | `web` | | Any browser |

```sh
osprey-native run                 # the project's host
osprey-native run --host web      # the same app in a browser, served on this machine
osprey-native run --host ferroui  # the same app drawn by FerroUI
```

The first run on a new host downloads its kit and prints one line saying so. Later runs start straight away.

## The commands

| Command | What it does |
| --- | --- |
| `osprey-native new <name> [--host <h>]` | Writes a project and fetches its host |
| `osprey-native run [--host <h>] [-- args]` | Builds the app, fetches the host if missing, opens the app |
| `osprey-native build [--host <h>]` | Builds the app for the host into `build/native/<h>` |
| `osprey-native hosts list` | Shows this release's hosts and which are installed |
| `osprey-native hosts add <h>` | Downloads a host without running anything |
| `osprey-native hosts remove <h>` | Deletes a host from this machine |
| `osprey-native doctor` | Reports the compiler and what each installed host still needs |

## Hosts for a team

List the hosts your app runs in, first choice first, in `native.toml`:

```toml
[native]
hosts = ["ferroui", "winui", "web"]
```

Everyone on the team gets the same host: the command only fetches kits from the release that matches its own version.

## Versions match themselves

A host and your compiled app must agree on the layout of the [bridge](/docs/bridge/). You do not manage this.

<ul class="prose-list">
  <li>Each <code>osprey-native</code> release fetches only its own release's kits.</li>
  <li>Each kit names the <code>osprey</code> compiler release it was built for.</li>
  <li>The command compares that with your installed compiler before it builds anything.</li>
</ul>

A mismatch stops with a message naming both versions and what to install. It never reaches a running app.

## Working offline

Hosts already on the machine work with no network. To prepare a machine that will be offline, fetch its hosts first:

```sh
osprey-native hosts add ferroui
```

`OSPREY_NATIVE_KITS` points the command at a folder of kits instead of the release, for a build server with no outside network.

## What each host still needs

A desktop host loads your app as a shared library, so the kit links your app once with the system's C compiler. The phone and Mac-native hosts are built on your machine, because Apple's and Google's stores accept only apps built and signed with their tools.

| You want to run on | You also need |
| --- | --- |
| Windows (WinUI, FerroUI) or the web | nothing |
| macOS or Linux (FerroUI, FerroUI on its C ABI) | a C compiler: `xcode-select --install`, or `apt install gcc`; Linux x64 kits require glibc 2.39 or newer (Ubuntu 24.04+) |
| macOS with SwiftUI | Xcode |
| Android | Android Studio |

`osprey-native doctor` checks these for each installed host and says what is missing. iOS has no kit yet; it builds from a clone of the repository.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> <code>osprey-native doctor</code> on a Mac with Xcode installed and no Android SDK</figcaption></figure>

Next: [Views: every control →](/docs/views/)
