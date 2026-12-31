---
document_id: REL-0.30.1
title: Release 0.30.1 — reading nested calls no longer fills the memory
document_type: release
status: under-review

created_date: 2026-12-31
last_updated: 2026-12-31
document_revision: 1

authors:
  - Claude (Sonnet 5.6)

owner: Release Management
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - capy-core

version: "0.30.1"
git_tag: v0.30.1
code_revision: efaa683c8e0d89b936e9f22c2273dc6df5f2daf4
git_commit: efaa683c8e0d89b936e9f22c2273dc6df5f2daf4
release_date: null
source_branch: cavi-engine-expect
previous_version: "0.30.0"
previous_tag: v0.30.0
affected_versions:
  from: "0.30.1"
  to: "0.30.1"

applicable_environments:
  - development

audience:
  - engineers

scope: What 0.30.1 holds, how it was verified and the source it is built from.

reason: DOCUMENTATION.md section 33.

related_documents:
  - PROP-2026-0010
  - PLAN-2026-0011
  - TEST-2026-0018
  - RPT-2026-0007
  - DEMO-2026-0007
  - INC-2026-0010
  - REL-0.30.0

supersedes: null
superseded_by: null

tags:
  - release
  - memory

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-07-01
---

# Release 0.30.1 — reading nested calls no longer fills the memory

> **Status:** Under review
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Release Management

## Summary
A patch. A line with calls inside calls no longer takes all memory. **Not released yet:** merge, Cavi's round, tag and push are
still to come.

```text
 0.30.0   each reuse appends the whole list again   -> 7x per level -> host killed
 0.30.1   a list holds each member once             -> at most 52 MB on the measured forms
```

## Release Identity
| Field | Value |
|---|---|
| Release Version | 0.30.1 |
| Git Tag | `v0.30.1` (not created: after Cavi's round) |
| Code Revision | `efaa683c8e0d89b936e9f22c2273dc6df5f2daf4` (commit B) |
| Release Date | not released |
| Source Branch | `cavi-engine-expect` (not merged) |
| Previous Version / Tag | 0.30.0 / `v0.30.0` |
| Repository | not pushed |
| Version source | `rust/Cargo.toml`, six member `capy-core` pins, `rust/Cargo.lock` |

## Plan
PLAN-2026-0011 (approved), proposal PROP-2026-0010.

## Project Standards Baseline
`program_docs/standards/index.md` revision 1; exception EXC-001.

## User Requirements
| Requirement | Source | Released Update | Result |
|---|---|---|---|
| Repair the memory fault; read everything as before | PROP-2026-0010 UQ-01 | U-01 to U-04 | PASS (RPT-2026-0007) |

## Added
`rust/tests/expectation_growth.rs`.

## Changed
Two changes of behaviour, both where 0.30.0 ran out of memory:
1. a deeply nested line with a mistake now gets its message;
2. some deeply nested correct lines are now accepted, up to the depth bound (0.30.0 stopped near 24). Through Cavi a `def`,
   assignment or argument line holds 32 calls inside each other, a `print` argument 31. One level past that, the engine can
   still return a clean tree that reads the outermost call as another shape, which Cavi refuses (`E_M2_UNSUPPORTED`);
   further levels give `E0003`. No wrong result was seen.

## Fixed
INC-2026-0010: `make_parser.rs` `LazyExp::same` and `add_missing`, at the three places that add to a list of expectations.

## Removed
Nothing.

## Released Updates and Verification
DEMO-2026-0007, U-01 to U-04.

## Tests
TEST-2026-0018.

## Validation
RPT-2026-0007.

## Measured Results
Highest footprint on the measured forms 52 MB (limit 64); instructions on the 10 largest ordinary files +0.78 % in all, +2.14 %
on the worst. One large file takes about 12 MB more at its peak.

## Incidents
INC-2026-0010 (mitigated here; resolved when released).

## Troubleshooting
No new document.

## Release Verification Guide and Demo
DEMO-2026-0007.

## Manual
None.

## System
No change.

## Documentation Impact
| Artifact | Decision | Updated Document or Reason |
|---|---|---|
| Release verification guide / demo | UPDATED | DEMO-2026-0007 |
| README.md | NOT APPLICABLE | no new capability |
| System documentation | NOT APPLICABLE | no component changes |
| Architecture documentation | NOT APPLICABLE | no component changes |
| API and CLI reference | UPDATED | `docs/whats-new.md`; no interface change |
| Manual | NOT APPLICABLE | nothing a user does differently |

## Source Changes
| Source | Change | Reason |
|---|---|---|
| `rust/src/orchestrator/features/make_parser.rs` | Modified | the repair |
| `rust/tests/expectation_growth.rs` | Added | test |
| `rust/**/Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `docs/whats-new.md` | Modified | 0.30.1 |

## Known Issues
- A capture that names itself (`r a` with `arg capture a any` and `set context.a a`) overflows the stack in `run`, as on 0.30.0.
  Repaired on the 0.31.0 branch.
- `wasm_check.sh` fails on `parse-recovery/broken.capy`, as on 0.30.0 (INC-2026-0003, EXC-001).
- Peak footprint on one of the largest Cavi files is about 15 % higher.

## Limitations
Only the measured forms of nesting are bounded by test.

## Follow-up Work
| Item | Destination |
|---|---|
| Take this change into 0.31.0 and correct its previous version | before the 0.31.0 tag |
| Merge, archive at the release path twice, round, tag, push | PLAN-2026-0011 P5 |

## Deviations from the Plan and Proposal
RPT-2026-0007.

## Upgrade Notes
Rebuild the library.

## Related Documents
PROP-2026-0010, PLAN-2026-0011, TEST-2026-0018, RPT-2026-0007, DEMO-2026-0007, INC-2026-0010, REL-0.30.0.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
