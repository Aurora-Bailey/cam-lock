# CamLock

CamLock is a Rust-first toolchain that manages multiple physical webcams, applies repeatable focus/WB/exposure locks, solves Calibrite ColorChecker calibrations, and exposes per-camera virtual devices via CoreMediaIO.

The project is intentionally split into a control plane (Rust daemon + CLI + optional UI) and a data plane (tiny Apple shims for AVFoundation + CMIO). This keeps most logic portable/testable while still satisfying macOS virtual camera requirements.

## Workspace layout

```
camlock/
  Cargo.toml                # workspace + shared dependencies
  Makefile                  # cargo + shim helpers
  crates/
    camlock-core/           # shared models, storage helpers
    camlock-calibration/    # chart detection + CCM solver scaffolding
    camlock-ipc/            # protobuf schema + tonic helpers
    camlock-device/         # device abstraction + mock implementation
    camlock-processing/     # CCM/LUT application utilities
  apps/
    camlockd/               # daemon, gRPC server, launchd-friendly
    camlockctl/             # CLI speaking to the daemon over UDS
    camlock-ui/             # (placeholder directory for future Tauri/Electron UI)
  shim/
    camlock-apple/          # AVFoundation bridge (focus/WB/exposure controls)
    camlock-cmio/           # CoreMediaIO DAL provider + Metal/VImage kernels
  packaging/
    brew/                   # Homebrew formula + launchd plist
    cask/                   # Optional UI cask stub
  tests/                    # higher-level test assets (calibration/color)
```

Directories under `shim/`, `packaging/`, and `tests/` currently contain placeholders so they can be filled out incrementally without changing the workspace shape.

## Building

Install dependencies (Rust toolchain + protobuf + optional OpenCV) via Homebrew:

```bash
brew install rust protobuf pkg-config
```

Then run:

```bash
make build         # cargo build for all crates/apps
make check         # cargo check --workspace --all-targets
make shim          # placeholder hooks for the Apple shims
```

Run the daemon against the default Unix domain socket:

```bash
make run-daemon
```

Use the CLI to talk to the daemon:

```bash
cargo run --package camlockctl -- list-devices
```

Both the daemon and CLI already use tonic over Unix domain sockets so the real AVFoundation + CMIO glue can drop in later without touching the IPC surface.

## Next steps

1. Flesh out `camlock-device` with an AVFoundation-backed adapter compiled via the `shim/camlock-apple` bridge.
2. Implement chart detection (OpenCV) + CCM solving in `camlock-calibration` and persist profiles via `camlock-core` storage helpers.
3. Replace the mock adapter in `camlockd` with the AVFoundation adapter and expose calibration + preset APIs.
4. Implement the `camlock-cmio` virtual camera provider and wire it to the daemon over IPC to pull per-device corrections.
