# rump

## Code navigation

This project enables the `rust-analyzer-lsp` plugin (see `.claude/settings.json`).
Prefer the LSP tool over grep for Rust code intelligence: go-to-definition,
find references, hover types, and diagnostics after edits. Use grep for
non-Rust files, comments, and string literals.

## TODOs and GitHub issues

Every TODO is tracked as a GitHub issue on `thomasmatecki/rump` and marked
`TODO(#N)` in code (`#[ignore = "#N"]` on ignored defect tests, `#N` in prose).
The index is @notes/ISSUES.md; `/todos` syncs it.

- When you flag a new bug or TODO, open an issue (`gh issue create`) first and
  use its number in the marker. Update `notes/ISSUES.md`.
- When a change fixes an issue, prompt the user to commit that fix on its own
  (message ending `Fixes #N`). After it's committed, close the issue with the
  commit sha and what changed, remove the markers, and update `notes/ISSUES.md`.
