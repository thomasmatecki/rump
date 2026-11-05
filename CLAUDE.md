# rump

## Code navigation

This project enables the `rust-analyzer-lsp` plugin (see `.claude/settings.json`).
Prefer the LSP tool over grep for Rust code intelligence: go-to-definition,
find references, hover types, and diagnostics after edits. Use grep for
non-Rust files, comments, and string literals.

## TODOs and GitHub issues

Every TODO is tracked as a GitHub issue on `thomasmatecki/rump` and marked
`TODO(#N)` in code (`#[ignore = "#N"]` on ignored defect tests, `#N` in prose).
The index is @rump.wiki/ISSUES.md; `/todos` syncs it. `rump.wiki/` is the
GitHub wiki checked out as a submodule: commit and push changes there
(`git -C rump.wiki`), then commit the submodule bump here with the change it
records.

- When you flag a new bug or TODO, open an issue (`gh issue create`) first and
  use its number in the marker. Update `rump.wiki/ISSUES.md`.
- Every issue you open includes a proposed fix: the change, the code it
  touches, and how to check it (tests, and for performance, which benchmark
  should move). Read the code first; a sketch is fine.
- When a change fixes an issue, commit that fix on its own (message ending
  `Fixes #N`; see Commits). Then close the issue with the commit sha and what
  changed, remove the markers, and update `rump.wiki/ISSUES.md`.

## Commits

Commit without being asked after each big change, on the current branch. A big
change is one coherent unit of work that builds, passes `cargo test` and
`cargo clippy --all-targets`, and that you'd want to be able to revert by
itself, for example:

- a feature or a user-visible behaviour change
- a refactor that moves or renames modules
- a fix for a GitHub issue (always its own commit)
- a build, dependency or tooling change unrelated to the feature at hand

Don't commit small follow-up tweaks, work in progress, or anything that fails
to build or test; fold those into the next big commit. Split unrelated changes
into separate commits, staging only their files. Before staging, check
`git status`: the user may have staged or edited files themselves, and their
unrelated changes stay out of your commits. Write a short imperative subject
and, when useful, a body saying why. Don't push. After committing, tell the
user the sha and subject in one line.

Start the subject with a tag for each of these that applies, in this order:
`[performance]` (speed or allocations), `[readability]` (clearer code or docs,
same behaviour), `[ergonomics]` (easier to use: APIs, CLI, console, tooling).
For example, `[readability] Rewrite ConjunctionIndex::insert as if-let`, or
`[performance] [readability] …` for both. Leave the tags out when none fits,
e.g. for a bug fix or a feature.

End commit messages with the `Claude-Session:` trailer only. Don't add a
`Co-Authored-By:` line.
