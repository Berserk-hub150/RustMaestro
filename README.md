# RustMaestro

Build a sequence of desktop actions.

Early developer build · macOS 14+ · Rust core · SwiftUI desktop

## Build and launch

Install stable Rust (1.80+) and Xcode 16 or newer with Command Line Tools. From this directory run

```sh
cargo test --locked
bash build.sh
open dist/RustMaestro.app
```

The build produces a local ad-hoc signed app for the current CPU. It is not notarized. The CLI works independently via `cargo run -- --help`. Use absolute paths in the desktop app. Development builds save editor blocks in local user defaults. Avoid entering secrets.

## Usage

```text
rustmaestro preview <multiline-plan>
rustmaestro run <multiline-plan>

Example plan (one block per line)
app TextEdit
wait 800
```

Grant Accessibility for shortcuts and Automation for System Events. Shortcuts act on the focused window. Use wait in milliseconds (0–60000), HTTPS URLs and shortcut letters a/c/v/s/f/t. Execution is sequential with no rollback.

## Verification

Run the tests and try the first command on disposable data before daily use. CI builds the app on macOS and tests the Rust core on macOS and Linux. Device access and interactive permissions need manual testing. No telemetry or automatic startup.
