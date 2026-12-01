# The repository itself

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## How the documents are organised

**The documents follow KaraokeMachine's layout** (2026-11-30), each answering one question:

- [`docs/decisions/`](README.md): why something is the way it is. Authoritative.
- [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) and [`docs/architecture/`](../architecture/): how it
  is built, and what was found building it.
- [`docs/research/`](../research/): investigations; findings, never commitments.
- [`docs/plans/`](../plans/): what is being built, in which milestones. A plan is deleted in the
  change that finishes it, once what it found has moved to the architecture notes and here.

It replaced a single spec, `docs/specs/pianomachine-v1.md`, which mixed all four. A spec is fine for
settling a design; once code exists, the decisions outlive it and the plan does not.

## The order things are built in

**Something playable first, packages once parts are proven** (2026-11-30). The milestones are in
[`docs/plans/v1.md`](../plans/v1.md).

## The song corpus is used, never copied

**A large local library of MIDI and KAR files is used to test parsing, playback and parts, and none
of it is committed** (2026-11-30). It is not redistributable and far too large. When a file exposes a
bug, a minimal synthetic fixture that reproduces its shape is added instead. No committed file names
where the library is, or anything else about the machine it is on.
