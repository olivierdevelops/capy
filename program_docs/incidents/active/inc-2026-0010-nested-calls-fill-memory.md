---
document_id: INC-2026-0010
title: "Incident: reading nested calls fills the memory"
document_type: incident
status: mitigated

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

severity: high
start_time: 2026-12-31T00:00:00+08:00
end_time: null
root_cause_status: identified

affected_versions:
  from: "0.30.0"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: The growth of the expectation lists on nested input.

reason: DOCUMENTATION.md section 25.

related_documents:
  - PROP-2026-0010
  - PLAN-2026-0011
  - TEST-2026-0018

supersedes: null
superseded_by: null

tags:
  - incident
  - memory

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-07-01
---

# "Incident: reading nested calls fills the memory"

> **Status:** Mitigated
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Incident Summary
A script with calls inside calls takes all memory of the process that reads it.

## Severity
High: the host is killed, with no error.

## Status
Mitigated: repaired in commit `efaa683` (0.30.1), not released yet.

## Discovery Context
Found by the downstream Cavi compiler (its deviation DEV-300).

## Start Time
Not searched for. Present in 0.30.0 (`e9040d1`).

## End Time
Open.

## Affected Systems
Every host of `capy-core`.

## Affected Versions
0.30.0; earlier releases not tried.

## Affected Components
`capy-core` (`rust/src/orchestrator/features/make_parser.rs`).

## Customer Impact
A compile can take gigabytes and take down the machine; one run reached 40 GB. No wrong result is known.

## Detection
Memory watch during tests of the downstream compiler.

## Reproduction Steps
With a library in which a call takes comma-separated operands, read one line `f(f(f(...a b...)))` with a missing comma in the
innermost call, under a memory guard. Cavi's grammar: 5 levels pass 400 MB. A correct line passes it at about 24 levels.

## Timeline
2026-12-31: reported; cause shown by counting; repair tried as a probe.

## Logs and Evidence
| Levels, missing comma | Longest list | Different members | Footprint |
|---|---|---|---|
| 1 | 1,990 | 20 | 11 MB |
| 2 | 13,892 | 21 | 14 MB |
| 3 | 97,084 | 21 | 65 MB |
| 4 | 679,268 | 21 | 387 MB |

A memory listing of a stopped run showed mostly small blocks: copies of the texts inside list members.

## Source Files
`make_parser.rs`: `note_lazy`, `replay`, `Recording::take`, `LazyExp`, `expected_set`.

## Root Cause
At the furthest position, expectations are appended without a look at what the list holds; the memo keeps a copy and appends the
whole copy again on each reuse. The list grows about 7 times per level.

## Contributing Factors
The depth bound (64) is far above the depth at which memory ends. No test measures memory.

## Resolution
A list takes only what it does not hold (commit `efaa683`).

## Verifying Tests
TEST-2026-0018 T-01, M2.

## Corrective Actions
PLAN-2026-0011.

## Preventive Actions
A memory limit in a test (`expectation_growth.rs`).

## Owners
Capy Engine.

## Remaining Risks
Other forms of input have not been measured. Downstream code on newly accepted depths is not measured here.

## Lessons Learned
A depth bound alone does not give ARCH-003.

## Related Documents
PROP-2026-0010, PLAN-2026-0011, TEST-2026-0018.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
| 2 | 2026-12-31 | Claude (Sonnet 5.6) | Mitigated by efaa683. |
