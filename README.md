# agent-ui-inventory

Static interaction inventory for TSX and JSX. The scanner reads a project directory and writes one JSON document to stdout. It does not execute project code or evaluate visibility, permissions or application state.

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
