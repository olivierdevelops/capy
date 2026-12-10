---
document_id: REL-0.28.0
title: Release 0.28.0 — an E0001 names the token that did not fit, a lexer refusal has a position
document_type: release
status: completed

created_date: 2026-12-10
last_updated: 2026-12-10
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

version: "0.28.0"
git_tag: v0.28.0
code_revision: 217e56e24616866fec8a5643d7a18f878e87eb8c
git_commit: 217e56e24616866fec8a5643d7a18f878e87eb8c
release_date: 2026-12-10
source_branch: capyler-g01b
previous_version: "0.27.1"
previous_tag: v0.27.1

affected_versions:
  from: "0.28.0"
  to: "0.28.0"

applicable_environments:
  - development

audience:
  - engineers
  - release-managers

scope: Records what shipped in 0.28.0, how it was verified, and the exact source state it was built from.

reason: DOCUMENTATION.md section 33 requires a release document tying the release to its plan, tests and Git tag.

related_documents:
  - PLAN-2026-0008
  - INC-2026-0005
  - PLAN-2026-0002
  - REL-0.27.1

supersedes: null
superseded_by: null

tags:
  - release
  - diagnostics
  - lexer

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-06-10
---

# Release 0.28.0 — an E0001 names the token that did not fit, a lexer refusal has a position

> **Status:** Completed
> **Created:** 2026-12-10
> **Last Updated:** 2026-12-10
> **Affected Versions:** 0.28.0
> **Owner:** Release Management
> **Affected Components:** capy-core, docs

## Summary

A minor release (the owner's choice, "use recommendations", capylar-go DD-166: the label is a new observable field). Three
changes to `E0001`, all additive for a consumer that ignores labels. The fourth item of the plan, P2 (one broken construct
gives one message), is **not built** and is not part of this release.

```text
  0.27.1                                          0.28.0
  ─────────────────────────────────────────────   ─────────────────────────────────────────────────
  recovered E0001: span only                      label 0 = the token that did not fit
  Library::parse lexer refusal: span 0:0          E0001 placed at the character, label there
  `let x = (1) g` names `)`                       names `g` (expected a newline, found "g")
```

## Release Identity

| Field | Value |
|---|---|
| Release Version | 0.28.0 |
| Git Tag | `v0.28.0` (to be created by the owner on the commit that carries this document) |
| Code Revision | `217e56e24616866fec8a5643d7a18f878e87eb8c` (commit B: version bump and changelog) |
| Release Date | 2026-12-10 |
| Source Branch | `capyler-g01b`, merged into `main` with `--no-ff` |
| Previous Version / Tag | 0.27.1 / `v0.27.1` |
| Repository | not pushed |
| Version source | `rust/Cargo.toml` `[workspace.package] version`, six member `capy-core` pins, `rust/Cargo.lock`; `capy version` prints `capy 0.28.0` |

A tag cannot name a commit that contains its own hash, so this document records B and the tag points at the
document commit R above it.

```text
   b7a3901  REL-0.27.1
      │
   3bfbaa6  P1 label            ──┐
   7b5feb9  L1 lexer, P3 R14      │
   7507ed2  PLAN-2026-0008 draft  ├──►  217e56e  chore(release): 0.28.0   (B = code_revision)
   7a0c4a4  plan approved       ──┘                    │
                                                       ▼
                                           R  docs(release): REL-0.28.0   ◄── tag v0.28.0 (owner)
```

## Plan

`PLAN-2026-0008` (approved revision 2, 2026-12-10).

## Project Standards Baseline

`program_docs/standards/index.md` revision 1. No helper or capture type changed.

## User Requirements

| Requirement | Source | Released Update | Result |
|---|---|---|---|
| An `E0001` says which token did not fit and where, without reading the message text | capyler DIAG-01; DD-153 Q8 and Q8b, DD-154 Q-S-1 (A), DD-157 | U-01 | PASS (test) |
| A lexer refusal from `Library::parse` has a position | DD-158 Q-G01b-1 (A), DD-159 Q-G01c-1 (A) | U-02 | PASS (test) |
| The end-of-statement rejection is recorded as furthest | PLAN-2026-0002 R14, DD-158 P3, DD-159 Q-G01c-2 (A) | U-03 | PASS (test) |
| One broken construct gives one message (P2) | DD-158 P2 | none | NOT BUILT |

## Added

- A recovered `E0001` carries label 0 on the token that did not fit (`does not fit here`, or a zero-wide `the statement ends here` for a token with no place in the source). Commit `3bfbaa6`.
- `Library::parse` returns a lexer refusal as an `E0001` whose primary span and first label are the character the lexer could not take. Commit `7b5feb9`.

## Changed

- Workspace version 0.27.1 to 0.28.0.
- A statement that goes on after a complete shape records the token where it should have ended; the message can change (`no library function matches token "let"` to `expected a newline, found "g"`) and so can the label. Recovery and the number of diagnostics are unchanged. See `INC-2026-0005`.

## Fixed

Nothing beyond the `Changed` item above (listed under `Fixed` in `CHANGELOG.md`).

## Removed

Nothing.

## Released Updates and Verification

| Update | Inciting User Requirement | What Changed | Do This | Expected Result | Evidence Source |
|---|---|---|---|---|---|
| U-01 | label | label 0 on a recovered E0001 | `cargo test --manifest-path rust/Cargo.toml --test diagnostics recovered_no_match_labels_the_token_that_did_not_fit` | pass | test |
| U-02 | placed lexer refusal | `Library::parse` places a lexer refusal; `Library::run` and the CLI keep the positionless error | `... --test diagnostics a_lexer_refusal_is_placed_at_its_character` | pass | test; golden `samples/backtick-unclosed` unchanged |
| U-03 | R14 | end-of-statement rejection recorded as furthest | `... --test diagnostics a_statement_that_goes_on_after_a_complete_shape_labels_the_token_after_it` | pass | test |

## Tests

Run in `rust/` on commit B (`217e56e`) and, before B, on `7a0c4a4`:

| Gate | Command | Exit | Key line |
|---|---|---|---|
| tests | `cargo test --workspace` | 0 | 189 passed, 0 failed (sum of every `test result` line), on `7a0c4a4` and on B; `golden_samples_match ... ok` |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` (as `.github/workflows/ci.yml` runs it) | 0 | no findings, on `7a0c4a4` and on B |
| publishable | `python3 devtools/check_publishable.py` | 0 | on B |
| docs | `mkdocs build --strict` (repository root) | 0 | `Documentation built`; on `7a0c4a4` and on the tree with the 0.28.0 docs |
| build | `cargo build --workspace --offline` | 0 | `capy-ffi v0.28.0` compiled; `capy version` prints `capy 0.28.0` |

No existing golden changed: `git diff b7a3901..7a0c4a4 --stat` lists no file under `samples/` and none under `rust/ffi`.
No failure, so no baseline comparison against `b7a3901` was needed. `cargo package` and the MSRV job of CI were not run.

## Validation

No separate validation report.

## Measured Results

R7 (the corpus diagnostic count) belongs to P2, which is not built. The plan's measurement uses the consumer's corpus (1156 `.cly` files and its `ambit.capy`) through a throwaway harness that is not committed; neither the corpus nor the harness is in this repository, and a stand-in would be an invented method. **W-08 NOT DONE.** The consumer's own measurement for the built parts (399 diagnostics before and after, per-file identical, every primary span the same, 19 label-0 spans moved, all later) is recorded in `PLAN-2026-0008` Risks and is not a result of this release. No performance claim. NOT MEASURED.

## Incidents

`INC-2026-0005` (mitigated by `7b5feb9`; status unchanged by this release).

## Troubleshooting

No new document.

## Release Verification Guide and Demo

No separate demo; the three rows above are the guide.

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
| API and CLI reference | UPDATED | `docs/diagnostics.md`, `docs/whats-new.md`; `library-keywords.md` NOT APPLICABLE (no directive changed); the C header is unchanged |
| Manual | NOT APPLICABLE | none |

## Source Changes

| Source | Change | Reason |
|---|---|---|
| `rust/src/orchestrator/features/make_parser.rs` | Modified | `stopped_label`; `LazyExp::Newline` noted at the two end-of-statement rejections |
| `rust/src/orchestrator/features/make_lexer.rs`, `rust/src/capy.rs` | Modified | positioned lexer refusal for `Library::parse`; `plain` for every other entry point |
| `rust/tests/diagnostics.rs` | Modified | three tests |
| `rust/**/Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `docs/diagnostics.md`, `docs/whats-new.md` | Modified | 0.28.0 |

## Known Issues

P2: one mistake in a block can still give several `E0001`s, the last one refusing correct code (`PLAN-2026-0008`). Its findings 1 to 3 are not started.

## Limitations

The label is on `E0001` only. The furthest token can differ from the one a reader means, as `INC-2026-0005` states.

## Follow-up Work

| Item | Destination |
|---|---|
| P2 findings, then a revised plan (W-06, W-07), and R7 (W-08) | `PLAN-2026-0008`, needs the owner |
| Tag and push | the owner |

## Deviations from the Plan and Proposal

`3bfbaa6` and `7b5feb9` were written before `PLAN-2026-0008` existed, on the consumer's decisions (DD-154, DD-157, DD-158, DD-159); the plan was written after the fact and its approval (DD-166) records the owner's acceptance (`DOCUMENTATION.md` section 24). The CHANGELOG entry for the label was missing at `7a0c4a4` and is added in B. W-08 and P2 (W-06, W-07) were not done.

## Upgrade Notes

A consumer that parsed the old message text of an `E0001` for a statement that goes on after a complete shape sees the new text; read label 0 instead. A consumer that ignores labels sees no change. The C API and `capy.h` are unchanged.

## Related Documents

- `PLAN-2026-0008`, `INC-2026-0005`, `PLAN-2026-0002`, `REL-0.27.1`

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-10 | Olivier, Claude | Initial release document |
