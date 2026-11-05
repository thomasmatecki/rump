---
name: todos
description: Sync TODO markers in the rump codebase with GitHub issues on thomasmatecki/rump - file issues for untracked TODOs, close issues whose TODOs are resolved, and refresh rump.wiki/ISSUES.md.
---

# /todos — sync TODOs with GitHub issues

Conventions (also in `CLAUDE.md`):
- Every TODO is `TODO(#N)` where `#N` is an issue on `thomasmatecki/rump`.
  Prose references use `#N`; ignored defect tests use `#[ignore = "#N"]`.
- `rump.wiki/ISSUES.md` is the index of issues, their state and code sites.

## Steps

1. **Gather state.**
   - `grep -rnE 'TODO|FIXME|XXX|HACK|todo!\(' --exclude-dir=target --exclude-dir=.git .`
   - `gh issue list -R thomasmatecki/rump --state all --limit 200 --json number,title,state,labels`
   - Read `rump.wiki/ISSUES.md` and `git status` / `git log --oneline -20`.

2. **Untracked TODOs** (a marker without `(#N)`, or one referring to an issue
   that doesn't exist): read the surrounding code, then `gh issue create` with
   a concrete body — the defect or idea, the sites, any related/ignored tests,
   and a fix idea if the comment has one. Label `bug` for defects,
   `enhancement` for features/optimizations. Rewrite the marker to
   `TODO(#N)`. Several markers describing the same problem share one issue.

3. **Issues with no remaining markers or ignored tests** (open on GitHub, but
   nothing in the tree references them as `TODO(#N)` / `ignore = "#N"`):
   verify the fix — read the code and run `cargo test` (and
   `cargo test -- --ignored <name>` for its formerly ignored tests).
   - If the fix is **committed**, close it:
     `gh issue close N -c "Fixed in <sha> (<subject>): <what changed>; tests: <names>"`.
   - If the fix is **only in the working tree**, do not close it. Tell the user
     which files make up the fix and prompt them to commit it on its own
     (suggest a message ending with `Fixes #N`). Close it after they commit.

4. **Markers pointing at closed issues:** report them — either the issue was
   closed prematurely (reopen with a comment) or the marker is stale (remove
   it).

5. **Refresh `rump.wiki/ISSUES.md`** to match GitHub and the code sites.

6. **Report** a short table: created, closed, awaiting commit, stale markers.
   Don't commit anything yourself unless asked.
