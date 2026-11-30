---
layout: layouts/docs.njk
title: "Get a Host"
lead: "How a host reaches your machine: a prebuilt, signed host kit the osprey command downloads on first use. No clone of the Osprey Native repository, and no Rust, Swift, .NET or Gradle toolchain."
section: "Getting Started"
prevUrl: /docs/install/
prevTitle: "Install Osprey Native"
nextUrl: /docs/views/
nextTitle: "Views: Every Control"
permalink: /docs/host-kits/
---

<div class="prose-callout">
  <p><strong>Planned, not yet released.</strong> This page describes how hosts will be delivered. The commands below do not exist in a released compiler yet. Until they do, the hosts run from a clone of the repository, as the <a href="/docs/install/">install</a> page shows.</p>
</div>

A host is the native shell that draws your app: a window on a desktop, an activity on Android, a page in a browser. You should never have to build one. The `osprey` command fetches the host you ask for, checks it, and launches your app in it.

## Three commands to a window

```sh
brew install nimblesite/tap/osprey      # or: scoop install osprey
osprey new my-app --template native
cd my-app && osprey native run
```

<ul class="prose-list">
  <li><strong><code>osprey new</code></strong> writes the project, adds <code>@osprey/native</code> as a dependency, and downloads the default host for your machine.</li>
  <li><strong><code>osprey native run</code></strong> compiles the app and opens it in that host.</li>
</ul>

The new project is a working counter with one test:

```text
my-app/
  osprey.toml        # the @osprey/native dependency and the hosts this app ships to
  src/main.osp       # one view, one message, one capability
  tests/main.osp     # one test of the counter, run with no window
```

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> an empty terminal, the three commands, and the counter's window opening</figcaption></figure>

## What a host kit is

A **host kit** is one host, built ahead of time for one platform, in one signed archive. `osprey-host-gpui-macos-arm64` is an example.

<ul class="prose-list">
  <li><strong>Where it comes from:</strong> a release of the Osprey Native repository. Each release lists every kit with its digest.</li>
  <li><strong>Where it goes:</strong> <code>~/.osprey/hosts/&lt;host&gt;/&lt;version&gt;/</code>. Every project on the machine shares it.</li>
  <li><strong>How it is checked:</strong> the command verifies the digest and the signature before it unpacks anything.</li>
</ul>

### Why a host is not a package

`@osprey/native` is an ordinary Osprey package, and Osprey packages hold Osprey source and declared data only. A package can never carry a native binary or run an installer. That rule is what makes a dependency safe to add.

So a host is a part of the toolchain instead, the way a compile target is. Adding a dependency never downloads a host; only you do, by running an `osprey native` command.

## Choosing a host

`osprey native run` picks the host that suits the machine. Name another with `--host`.

| Host | `--host` | Default on | Runs on |
| --- | --- | --- | --- |
| SwiftUI | `swift` | macOS | macOS, iOS |
| WinUI | `winui` | Windows | Windows |
| GPUI | `gpui` | Linux | macOS, Linux, Windows |
| Android views | `android` | | Android |
| Web | `web` | | Any browser |

```sh
osprey native run                 # the default host for this machine
osprey native run --host web      # the same app in a browser
osprey native run --host gpui     # the same app drawn by GPUI
```

The first run on a new host downloads its kit and prints one line saying so. Later runs start straight away.

## The commands

| Command | What it does |
| --- | --- |
| `osprey new <name> --template native` | Writes a project and fetches its packages and default host |
| `osprey native run [--host <h>]` | Builds the app, fetches the host if missing, opens the app |
| `osprey native build --host <h> [-o <out>]` | Makes something to ship: a Mac bundle, an MSIX, a web folder, an APK |
| `osprey native hosts list` | Shows the hosts installed and the ones available |
| `osprey native hosts add <h>` | Downloads a host without running anything |
| `osprey native hosts remove <h>` | Deletes a host from this machine |
| `osprey native doctor` | Reports what each host still needs |

## Hosts for a team

List the hosts your app ships to in `osprey.toml`:

```toml
[dependencies]
"@osprey/native" = { epoch = 1, min_release = 1 }

[native]
hosts = ["swift", "winui", "web"]
```

`osprey fetch` then installs those hosts along with the packages, so a fresh checkout of your app runs after one command.

The lock file records each host's version and digest. Everyone on the team, and your CI, draws the app with the same host.

## Versions match themselves

A host and the `@osprey/native` package must speak the same revision of the [bridge](/docs/bridge/). You do not manage this.

<ul class="prose-list">
  <li>Each <code>@osprey/native</code> release names the bridge revision it speaks.</li>
  <li>Each host kit names the revisions it accepts.</li>
  <li><code>osprey native run</code> picks the newest kit that accepts your locked package.</li>
</ul>

A mismatch stops the build with a message naming both versions. It never reaches a running app.

## Working offline

Hosts already on the machine work with no network. If a host is missing, `--offline` fails and prints the exact command to run once you are back online:

```sh
osprey native hosts add gpui
```

## What still needs a platform toolchain

Running on a desktop or in a browser needs nothing but `osprey`. Shipping to a phone still needs the platform's own tools, because app stores accept only code signed by them.

| You want to | You also need |
| --- | --- |
| Run on macOS, Windows, Linux or the web | nothing |
| Run on the iOS simulator or a device | Xcode |
| Run on an Android emulator or a device | the Android SDK |
| Ship to the App Store or Google Play | Xcode or the Android SDK, and your signing identity |

`osprey native doctor` checks each of these and says what is missing.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> <code>osprey native doctor</code> on a Mac with Xcode installed and no Android SDK</figcaption></figure>

Next: [Views: every control →](/docs/views/)
