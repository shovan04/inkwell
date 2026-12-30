# End-to-end tests

These suites drive the built app with Playwright's `_electron` launcher, using a throwaway
`INKWELL_USER_DATA` directory per run (override the root with `E2E_BASE`). They require a
production build first:

```bash
npm run build
node tests/e2e-notes.mjs            # ~25 checks: UI, Telescope, search, templates,
                                    # editor/preview, trash, settings, persistence
node tests/e2e-backup-restore.mjs   # ~7 checks: link picker, apply-template, backup export/
                                    # restore, Markdown import, note export, pin/unpin, relaunch
```

Or run both (build + suites) with:

```bash
npm run test:e2e
```

Each suite logs `PASS`/`FAIL` per step, plus any page/console errors, and exits non-zero on
failure. Screenshots are written under `<E2E_BASE>/shots-notes` and `<E2E_BASE>/shots-backup`.

Notes:

- The Telescope requires a prefix followed by a space to scope (`> `, `b `, `t `, `# `, `h `).
- The template picker is opened via the `Use Template…` command (or a note context menu), not by
  an unscoped palette query.
- The suites assume the seeded demo workspace and deterministic app behaviour; they wipe their
  temporary data directory on every run.