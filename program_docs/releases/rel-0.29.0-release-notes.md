---
document_id: REL-0.29.0
title: Release 0.29.0 — the parser remembers what each shape matched (packrat memo)
document_type: release
status: completed

created_date: 2026-12-15
last_updated: 2026-12-15
document_revision: 1

authors:
  - Olivier
  - Claude (Opus 5.5)

owner: Release Management
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - capy-core
  - docs

version: "0.29.0"
git_tag: v0.29.0
code_revision: 94ece2d6e90bfec1a0c44c95a12fcec3a53b3300
git_commit: 94ece2d6e90bfec1a0c44c95a12fcec3a53b3300
release_date: 2026-12-15
source_branch: parser-memo
previous_version: "0.28.0"
previous_tag: v0.28.0

affected_versions:
  from: "0.29.0"
  to: "0.29.0"

applicable_environments:
  - development

audience:
  - engineers
  - release-managers

scope: Records what shipped in 0.29.0, how it was verified, and the exact source state it was built from.

reason: DOCUMENTATION.md section 33 requires a release document tying the release to its tests and Git tag.

related_documents:
  - REL-0.28.0
  - PLAN-2026-0002

supersedes: null
superseded_by: null

tags:
  - release
  - parser
  - performance

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-06-15
---

# Release 0.29.0 — the parser remembers what each shape matched (packrat memo)

> **Status:** Completed
> **Created:** 2026-12-15
> **Last Updated:** 2026-12-15
> **Affected Versions:** 0.29.0
> **Owner:** Release Management
> **Affected Components:** capy-core, docs

## Summary

A minor release (the repository is pre-1.0 and its minor number carries every observable change; this one changes
speed, not output). The matcher kept nothing between the alternatives of an ordered choice, so a call nested in
argument position was parsed again by every alternative that reached it. It now remembers, for one parse, the
outcome of each shape at each token position. The consumer's request is capylar-go REF-2026-0164 option A; the owner
approved the merge and the pin on 2026-12-15 ("yes").

```text
  0.28.0                                          0.29.0
  ─────────────────────────────────────────────   ─────────────────────────────────────────────────
  try_match: rewind on failure, remember nothing  try_match: look up (shape, token position) in Memo
  nested call: x8 work per level                  nested call: a constant per level
  trees, diagnostics, run() errors                byte-identical (R7)
```

## Release Identity

| Field | Value |
|---|---|
| Release Version | 0.29.0 |
| Git Tag | `v0.29.0` (to be created by the owner on the commit that carries this document) |
| Code Revision | `94ece2d6e90bfec1a0c44c95a12fcec3a53b3300` (commit B: version bump and changelog) |
| Release Date | 2026-12-15 |
| Source Branch | `parser-memo`, merged into `main` with `--no-ff` |
| Previous Version / Tag | 0.28.0 / `v0.28.0` |
| Repository | not pushed |
| Version source | `rust/Cargo.toml` `[workspace.package] version`, six member `capy-core` pins, `rust/Cargo.lock`; `capy version` prints `capy 0.29.0` |

The change itself is commit `7de0f4d` (parent `31dda7d`, the 0.28.0 merge). A tag cannot name a commit that
contains its own hash, so this document records B and the tag points at the document commit R above it.

```text
   31dda7d  Merge capyler-g01b: release 0.28.0
      │
   7de0f4d  parser: remember each shape's match per token position (packrat memo)
      │
   94ece2d  chore(release): 0.29.0   (B = code_revision)
      │
      R  docs(release): REL-0.29.0   ◄── tag v0.29.0 (owner)
```

## Plan

None. The change is one commit with a stated design in its message and in `CHANGELOG.md`; see Deviations.

## Project Standards Baseline

`program_docs/standards/index.md` revision 1. No helper or capture type changed.

## User Requirements

| Requirement | Source | Released Update | Result |
|---|---|---|---|
| Calls nested in argument position parse in time that does not grow by a factor per level | capylar-go REF-2026-0164 option A | U-01 | PASS (measured, consumer) |
| Trees, diagnostics and `Library::run` errors do not change | R7 | U-02 | PASS (test; corpus) |

## Added

Nothing.

## Changed

- `rust/src/orchestrator/features/make_parser.rs`: `Memo`, a per-parse table keyed by (shape, token position). An entry keeps the outcome (the `FuncCall` and end position, or failure), the punctuation splits a success made, and a summary of what the attempt noted in the furthest-failure record; a reuse replays all of it, so trees and diagnostics are unchanged. An attempt that met the capture or expression bound is kept for its exact depth only. A position is used only while no punctuation split at or after it is in force. The memo is new per parse and emptied after each top-level statement. Commit `7de0f4d`.
- Workspace version 0.28.0 to 0.29.0.

## Fixed

Nothing.

## Removed

Nothing.

## Released Updates and Verification

| Update | Inciting User Requirement | What Changed | Do This | Expected Result | Evidence Source |
|---|---|---|---|---|---|
| U-01 | nested calls | the memo | parse a program with calls nested six deep with the capylar-go grammar | 18 s before, 0.02 s after; a 40-deep nesting past the bound answers at once | measured by the consumer (autobench) |
| U-02 | R7 | memo on and off give equal output | `cargo test --manifest-path rust/Cargo.toml --lib memo_tests` | pass | test |

## Tests

Run in `rust/` on commit B (`94ece2d`), `--offline --locked`:

| Gate | Command | Exit | Key line |
|---|---|---|---|
| tests | `cargo test --workspace --offline --locked` | 0 | 193 passed, 0 failed (sum of every `test result` line) |
| clippy | `cargo clippy --workspace --all-targets --offline -- -D warnings` | 0 | no findings |
| publishable | `python3 devtools/check_publishable.py` | 0 | 3 crates publish-ready |
| docs | `mkdocs build --strict` (repository root) | 0 | `Documentation built` |
| build | `cargo build --workspace --offline --locked` | 0 | `capy-cli v0.29.0` compiled |

The `memo_tests` parse every sample script, and 19 broken copies of each, plus nested calls across the capture bound and
split punctuation, with and without the memo, and require equal trees, diagnostics and `run()` results. No existing golden
changed. `cargo package` and the MSRV job of CI were not run.

## Validation

No separate validation report.

## Measured Results

Recorded by the agent that built the change, on commit `7de0f4d` against `31dda7d`:

| Measure | Before | After |
|---|---|---|
| `capy ast` output over the consumer's corpus | reference | identical on 1,785 of 1,785 files |
| a TaskGroup program, run, equal load | 20.9 s | 4.1 s |
| a depth-6 nested call check | 18 s | 0.02 s |

These figures come from the consumer's autobench harness and corpus, which are not in this repository; they were not
reproduced here. No memory figure was taken (a memo costs memory per parse): NOT MEASURED.

## Incidents

None.

## Troubleshooting

No new document.

## Release Verification Guide and Demo

No separate demo; the two rows above are the guide.

## Manual

None.

## System

No change to `SYS-2026-0001` or the architecture documents.

## Documentation Impact

| Artifact | Decision | Updated Document or Reason |
|---|---|---|
| Release verification guide / demo | NOT APPLICABLE | rows above |
| README.md | NOT APPLICABLE | no headline capability |
| System documentation | NOT APPLICABLE | no new component |
| Architecture documentation | NOT APPLICABLE | no new component |
| API and CLI reference | UPDATED | `docs/whats-new.md`; the C header and the CLI are unchanged |
| Manual | NOT APPLICABLE | none |

## Source Changes

| Source | Change | Reason |
|---|---|---|
| `rust/src/orchestrator/features/make_parser.rs` | Modified | `Memo` and its tests |
| `rust/**/Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `docs/whats-new.md` | Modified | 0.29.0 |

## Known Issues

None known. A grammar whose shapes the memo cannot reuse (a position under a punctuation split) is parsed as before.

## Limitations

The memo lasts one parse and one top-level statement; nothing is shared between parses.

## Follow-up Work

| Item | Destination |
|---|---|
| Tag and push | the owner |
| Memory figure for the memo | not planned |

## Deviations from the Plan and Proposal

No plan document was written for this change (the earlier releases of this series had one); the design is in the message of `7de0f4d` and the owner's approval is the capylar-go question quoted in Summary. The timings are the consumer's, not reproduced here.

## Upgrade Notes

None. Output is unchanged; only speed.

## Related Documents

- `REL-0.28.0`, `PLAN-2026-0002`

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-15 | Olivier, Claude | Initial release document |
