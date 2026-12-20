---
document_id: REL-0.30.0
title: Release 0.30.0 — a number literal may have an exponent
document_type: release
status: completed

created_date: 2026-12-20
last_updated: 2026-12-20
document_revision: 1

authors:
  - Olivier
  - Claude (Sonnet 5.5)

owner: Release Management
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - capy-core
  - docs

version: "0.30.0"
git_tag: v0.30.0
code_revision: bb70a2225791b4d97f6e584d362fd5b2d8524a48
git_commit: bb70a2225791b4d97f6e584d362fd5b2d8524a48
release_date: 2026-12-20
source_branch: cavi-adr0048
previous_version: "0.29.0"
previous_tag: v0.29.0

affected_versions:
  from: "0.30.0"
  to: "0.30.0"

applicable_environments:
  - development

audience:
  - engineers
  - release-managers

scope: Records what shipped in 0.30.0, how it was verified, and the exact source state it was built from.

reason: DOCUMENTATION.md section 33 requires a release document tying the release to its tests and Git tag.

related_documents:
  - REL-0.29.0

supersedes: null
superseded_by: null

tags:
  - release
  - lexer
  - number-literal

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-06-15
---

# Release 0.30.0 — a number literal may have an exponent

> **Status:** Completed
> **Created:** 2026-12-20
> **Last Updated:** 2026-12-20
> **Affected Versions:** 0.29.0
> **Owner:** Release Management
> **Affected Components:** capy-core, docs

## Summary

A minor release (the repository is pre-1.0 and its minor number carries every observable change). A number literal may
now carry an exponent: `1e21`, `1E21`, `1.0e-12`, `1.5E+3`. The consumer is capylar-go ADR-0048 (E1, E2: a float
constant is written as `print` writes it); the owner authorized the engine change on 2026-12-20.

```text
  0.29.0                                   0.30.0
  ──────────────────────────────────────   ─────────────────────────────────────────────
  1e21        lexes as  1  e21             one number token, a float (is_int:false)
  1.0e-12     lexes as  1.0  e  - 12       one number token, a float
  1e999       (never read)                 a float node holding an infinity; the host refuses it
  1.e  2else  unchanged                    unchanged (an exponent needs a digit after e)
```

## Release Identity

| Field | Value |
|---|---|
| Release Version | 0.30.0 |
| Git Tag | `v0.30.0` (to be created on the commit that carries this document) |
| Code Revision | `bb70a2225791b4d97f6e584d362fd5b2d8524a48` (commit B: the code, its tests, the version bump and the changelog) |
| Release Date | 2026-12-20 |
| Source Branch | `cavi-adr0048` (not merged) |
| Previous Version / Tag | 0.29.0 / `v0.29.0` |
| Repository | not pushed |
| Version source | `rust/Cargo.toml` `[workspace.package] version`, six member `capy-core` pins, `rust/Cargo.lock`; `capy version` prints `capy 0.30.0` |

Unlike 0.29.0, the bump is not a commit of its own: the first commit on the branch (`3c9e67a`) carries code and bump, and
`bb70a22` the correction below. A tag cannot name a commit that contains its own hash, so this document records B and the
tag points at the document commit R above it.

```text
   592a042  Merge parser-memo: release 0.29.0
      │
   3c9e67a  feat: a number literal may have an exponent (0.30.0, ADR-0048)
      │
   bb70a22  fix: an out-of-range literal (1e999) is a float node for the host to refuse   (B = code_revision)
      │
      R  docs(release): REL-0.30.0   ◄── tag v0.30.0
```

## Plan

None. The design is ADR-0048 E1 and E2 of the consumer (capylar-go) and the request in its `.agents/feature-requests`.

## Project Standards Baseline

`program_docs/standards/index.md` revision 1. No helper or capture type changed.

## User Requirements

| Requirement | Source | Released Update | Result |
|---|---|---|---|
| A float literal may be written with an exponent, and is the nearest float of its text | capylar-go ADR-0048 E1 | U-01 | PASS (test; end to end) |
| A literal beyond the float range reaches the host, which refuses it naming the literal | capylar-go ADR-0048 E2 | U-02 | PASS (test; the host's message is the host's) |
| Existing text reads as before (`1.e`, `2else`, `a.e1`) | additive rule | U-03 | PASS (test; 199 tests, goldens unchanged) |

## Added

- `rust/src/orchestrator/features/make_lexer.rs` `read_number`: `(e|E) [+|-] digits` after the digits and the optional fraction, only when a digit follows.
- `rust/src/orchestrator/features/value_parser.rs` `number_literal`: a literal with an exponent is a float (`is_int:false`), with or without a dot; its value is Rust's `f64` parse of the text, with no rounding of ours.
- `rust/src/gojson.rs` `with_infinity_as_range`: while set, `marshal_float` writes an infinity as `1e999` / `-1e999`. `rust/src/domain/ast_json.rs` sets it for `to_json*`, so a tree with such a literal is valid JSON that every reader finds out of range (Go's `ParseFloat` returns `ErrRange` with an infinity).
- `rust/tests/number_exponent.rs`: six tests.

## Changed

- `rust/src/orchestrator/features/fast_path.rs`: a single-number line whose float is not finite is left to the value parser, as an integer too long for `i64` already was.
- Workspace version 0.29.0 to 0.30.0.

## Fixed

Nothing.

## Removed

Nothing.

## Released Updates and Verification

| Update | Inciting User Requirement | What Changed | Do This | Expected Result | Evidence Source |
|---|---|---|---|---|---|
| U-01 | ADR-0048 E1 | the lexer and `number_literal` | `cargo test --offline --test number_exponent` | 6 passed | test |
| U-02 | ADR-0048 E2 | the JSON writer | `capy ast` of a file with `def x = 1e999` | `"float":1e999,"is_int":false` | test; end to end with capylar-go (below) |
| U-03 | additive | read_number | `cargo test --workspace --offline` | 199 passed | test |

## Tests

Run in `rust/` on commit B:

| Gate | Command | Exit | Key line |
|---|---|---|---|
| tests | `cargo test --workspace --offline --locked` | 0 | 199 passed, 0 failed (sum of every `test result` line) |
| clippy | `cargo clippy --workspace --all-targets --offline -- -D warnings` | 0 | no findings |
| publishable | `python3 devtools/check_publishable.py` | 0 | 3 crates publish-ready |
| docs | `mkdocs build --strict` (repository root) | 0 | `Documentation built` |
| build | `cargo build --workspace --offline --locked` | 0 | `capy-cli v0.30.0` compiled |

`cargo package` and the MSRV job of CI were not run.

## Validation

No separate validation report. End to end with the consumer: the FFI archive of B was built into a separate target
directory and `cavi run` printed `1e21 1e-12 1500.0 2.0222662487959506e-21` for the four literals of ADR-0048.

## Measured Results

None taken.

## Incidents

None.

## Troubleshooting

No new document.

## Release Verification Guide and Demo

No separate demo; the table above is the guide.

## Manual

None.

## System

No change to `SYS-2026-0001` or the architecture documents.

## Documentation Impact

| Artifact | Decision | Updated Document or Reason |
|---|---|---|
| Release verification guide / demo | NOT APPLICABLE | table above |
| README.md | NOT APPLICABLE | no headline capability |
| System documentation | NOT APPLICABLE | no new component |
| Architecture documentation | NOT APPLICABLE | no new component |
| API and CLI reference | UPDATED | `docs/whats-new.md`; the C header and the CLI are unchanged |
| Manual | NOT APPLICABLE | none |

## Source Changes

| Source | Change | Reason |
|---|---|---|
| `rust/src/orchestrator/features/make_lexer.rs`, `value_parser.rs`, `fast_path.rs` | Modified | exponent, float node |
| `rust/src/gojson.rs`, `rust/src/domain/ast_json.rs` | Modified | an infinity written as an out-of-range number |
| `rust/tests/number_exponent.rs` | Added | tests |
| `rust/**/Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `docs/whats-new.md` | Modified | 0.30.0 |

## Known Issues

- A text such as `3e5` that an existing library read as a number followed by a name is now one float. No library in this repository does.
- An out-of-range literal is written to the tree as `1e999` whatever digits were written; the host sees that text, not the source text.
- A library `float` capture (`make_evaluator.rs`) accepts `1e999` as an infinity, as before.

## Limitations

A literal beyond the range is not refused by the engine; a host that does not check a float for finiteness receives an infinity.

## Follow-up Work

| Item | Destination |
|---|---|
| Tag, merge, shared archive refresh | the consumer's compiler engineer |

## Deviations from the Plan and Proposal

The first commit of the branch made the engine refuse `1e999` (`bad number`). The consumer's ADR-0048 E2 wants the host to refuse it naming the literal, so the second commit reverts that and hands the host a float node.

## Upgrade Notes

None for existing inputs. A host that reads the tree should refuse a float that does not fit its type.

## Related Documents

- `REL-0.29.0`

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-20 | Olivier, Claude | Initial release document |
