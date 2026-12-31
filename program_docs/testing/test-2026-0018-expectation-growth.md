---
document_id: TEST-2026-0018
title: "Test: memory and sameness with one member per expectation (0.30.1)"
document_type: test
status: active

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
  from: "0.30.0"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: Baseline, method, limits and, after the build, results for 0.30.1.

reason: QUAL-002: predeclared before implementation.

related_documents:
  - PROP-2026-0010
  - PLAN-2026-0011
  - INC-2026-0010

supersedes: null
superseded_by: null

tags:
  - test
  - memory
  - performance

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-07-01
---

# "Test: memory and sameness with one member per expectation (0.30.1)"

> **Status:** Active
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Purpose
Predeclare, before the code, how R1-R3 are judged. The limits below do not change after a measurement.

## Validated Requirements
| Plan Requirement | Description |
|---|---|
| PLAN-2026-0011 R1 | bounded memory on the measured forms |
| PLAN-2026-0011 R2 | same tree and diagnostics |
| PLAN-2026-0011 R3 | no public change |

## Preconditions
Old engine: commit `e9040d1`. New engine: commit B. Named by commit. cargo 1.99.1, go 1.24.1.

## Test Environment
macOS arm64, mains power, one heavy job at a time, 1-minute load under 12, load recorded.

## Test Data
- A small library written by the test (calls, operands, `!`, `#`, separator `,`). It reproduces the growth on `e9040d1`: a line with
  a missing comma, a missing operand or no closing bracket takes 28-29 MB at 10 levels, about 200 MB at 12 and passes 400 MB at 16;
  a correct line passes 400 MB at 32.
- Cavi's grammar `ambit.capy`, sha256 `1b14a062...`, with 16 line forms at 1 to 128 levels.
- All `.cavi` files of the Cavi repository and its application projects, each also damaged; the engine's samples and libraries;
  `c_header.capy`; fuzz scripts for expressions, blocks, brackets and libraries.

**Figures already known when the limits were set** (from a probe of C-01, not a released build): all forms at most 49 MB to 128
levels; 10 to 11 MB to 9 levels; 10,880 inputs all the same; instructions on the 10 largest ordinary files +0.69 % in all,
+1.93 % on the worst. The probe needed builds of its own (counting, repair, symbols), none of them a release input.

## Procedure
| ID | What | Command | Limit |
|---|---|---|---|
| T-01 / M1 | the new test: wrong forms at 4, 12 and 32 levels, a correct line at 22 and 32; a counting allocator of the test reads **live heap bytes** and stops the process at 300 MB | `cargo test --manifest-path rust/Cargo.toml --test expectation_growth` | under 20 MB of live heap bytes per case; 32 correct levels give `E0003`; **must fail on `e9040d1`** |
| M2 | the command line on every form of Cavi's grammar at 1 to 128 levels; the **footprint of the whole process**, read every 5 ms, stopped at 400 MB | `capy ast LIB SCRIPT --json` under the guard | under 64 MB |
| M3 | instructions retired on the 10 largest ordinary files, old and new alternated, 5 runs each, median | `/usr/bin/time -l capy ast LIB SCRIPT --json` | at most +1.0 % in all and +3 % on any file |
| T-02 | tree and diagnostics, old against new, byte for byte, command line | `capy ast LIB SCRIPT --json --with-expr` on all test data | 0 differences wherever old finishes |
| T-03 | the same through the C interface Cavi calls: message, labels, context, code, position | a comparison driver over `[profile.ffi]` builds | 0 differences |
| T-04 | gates | GATE-001; `capy check` for every `samples/*/lib.capy`; golden test; `./rust/devtools/wasm_check.sh` on old and new | all pass; wasm: the same single failure on both (EXC-001) |

The 20 MB and 64 MB are two different quantities: live heap bytes inside one test process, against the footprint of the whole
command. M1 is the regression test; M2 is the claim to users.

An input that `e9040d1` cannot finish under the guard is recorded as **not compared**, never as same.

**Cavi's own limits** apply on top, against Cavi 0.23.11, measured in Cavi's round on the archive of the release path: ordinary
programs instructions at most 1.01 and peak memory at most 1.05; the five-row runs at most 0.65, 0.50, 0.70, 0.82, 0.92 with peak
memory at most 1.10; `cavi run`, scripts and building at most 1.05; the circle fix's limits (Cavi ADR-0099 D2, ADR-0101 D2, all
kept by ADR-0102 D2). The engine limits here are an early check and replace none of them. Cavi's comparisons on the final binary:
`compare_programs.py` (`typecheck`, `expand`, `build --emit-c`, byte for byte, plus `cavi ast`), the small programs run again,
and the speed rows (`cavi-run-speed`, `cavi-script-speed`, `cavi-build-speed`, `cavi-parse-speed`).

## Expected Results
Every limit met. A miss stops the release and goes to the owner.

## Actual Results
Not run yet.

## Result
Not run yet.

## Evidence
To be added.

## Evidence Sources
To be added: commands, result files, hashes of both engines' binaries and of the archive.

## Executed By
-

## Executed At
-

## Defects Raised
INC-2026-0010.

## Related Documents
PROP-2026-0010, PLAN-2026-0011, INC-2026-0010.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
