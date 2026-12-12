# CLAUDE.md

## Build and test

- Always through `just` (`just --list`), never `cargo` directly: the recipes pass `--all-features`
  (binary, table rendering and progress bar sit behind the `bin` feature).
- `just harness-verify` is the gate (fmt-check, clippy, whole suite, no network); `[exceptions] no-ci`
  makes the local hooks the gate. `just check` adds audit/deny/machete (network).
- `just harness-quick <base>` checks only the delta (`scripts/harness-quick.sh`); it is the one
  documented place that calls `cargo` directly, since no recipe takes a test target.
- A test reading a non-Rust file names its path in a code line, never only in a `//` comment, or
  `harness-quick` does not select it.
- No fast-compile recipe on purpose (`docs/architecture.md`). Module layout: same file.

## Key design points

- `Command::exec` uses an `Rc<tempfile::TempFile>` shared with subprocess for stdout capture; the `Rc` is dropped (`drop(p)`) before reading so `Rc::get_mut` is always safe.
- `Context::new()` is infallible (uses `rustix::system::uname()`).
- Templates use minijinja v2; auto-escape is HTML only when `html_escape` is set, otherwise none (`src/renderer.rs:143`).
- The custom `rfc2822` filter converts ISO-8601 timestamps to RFC 2822 for display.
