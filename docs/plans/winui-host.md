# Plan: WinUI host [WINUI-HOST-CAPABILITIES] [WINUI-HOST-DLL] [WINUI-HOST-SCENE]

Contract: [spec 0048](../specs/platforms/0048-WinUiHost.md). The graphics scene window's plumbing is in [plan 0055](https://github.com/Nimblesite/osprey/blob/main/docs/plans/0055-targets.md). Index: [plans](README.md).

- [ ] Answer `list-directories` and `read-texts` (`save-file` and `http` are answered) and the elevated-restart `HostCall`; move them from `Unanswered` to `Answered` in `src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs`. Check: `dotnet test --project OspreyHost.Tests` from PowerShell.
- [ ] Add the MinGW C fixture host that loads the probe's DLL, binds both imports and calls both exports; run it in `.github/workflows/ci-windows.yml`.
- [ ] Measure whether WinUI shapes hold Flock's 5,000 birds at 60 Hz on a named Windows machine, and record it.
- [ ] MSIX: sign a real `.msix` with a test certificate in CI (today `app.ps1` registers a loose layout with `Add-AppxPackage -Register`). Check: CI produces and installs the signed package.
- [ ] Add a `windows-arm64` slice (MSYS2 CLANGARM64) and a `win-arm64` publish. Check: `--target` accepts `windows-arm64` and the host publishes for arm64.
- [ ] Graphics scenes in the WinUI host: `OspreyHost.exe --scene` draws into a `SwapChainPanel` and `src/osprey/examples/graphics/ospgfx_d3d12_window.c` is deleted ([plan 0055](https://github.com/Nimblesite/osprey/blob/main/docs/plans/0055-targets.md)). Check: `src/toolchain/targets/windows/apps.json` gains a `graphics` entry.
