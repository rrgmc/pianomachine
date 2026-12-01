# PianoMachine

A Rust + SDL3 app for learning to play songs from MIDI/KAR files. See
[`docs/PLAN.md`](docs/PLAN.md) for the idea and [`docs/specs/`](docs/specs/) for the specs.

## README

- **Keep [`README.md`](README.md) current.** Any change a user would notice (a feature, a platform, a
  status change such as the first code landing) updates the README in the same commit.

## Worktrees

- **Always work in a git worktree, never in the main checkout.** Before the first edit to a tracked
  file, call `EnterWorktree` (or `git worktree add -b <branch> .claude/worktrees/<branch> master`).
- Keep the main checkout on a clean `master`: no edits, builds, branch switches or commits there.
- After merging, remove the worktree and delete its branch.
