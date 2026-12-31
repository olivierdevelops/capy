---
document_id: PROP-2026-0010
title: "Proposal: a list of expectations holds each member once"
document_type: proposal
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

scope: Stops the growth of the expectation lists that fills the memory while nested calls are read. Release 0.30.1.

reason: A short script can take all memory of the host, with a typing mistake or without one (ARCH-003).

related_documents:
  - PLAN-2026-0011
  - TEST-2026-0018
  - INC-2026-0010

supersedes: null
superseded_by: null

tags:
  - memory
  - diagnostics
  - parser

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-07-01
---

# "Proposal: a list of expectations holds each member once"

> **Status:** Approved
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Decision Requested
Approve the repair below as patch 0.30.1, with plan PLAN-2026-0011, limits TEST-2026-0018 and the exception EXC-001 asked for
here. It does not authorize any other engine change, a change of a message, or the contents of 0.31.0.

## Original User Request
| ID | What Was Asked or Said | Source and Date | Interpretation Notes |
|---|---|---|---|
| UQ-01 | Repair in this engine the fault by which reading nested calls fills the memory, include it in Cavi 0.23.12, read every program as before with the same messages; any difference comes to the owner. (Paraphrase.) | Cavi repository, ADR-0103 D1, D2, 2026-12-31 | The engine documents and the number 0.30.1 are asked for here. |

## Problem and Evidence
```text
[script with calls inside calls] -> [list grows about 7x per level] -> [400 MB and more] -> [host killed, no message]
```
| Problem | Affected Users | Evidence | Consequence | UQ IDs |
|---|---|---|---|---|
| The "what was expected here" lists are appended to without a look at what they hold; the memo appends its copy again on each reuse (`make_parser.rs` `note_lazy`, `replay`, `Recording::take`) | every host of the engine | INC-2026-0010: 679,268 members, 21 different, at 4 levels of a line with a missing comma; a correct line stops at 24 levels | the host is killed | UQ-01 |

## Goals and Non-Goals
| ID | Goal and Observable Outcome | How |
|---|---|---|
| G-01 | The measured forms of INC-2026-0010 end with a result or an error, in bounded memory | R1 |
| G-02 | Nothing else changes | R2, R3 |

Non-goals: other ways to make the engine slow or large; the parse of `((a b))`; the other faults planned for the engine.

## Requirements
| ID | Requirement | Type | Source | Acceptance Criteria | Goal |
|---|---|---|---|---|---|
| R1 | A list of expectations holds no member twice | operations | INC-2026-0010 | TEST-2026-0018 M1, M2 | G-01 |
| R2 | Same tree and same diagnostics wherever 0.30.0 finishes | compatibility | UQ-01, GOAL-002 | 0 differences (T-02, T-03) | G-02 |
| R3 | No public type changes; no new dependency | compatibility | ARCH-001, ARCH-002 | GATE-001 | G-02 |
| R4 | The change of behaviour is stated in CHANGELOG and release document | docs | UQ-01 | both entries | G-02 |

## Use Cases
| ID | User Outcome | Trigger | Visible Result | Error Paths | Req | Test |
|---|---|---|---|---|---|---|
| UC-01 | A wrong nested line is reported | `capy ast LIB SCRIPT --json` or the C interface | the message the rule already gives | none new | R1, R2 | T-01, T-02 |
| UC-02 | A correct nested line is read | the same | the tree, or `nesting too deep` at the depth bound | none new | R1 | T-01 |

**Change of behaviour.** (a) A line that 0.30.0 killed now gets its message. (b) Some correct lines that 0.30.0 killed are now
accepted: with Cavi's grammar, correct calls inside calls stop at 24 levels today and are accepted up to the depth bound
(probe: 33 levels for `f(...)`, 32 for `a.f(...)`).

## Project Standards Baseline
| Standards Index | Revision | Validated At |
|---|---|---|
| program_docs/standards/index.md | 1 | 2026-12-31 |

## Project Validation
| Rule | Applicability | Proposal Evidence | Initial Result | Exception or Follow-Up |
|---|---|---|---|---|
| GOAL-001 | Applies | no grammar added to the engine | PASS | none |
| GOAL-002 | Applies | no public change; more inputs accepted | PASS | state (b) in CHANGELOG |
| PHIL-001 | Applies | every figure in TEST-2026-0018 names how it was got | PASS | none |
| PHIL-002 | Applies | known wasm failure is recorded, not smoothed | PASS | see GATE-002 |
| CODE-001 | Applies | files staged by name | PASS | none |
| CODE-002, CODE-003 | Not applicable | no helper or keyword | NOT APPLICABLE | none |
| ARCH-001, ARCH-002 | Applies | two private functions | PASS | none |
| ARCH-003 | Applies | repairs a way to abort the host, for the measured forms only | PASS | new test adds the depth cases |
| QUAL-001 | Applies | whole corpus, `capy check` of every `samples/*/lib.capy` | PASS | wasm corpus: EXC-001 |
| QUAL-002 | Applies | TEST-2026-0018 written before the code | PASS | none |
| QUAL-003 | Applies | new test must fail on e9040d1 first | PASS | none |
| GATE-001 | Applies | planned | PASS | none |
| GATE-002 | Applies | `wasm_check.sh` fails on one case before and after (INC-2026-0003) | EXCEPTION REQUESTED | EXC-001 |

**EXC-001 (approved 2026-12-31, in the exceptions register).** Rule: GATE-002, the `wasm_check.sh` line. Reason: INC-2026-0003, a failure
that exists in 0.30.0. Scope: the one case `parse-recovery/broken.capy`, this release only; any other wasm difference fails.
Expiry: when v0.30.1 is tagged. Approver: the project owner. Without it the gate is PARTIAL and the release does not go out.

## Implementation Design
| Change ID | UC | Method | Failure Path | Requirement | Feasibility |
|---|---|---|---|---|---|
| C-01 | UC-01, UC-02 | `LazyExp::same` and `add_missing`; used in the three places that add at an equal position | none; a linear look-up over a list bounded by the grammar (longest seen 29) | R1, R2 | tried as a probe |

```text
 attempt fails at furthest position
   today:  list = list + notes            (repeats kept, copied again by the memo)
   after:  list = list + (notes not yet in list)
```
No message can change by reading the code: the readers are `expected_set` (builds a `BTreeSet`) and two `is_empty` tests.

## Expected Code and Documentation Changes
| ID | Path | CRUD | Edit | Change | Req |
|---|---|---|---|---|---|
| F-01 | rust/src/orchestrator/features/make_parser.rs | UPDATE | C-01 | C-01 | R1 |
| F-02 | rust/tests/expectation_growth.rs | CREATE | T-01 | C-01 | R1 |
| F-03 | rust/Cargo.toml, member crates' `capy-core` version, Cargo.lock | UPDATE | 0.30.1 | - | R4 |
| F-04 | CHANGELOG.md, docs/whats-new.md | UPDATE | Fixed; change of behaviour | - | R4 |
| F-05 | program_docs/ (this set, then test results, validation report, demo, release, indexes) | CREATE/UPDATE | records | - | R4 |

## Alternatives Considered
| Alternative | Why not |
|---|---|
| Look for repeats only when a list passes a length | bounds memory more loosely; kept for the case that the instruction limit is missed |
| A hash set beside each list | more code and memory for lists of at most some tens of members |
| Lower the depth bound | refuses correct scripts and does not bound the growth below it |

## Risks and Rollback
| Risk | Detection | Mitigation | Rollback |
|---|---|---|---|
| A message differs | T-02, T-03 | stop, show the owner | do not release |
| Ordinary scripts get slower | TEST-2026-0018 M3 | the cheaper variant, after asking | do not release |
| Conflict with 0.31.0 | merge | 0.31.0 takes this change before its tag | revert commit |

## Security Impact
Removes one way for an input to exhaust memory. No new input, file or network access.

## Operational Impact
Hosts rebuild their library. No setting.

## Compatibility Impact
Same API and ABI; see "Change of behaviour".

## Migration Requirements
None.

## Test and Validation Design
TEST-2026-0018.

## Documentation, Demo and Release Impact
CHANGELOG, whats-new, release document `rel-0.30.1-release-notes.md`, demo (one row per fault form), validation report.

## Requirements Alignment
| Requirement | Request | Goal | Use Cases | Changes | Files | Tests | Evidence |
|---|---|---|---|---|---|---|---|
| R1 | UQ-01 | G-01 | UC-01, UC-02 | C-01 | F-01, F-02 | T-01 | demo |
| R2 | UQ-01 | G-02 | UC-01 | C-01 | F-01 | T-02, T-03 | validation report |
| R3 | UQ-01 | G-02 | internal constraint | C-01 | F-01 | GATE-001 | validation report |
| R4 | UQ-01 | G-02 | UC-01, UC-02 | - | F-03, F-04, F-05 | - | release document |

## Plan Strategy and Estimated Work
One plan, PLAN-2026-0011.

## Open Questions
None for the engine. Cavi's own Go code on the newly accepted depths is measured in Cavi's round.

## Approval
Asked of the project owner on 2026-12-31: "Do you approve the exception for that one failing browser test, and tagging and pushing engine 0.30.1 once Cavi 0.23.12 passes its tests?" Answer: "ok". Before it they were shown PROP-2026-0010, PLAN-2026-0011 and the limits of TEST-2026-0018 at commit 92bb17d, with both changes of behaviour. The repair itself was approved earlier the same day (Cavi ADR-0103).

## Related Documents
PLAN-2026-0011, TEST-2026-0018, INC-2026-0010, INC-2026-0003.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
| 2 | 2026-12-31 | Claude (Sonnet 5.6) | Approved; approval recorded. No other change. |
