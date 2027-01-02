# Contributing to Inkwell

Thanks for taking the time to improve Inkwell. This project is a clean-room,
original implementation: contributions must not include Inkdrop source code,
assets, icons, branding, or copied documentation/content. See the legal note in
[LICENSE](LICENSE) and [PLAN.md](PLAN.md).

## Getting started

The `rust` branch contains the native Inkwell app, built with Rust (edition
2024) and GPUI. Use a current stable Rust toolchain with Cargo on macOS.
The original Electron app lives on the `main` branch.

```bash
cargo run --locked           # build and run the native app
cargo check --locked         # check Rust code without linking
cargo test --locked          # run the Rust tests
cargo build --release --locked
```

For manual testing, launch Inkwell with a temporary workspace so you can try
import, restore, and other data changes away from your personal notes.

```bash
test_workspace="$(mktemp -d)"
INKWELL_USER_DATA="$test_workspace/data.json" cargo run --locked
```

## Project layout

- `src/main.rs` — native entry point.
- `src/app/` — GPUI views, menus, shortcuts, dialogs, and workspace actions.
- `src/editor.rs` and `src/preview.rs` — editor and Markdown preview logic.
- `src/data.rs`, `src/persist.rs`, and `src/seed.json` — workspace model,
  persistence, and first-run data.
- `src/search.rs`, `src/fuzzy_search.rs`, and `src/templates.rs` — search and
  template logic.
- `resources/`, `cmake/`, and `CMakeLists.txt` — app assets and packaging.
- [NATIVE-PLAN.md](NATIVE-PLAN.md) and [UI-GUIDE.md](UI-GUIDE.md) — native
  architecture decisions and UI guidance.

## Development expectations

- Keep changes focused. Use short, imperative commit subjects such as
  `Fix task checkboxes in live preview`.
- Follow the style of the Rust modules you touch and keep formatting changes
  scoped to your diff.
- Run `cargo check --locked` and `cargo test --locked` before opening a pull
  request. Add or update focused Rust tests for behavior changes where
  practical. For GPUI changes, verify the affected flow in the running app and
  describe what you checked.
- Keep `Cargo.lock` in sync with dependency changes. Keep `target/`, `build/`,
  local workspace data, backups, and credentials out of Git.
- For changes to persistence, import/export, or the data model, explain how
  existing workspace files are handled. Update the relevant documentation when
  user-facing behavior changes.

## Packaging on macOS

Install CMake (3.20 or newer) and Make to build a local DMG. Run `make package`
for a host build under `build/`. For a specific architecture, use
`make build-mac ARCH=arm` (Apple Silicon) or `make build-mac ARCH=x86` (Intel).
Install the corresponding Rust target with `rustup target add` if needed.
Architecture-specific DMGs land under `build/mac/<architecture>/`.

The DMG layout comes from `resources/dmg-layout.DS_Store`, with artwork from
`resources/dmg-background.png`. Check the mounted DMG if you change either
asset. See [Packaging & distribution](README.md#packaging--distribution) for
platform requirements and support status.

## Clean-room and licensing

- Inkwell is original. Do not paste Inkdrop code, screenshots with proprietary
  assets, brand assets, or documentation text into the project. High-level
  observations about workflow/information architecture are fine; copied material
  is not.
- All contributions are licensed under the MIT license in [LICENSE](LICENSE).
  By submitting a pull request, you agree that your contribution is licensed
  under the same terms.
- Keep user data local and private. Do not include real notes, backups, or
  credentials in issues, screenshots, or commits.

## Reporting bugs and requesting features

Open an issue with:

- Inkwell version (or commit) and OS and architecture,
- steps to reproduce, expected vs. actual behavior,
- relevant logs/errors (redact personal data),
- for UI issues, a screenshot or the affected view/theme,
- for data issues, the shape of the affected data (redacted) and whether it
  happened after import/restore/packaging.

For feature requests, describe the workflow and the problem it solves; note
whether it is local-only or requires cloud/sync (which is not implemented).

## Pull requests

- Small, reviewable PRs; one logical change per PR when possible.
- Include a short description, testing evidence (commands/results), and any
  doc/plan updates.
- For packaging changes, include the command you ran, the target architecture,
  and whether the resulting DMG opened as expected.
- Be respectful and constructive; see the code of conduct in
  [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
