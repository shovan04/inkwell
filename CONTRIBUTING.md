# Contributing to Inkwell

Thanks for taking the time to improve Inkwell. This project is a clean-room,
original implementation: contributions must not include Inkdrop source code,
assets, icons, branding, or copied documentation/content. See the legal note in
[LICENSE](LICENSE) and [PLAN.md](PLAN.md).

## Getting started

Requirements: Node.js 20.19+ (or 22+), npm, and macOS/Linux/Windows for the
relevant target. On macOS, code signing/notarization credentials are optional for
local builds.

```bash
npm install
npm run dev          # development build with hot reload
npm run typecheck    # TypeScript checks (node + web)
npm run build        # production build into out/
npm run test:e2e     # build + both Playwright _electron suites
npm run package      # unpackaged macOS build in dist/
npm run dist         # macOS DMG/zip (arm64/x64) via electron-builder
```

The E2E suites use a temporary `INKWELL_USER_DATA` directory and can be pointed
elsewhere with `E2E_BASE`. They expect a production build (`npm run build` is run
by `npm run test:e2e`).

## Project layout

- `src/main` — Electron main process, menus, IPC, persistence, dialogs.
- `src/preload` — contextBridge API.
- `src/renderer` — React UI, store, components, and `lib/` (search, templates,
  Markdown pipeline, notebooks, shortcuts, export, persistence).
- `tests/` — Playwright end-to-end suites (`tests/README.md`).
- `docs/screenshots/` — documentation screenshots.
- `resources/` — app icon; `tools/make-icon.mjs` regenerates the PNG.
- `PLAN.md` — design/architecture/roadmap notes; `README.md` — usage.

## Development expectations

- Keep the change focused and atomic. Use short, imperative commit subjects
  (e.g. `Fix task checkboxes in live preview`) with a body explaining the why
  when needed.
- TypeScript strict mode: no `any` escape hatches unless justified and typed at
  the boundary. Follow the existing style (React function components, zustand
  store actions in `src/renderer/src/store/useStore.ts`, pure logic in `lib/`).
- When changing behavior, add or update an E2E assertion in `tests/` where
  practical. Run `npm run typecheck`, `npm run build`, and `npm run test:e2e`
  before opening a pull request.
- Do not commit `node_modules/`, `out/`, `dist/`, `release/`, local data, or
  credentials. Build outputs are reproducible; the workspace data is local and
  should stay out of git (tests use temp directories).
- Do not add generated files that change nondeterministically (e.g. builder
  debug artifacts) to the repository.
- If you change persistence, import/export, or the data model, update
  `PLAN.md` (and `README.md` if user-facing behavior changes) and mention
  migration/normalization considerations.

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

- Inkwell version (or commit) and OS/architectue,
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
- Ensure the build is unsigned-by-default safe for local use and that packaging
  still works if you touch `electron-builder.yml` or resources.
- Be respectful and constructive; see the code of conduct in
  [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).