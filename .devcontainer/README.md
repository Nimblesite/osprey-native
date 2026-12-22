# Osprey Native development container

This repository shares the single Linux CI image `ghcr.io/nimblesite/osprey-devcontainer:amd64`, built from the `shared` stage of [Nimblesite/osprey/.devcontainer/Dockerfile](https://github.com/Nimblesite/osprey/blob/main/.devcontainer/Dockerfile) and shared across `osprey`, `osprey-packages`, `osprey-native`, `osprey-examples`, and `perception`. Nothing is installed after the container starts.

## Open it

With Docker, VS Code, and the Dev Containers extension installed, open the repository and select **Dev Containers: Reopen in Container**. Give the Docker VM at least 4 CPUs, 12 GB of memory, and 64 GB of disk.

The checkout is mounted at `/workspace` as user `vscode`. Rust host `target/` folders and `node_modules` live in Docker volumes so container and host builds never mix; the overlaid Osprey workspace lives in `~/.cache/osprey-native/workspace` inside the container. The container runs `linux/amd64` to match GitHub Actions and the released `linux-x64` Osprey compiler and `deslop` archives.

## Run CI checks

```sh
make test
make ci
make _design-suites
```

Set `GH_TOKEN` on the host before opening the container (or run `gh auth login` inside it) so `scripts/workspace.sh` fetches the pinned Osprey tag without anonymous rate limits.

For Android host checks (`make _android-host`), accept the Android SDK license inside the container with `sdkmanager --sdk_root="$ANDROID_HOME" "platforms;android-37.0" "build-tools;37.0.0"` (the Android SDK's license keeps it out of the published image).

## Change a tool

All shared Linux tools live in `Nimblesite/osprey`'s `scripts/ci/install-tools.sh` and `.devcontainer/Dockerfile` (`shared` stage). Remove `osprey-native-*` Docker volumes to reset cached build outputs.
