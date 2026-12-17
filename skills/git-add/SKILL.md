---
name: git-add
description: Stage the changes for a file or task the user names, so the staged snapshot builds on its own, and leave unrelated changes unstaged. Then suggest a one-line commit subject without committing. Pass the task and the files it touches as arguments.
model: haiku
effort: medium
context: fork
background: false
---

Task to stage: $ARGUMENTS

Keep tool output small: don't print full diffs, patches, or build logs.

1. Run `git status --short` and `git diff --stat`. Only read the hunks for
   files that mix related and unrelated changes.
2. Stage the requested changes along with everything they depend on (imports,
   untracked files, call sites, build wiring, lock entries), so that `HEAD`
   plus the index builds on its own. Stage whole files with `git add <path>`.
   Don't use `git add -A`, `git add .`, or `git add -u`, and don't stage
   secrets such as `.env*` or key files. If a dependency drags in an
   unrelated feature, leave it unstaged and mention it in the summary.
3. For mixed files, write the patch to the scratchpad, filter it there, and
   apply it with `git apply --cached --recount`. To drop a change, delete its
   `+` lines and turn its `-` lines into context lines (replace `-` with a
   space). Don't use `git add -p` or `git add -i`: they wait for input and
   hang. Leave the working tree and anything already staged untouched.
4. Verify the index: remove `<scratchpad>/index/`, run
   `git checkout-index -a --prefix=<scratchpad>/index/`, then, in that copy,
   run the project's fastest type-check on the affected packages only (for
   example, `cargo check -p <crates> --quiet`, with one shared
   `CARGO_TARGET_DIR` for the session). Show only error lines. Run lints or
   tests only if the task asks for them. Say whether you verified.
5. Summarize the staged and left-out changes in a few lines, and suggest a
   commit subject based on the request and `git diff --cached --stat`: one
   line, no body. Don't commit.
