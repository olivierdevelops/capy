---
document_id: RPT-2026-0007
title: Validation of PLAN-2026-0011
document_type: report
status: under-review

created_date: 2026-12-31
last_updated: 2026-12-31
document_revision: 1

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
  from: "0.30.1"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: Result for each requirement of PLAN-2026-0011 after P3.

reason: DOCUMENTATION.md section 34 needs a validation report.

related_documents:
  - PLAN-2026-0011
  - TEST-2026-0018
  - INC-2026-0010

supersedes: null
superseded_by: null

tags:
  - validation

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-07-01
---

# Validation of PLAN-2026-0011

> **Status:** Under review
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Summary
R1 to R4 pass on commit `efaa683`. Not merged, not tagged; P5 and Cavi's round are not done.

## Plan Under Validation
PLAN-2026-0011 revision 2.

## Method
TEST-2026-0018.

## Requirement Results
| Requirement | Expected | Observed | Test | Result |
|---|---|---|---|---|
| R1 | lists hold no member twice; bounded memory | at most 52 MB on every measured form | TEST-2026-0018 M1, M2 | PASS |
| R2 | 0 differences where 0.30.0 finishes | 0 (2 inputs not compared) | T-02, T-03 | PASS |
| R3 | no public change, no new dependency | two private functions; one dependency | T-04 | PASS |
| R4 | change of behaviour recorded | CHANGELOG, whats-new, release document | - | PASS |

## Deviations From the Plan
- `check_publishable.py` was run from `rust/`; the command as GATE-001 writes it fails from the root, before and after.
- `capy check`: 128 of 129 libraries; the other is a sample that must be refused.
- wasm: one failure on both, covered by EXC-001.
- The old binaries were built a second time from a copy of `e9040d1`, so that both sides are known builds: the number of
  builds is one command line and one C library higher than the plan states.
- PROP-2026-0010 gives 33 levels for `f(...)` with Cavi's grammar; that is the engine's clean tree. A Cavi copy built on
  this commit accepts 32: at 33 the tree reads the outermost call as another shape (the first reading fails on the depth
  bound and another is taken), which Cavi refuses. 31 to 96 levels in eight kinds of line: every accepted program printed the
  right value.
- The builds in the worktree include two of the C library's profile (old, new), as the plan states.

## Unintended Behaviour
Peak footprint on one large file rose by about 12 MB (TEST-2026-0018).

## Unresolved Incidents
None of this change. A capture that names itself still overflows the stack (on 0.30.0 too; repaired on the 0.31.0 branch).

## Remaining Limitations
Only the measured forms of nesting. Cavi's own code on the newly accepted depths is not measured yet.

## Required Follow-Up
Merge, the archive at the release path, Cavi's round, then tag and push. 0.31.0 takes this change before its tag.

## Conclusion
Ready for the check before the merge to engine main.

## Related Documents
PLAN-2026-0011, TEST-2026-0018, INC-2026-0010.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
