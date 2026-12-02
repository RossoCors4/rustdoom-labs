# rustdoom-labs

A self-study lab series: build a Doom-like first-person shooter in Rust, from a blank window to a two-level game, plus a guide to making your own levels. Written to be followed offline, without an AI assistant.

## Start

Open `index.html` in a browser (JavaScript must be enabled for local files; it renders the code blocks).

```
xdg-open index.html     # Linux
open index.html         # macOS
```

## Contents

- `index.html`, `lab00-…` to `lab09-…`, `appendix.html`: the labs
- `style.css`, `labs.js`: shared styling and the code-block renderer
- `reference/`: the finished Cargo project (Labs 0-7), with unit tests, plus `extras/` (maps used by Labs 2-6)

## Status

The reference code has **not been compiled** yet (no Rust toolchain was available when it was written). First thing to do with Rust installed:

```
cd reference
cargo test
cargo run -- --check
cargo run
```

Fix anything that fails and update the matching lab page.
