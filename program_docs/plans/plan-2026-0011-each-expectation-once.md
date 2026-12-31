---
document_id: PLAN-2026-0011
title: "Implementation Plan: a list of expectations holds each member once (0.30.1)"
document_type: plan
status: approved

created_date: 2026-12-31
last_updated: 2026-12-31
document_revision: 2

approval:
  approved_by:
    - Project owner
  approved_date: 2026-12-31

authors:
  - Claude (Sonnet 5.6)

owner: Capy Engine
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - capy-core

affected_versions:
  from: "0.30.0"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: Work, gates and order for release 0.30.1.

reason: DOCUMENTATION.md section 24 needs an approved plan before a release.

related_documents:
  - PROP-2026-0010
  - TEST-2026-0018
  - INC-2026-0010

supersedes: null
superseded_by: null

tags:
  - plan
  - memory

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-07-01
---

# "Implementation Plan: a list of expectations holds each member once (0.30.1)"

> **Status:** Approved
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Objective, Scope and Proposal Baseline
PROP-2026-0010 revision 1: G-01, G-02, R1-R4, UC-01, UC-02, C-01. Not owned: 0.31.0 (branch `cavi-engine-grow`). **0.31.0 must take
this repair in and correct the previous version its release document names, before its tag.**

## Live Status Summary
Approved. Next: P2. Blockers: none for P2 to P4; P5 waits for a check of the results, then for Cavi's round. Target: 0.30.1.
A probe of C-01 (not committed, not released) gave the figures that TEST-2026-0018 calls known.

## Requirements and Use Cases
| Requirement | Planned Outcome | Acceptance | Phase |
|---|---|---|---|
| R1 | bounded lists | TEST-2026-0018 M1, M2 | P2 |
| R2 | same results | 0 differences | P3 |
| R3 | no public change | GATE-001 | P3 |
| R4 | recorded | documents present | P4 |

## Applicable Project Standards
As validated in PROP-2026-0010; GATE-002 with EXC-001 if the owner grants it, else PARTIAL and no release.

## Measurable Claims
All in TEST-2026-0018, written before the code.

## Prerequisites
cargo 1.99.1, go 1.24.1; deno for `wasm_check.sh`; the old engine is commit `e9040d1` (both say 0.30.0 before the version bump,
so binaries are named by commit). Every run of the old engine on nested or wrong text is under a memory guard.

## Phases, Entry Gates and Exit Gates
| Phase | Purpose | Entry | Exit |
|---|---|---|---|
| P1 | Records | - | owner approves PROP-2026-0010, this plan, EXC-001 |
| P2 | All code and tests, commit B | P1 | T-01 fails on e9040d1, passes on B |
| P3 | Gates and comparisons | B | TEST-2026-0018 actuals; validation report |
| P4 | Demo, docs, release document, commit R on B | P3 | gate of section 34 passed except merge and tag |
| P5 | Main moves, Cavi's round, then tag | R | see below |

## Order of main, archive and tag
```text
 owner: yes
    |
 B -> checks -> R            (branch cavi-engine-expect; these builds are not measured for Cavi)
    |
 merge to engine main        (after the yes, BEFORE Cavi's round; no tag yet)
    |
 archive: build.sh prepare from the main checkout at the released commit, twice, same hash
    |                        (the path the release uses: the archive holds source paths)
 Cavi: pin that hash -> one round, measuring that archive -> pass?
    |                                                          no: stop, tell the owner; a fix is a new commit
 tag v0.30.1, push main and tag
```
Before main moves, Cavi's round builds nothing that counts: only the engine's own builds in the worktree exist, and none of
them is pinned or measured.

**Number of builds** (one commit B, no rebuild between edits): old engine, one command line and one C library; new test run on
`e9040d1`, one; new engine in the worktree, one command line, one C library, and one build each for the gate commands
(`cargo build`, `clippy`, `test`, `wasm_check.sh`); **archive at the release path, two**; Cavi's round as Cavi's records state.
The probe builds made before this plan are recorded in TEST-2026-0018.

## Live Work Checklist
| Task | Phase | Description | Req | Files | Status |
|---|---|---|---|---|---|
| TASK-001 | P2 | T-01 first, shown to fail on e9040d1 | R1 | rust/tests/expectation_growth.rs | NOT STARTED |
| TASK-002 | P2 | C-01 | R1, R2 | rust/src/orchestrator/features/make_parser.rs | NOT STARTED |
| TASK-003 | P2 | version 0.30.1, CHANGELOG, whats-new | R4 | F-03, F-04 | NOT STARTED |
| TASK-004 | P3 | GATE-001, GATE-002, `capy check` on every `samples/*/lib.capy` | R3 | - | NOT STARTED |
| TASK-005 | P3 | T-02, T-03, M1-M3; actuals; validation report | R2 | testing/, reports/ | NOT STARTED |
| TASK-006 | P4 | demo, release document, indexes, INC-2026-0010 | R4 | program_docs/ | NOT STARTED |
| TASK-007 | P5 | merge, archive twice, round, tag, push | R4 | - | NOT STARTED |

## File and Artifact Checklist
F-01 to F-05 of PROP-2026-0010.

## Test and Validation Checklist
T-01 to T-03 of TEST-2026-0018. Manual: the demo rows. Compatibility: T-02, T-03. Performance: M1-M3.

## Documentation and Demo Checklist
CHANGELOG `[0.30.1]` Fixed (both halves of the change of behaviour); docs/whats-new.md; demo `demos/`, one U-NN row per fault
form; validation report `reports/`; release document with its identity, four verification rows and six documentation-impact
decisions. README, manuals, API, architecture: no change expected, decided and recorded in the release document.

## Version, Release and Rollout Checklist
| Item | Action | Status |
|---|---|---|
| Version | rust/Cargo.toml, six member crates' dependency, Cargo.lock | NOT STARTED |
| Release notes | releases/rel-0.30.1-release-notes.md | NOT STARTED |
| Release commit and tag | B, R, merge, v0.30.1 after Cavi's round | NOT STARTED |
| Rollout | Cavi pins the revision and archive | NOT STARTED |
| Post-release | demo rows against the tag | NOT STARTED |

**What Cavi does with it** (recorded in Cavi's repository, listed here for traceability): `engine-pin.json` gets
`engine_revision`, `native_archive_sha256`, `pinned_on`, `verified_by` and its note (`grammar_sha256` unchanged);
`run_stage_execute.py --release` at R; a Cavi incident for DEV-300; CHANGELOG and release document name engine version and
commit and both halves of the change of behaviour; accept programs above 24 levels and at the limit, and reject programs with a
missing comma and an unfinished line, each run through typecheck, expand, run and build under a memory guard.

## Decisions, Findings, Deviations and Blockers
| Date | Type | Finding or Decision |
|---|---|---|
| 2026-12-31 | decision | Number 0.30.1. The two fixes once planned for it went into 0.31.0 and do not travel with this repair. |
| 2026-12-31 | decision | Start from `e9040d1`, without the unreleased 0.31.0. |
| 2026-12-31 | finding | `wasm_check.sh` fails one case on 0.30.0 (INC-2026-0003): EXC-001 asked for. A second failure is not covered. |
| 2026-12-31 | approval | Asked of the project owner on 2026-12-31: "Do you approve the exception for that one failing browser test, and tagging and pushing engine 0.30.1 once Cavi 0.23.12 passes its tests?" Answer: "ok". Before it they were shown PROP-2026-0010, PLAN-2026-0011 and the limits of TEST-2026-0018 at commit 92bb17d, with both changes of behaviour. The repair itself was approved earlier the same day (Cavi ADR-0103). Merge to engine main waits for a check of the P3 and P4 results; tag and push wait for Cavi's round. |

## Rollout Strategy
As "Order of main, archive and tag".

## Rollback Strategy
Before the tag: revert B and R on main. After the tag: a new patch; tags are not moved. Cavi keeps its old pin until its round passes.

## Risks
Those of PROP-2026-0010. A Cavi limit can be missed after main has moved; the tag then waits.

## Completion Criteria and Final Traceability
R1 T-01, M1, M2; R2 T-02, T-03; R3 GATE-001; R4 release document. INC-2026-0010 is `resolved` in the release document, or
listed under Known Issues.

## Post-Implementation Review
Not yet.

## Does Not Claim
- That no other nesting form can use much memory or time; only the measured forms (ARCH-003).
- Anything about Cavi's Go code before Cavi's round.
- "Same" for inputs that 0.30.0 cannot finish: those are **not compared**.
- Anything about why `((a b))` parses without an error up to 32 levels.

## Related Documents
PROP-2026-0010, TEST-2026-0018, INC-2026-0010.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
| 2 | 2026-12-31 | Claude (Sonnet 5.6) | Approved; approval and its limits recorded. No change of scope. |
