<p align="center">
  <img src=".github/readme-banner.png" alt="Agent UI Inventory scans TSX and JSX controls for interactions" width="100%">
</p>

# Agent UI Inventory

[![CI](https://github.com/greenhost87/agent-ui-inventory/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/greenhost87/agent-ui-inventory/actions/workflows/ci.yml)
[![GitHub Release](https://img.shields.io/github/v/release/greenhost87/agent-ui-inventory)](https://github.com/greenhost87/agent-ui-inventory/releases/latest)
[![License](https://img.shields.io/github/license/greenhost87/agent-ui-inventory)](LICENSE)

**Find UI interactions without running your application.**

Agent UI Inventory scans TSX and JSX files. It writes one JSON report to stdout. Each record links an interaction to a file, line and column. The scanner does not evaluate visibility, permissions or application state.

[Watch the 16-second demo](docs/media/inventory.mp4) · [Install a release](#install-a-release) · [View the JSON report](demo/report.json)

## Example

Run the scanner from the repository root after installation.

```sh
agent-ui-inventory demo/example
```

<a href="docs/media/inventory.mp4">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/inventory.png">
    <img src="docs/media/inventory.gif" alt="The scanner finds one fill action and two clicks in Profile.tsx. Open the MP4 demo." width="100%">
  </picture>
</a>

The [sample form](demo/example/Profile.tsx) has three interactions. The scanner finds the click on the Help link from its `href` attribute. The link needs no explicit event handler.

[Watch the MP4](docs/media/inventory.mp4) · Made with [fframes](https://github.com/dmtrkovalenko/fframes)

## Install a release

Choose `darwin-arm64` or `darwin-x64` for macOS. Choose `linux-arm64` or `linux-x64` for Linux with glibc. The Linux builds use Ubuntu 24.04.

This example uses GitHub CLI and `shasum`. Set `platform` to match your machine.

```sh
(
  set -eu
  platform=darwin-arm64
  version=0.1.0
  asset="agent-ui-inventory-$version-$platform"
  cd "$(mktemp -d)"
  gh release download "v$version" --repo greenhost87/agent-ui-inventory \
    --pattern "$asset" --pattern SHA256SUMS
  grep -F "  $asset" SHA256SUMS > checksum
  shasum -a 256 -c checksum
  mkdir -p "$HOME/.local/bin"
  install -m 755 "$asset" "$HOME/.local/bin/agent-ui-inventory"
  "$HOME/.local/bin/agent-ui-inventory" --version
)
```

Add `$HOME/.local/bin` to `PATH`. For the AQG `playwright-scenarios` preset, you can also set `AQG_UI_INVENTORY_PATH` to the absolute path of the executable.

## Build and run

Use a current stable Rust toolchain with Cargo.

```sh
cargo build --locked --release
./target/release/agent-ui-inventory /path/to/app
```

The report contains `schemaVersion` (1), `files` (number scanned) and `interactions`. Each interaction has an ID, a relative file path, one-based line and column, component, gesture, attribute and optional literal text. A read or parse error exits with code 2 and a message on stderr.

The inventory includes hidden and disabled controls. It skips tests, stories, dependency directories, common build outputs and symbolic links. Dynamic props and custom components can hide interactions from the scanner. A shared component and its use in a different file can produce separate entries.

## Scope

The scanner reads direct JSX attributes, literal objects in spreads, and handler keys in immediate object arguments such as `{...getItemProps({onClick})}`. It does not evaluate the helper. A literal DOM event in `target.addEventListener("keydown", fn)` produces a record at the call. The component field contains the receiver. The scanner skips direct media query changes. It does not follow aliases or resolve receiver types.

The scanner uses syntactic rules for controls, ARIA roles and common component names. It keeps explicit wrapper handlers when a menu delegates a click to a child. Plain labels without a control association can be skipped. Dynamic children, renamed components and cross-file wrappers can cause omissions or duplicates. Only JSX and TSX files are in scope. Test suffixes include `.clienttest` and `.servertest`.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
```

- `src/main.rs` selects files and handles CLI errors.
- `src/tsx.rs` reads the Oxc syntax tree. `src/factories.rs` handles explicit React and Base UI imports with literal tags.
- `src/site.rs` contains the data shared by the extractors.
- `src/events.rs` maps JSX handlers and DOM names to gestures. Keep component-specific handlers separate from DOM names.
- `src/listeners.rs` reads literal event registrations.
- `src/rules.rs` maps implicit controls to gestures. Add a focused example to `tests/inventory.rs`.
- `src/actions.rs` removes repeated local button gestures within one file.
- `src/report.rs` calculates source locations and identifiers and serializes the report.

Consumers such as AQG own the test policy and diagnostics.
