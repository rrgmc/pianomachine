# PianoMachine

A Rust + SDL3 app for learning to play songs from MIDI/KAR files. See
[`docs/PLAN.md`](docs/PLAN.md) for the idea and [`docs/specs/`](docs/specs/) for the specs.

## Worktrees

- **Always work in a git worktree, never in the main checkout.** Before the first edit to a tracked
  file, call `EnterWorktree` (or `git worktree add -b <branch> .claude/worktrees/<branch> master`).
- Keep the main checkout on a clean `master`: no edits, builds, branch switches or commits there.
- After merging, remove the worktree and delete its branch.
