---
document_id: IDX-2026-0001
title: Document Index
document_type: reference
status: active

created_date: 2026-09-16
last_updated: 2026-11-29
document_revision: 15

authors:
  - Olivier

owner: Engineering Documentation Team
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - docs

affected_versions: not-applicable

applicable_environments:
  - development

audience:
  - engineers
  - release-managers

scope: Lookup of every document by ID, type, status, component and owner.

reason: DOCUMENTATION.md section 17 requires generated indexes allowing lookup by type, component, version, date, owner and lifecycle status.

related_documents:
  - REF-2026-0001

supersedes: null
superseded_by: null

tags:
  - index
  - governance

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-03-16
---

# Document Index

> **Status:** Active
> **Created:** 2026-09-16
> **Last Updated:** 2026-10-08
> **Owner:** Engineering Documentation Team

Lookup by ID, type, status, component and owner, per `DOCUMENTATION.md` §17.

## All documents

| ID | Title | Type | Status | Components | Owner | Last Updated | Path |
|---|---|---|---|---|---|---|---|
| REF-2026-0001 | Documentation, Traceability and Release Standard | reference | active | docs | Engineering Documentation Team | 2026-09-16 | [`DOCUMENTATION.md`](../../DOCUMENTATION.md) |
| PLAN-2026-0001 | Implementation Plan — Recursion Guard, Source Spans and Comment Retention | plan | completed | capy-core, capy-cli, docs | Capy Engine | 2026-09-16 | [`plans/plan-2026-0001-recursion-guard-spans-comment-retention.md`](../plans/plan-2026-0001-recursion-guard-spans-comment-retention.md) |
| PROP-2026-0001 | Parser Foundations — Spans, Error Recovery, Structured AST Output and Expression Trees | proposal | implemented | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-09-16 | [`proposals/prop-2026-0001-parser-foundations.md`](../proposals/prop-2026-0001-parser-foundations.md) |

| PROP-2026-0002 | Public Documentation and Samples for the 0.22.0 Parser Surface | proposal | implemented | docs, samples, capy-cli | Capy Engine | 2026-09-16 | [`proposals/prop-2026-0002-public-docs-and-samples-0.22.0.md`](../proposals/prop-2026-0002-public-docs-and-samples-0.22.0.md) |
| PROP-2026-0003 | Expression Trees Over JSON, and the Parenthesis Round-Trip Fix | proposal | draft | capy-core, docs | Capy Engine | 2026-09-17 | [`proposals/prop-2026-0003-expression-trees-and-round-trip.md`](../proposals/prop-2026-0003-expression-trees-and-round-trip.md) |
| PROP-2026-0004 | Ordered Alternation for Nonterminals | proposal | implemented | capy-core, docs, samples | Capy Engine | 2026-10-07 | [`proposals/prop-2026-0004-nonterminal-alternation.md`](../proposals/prop-2026-0004-nonterminal-alternation.md) |
| ADR-0001 | Approve PROP-2026-0001 and its Frozen Contracts | decision | approved | capy-core | PLAN-2026-0007, INC-2026-0004, Capy Engine | 2026-09-16 | [`decisions/adr-0001-approve-parser-foundations.md`](../decisions/adr-0001-approve-parser-foundations.md) |
| TEST-2026-0001 | Test — AST Source Spans | test | completed | capy-core | Capy Engine | 2026-09-16 | [`testing/test-2026-0001-ast-spans.md`](../testing/test-2026-0001-ast-spans.md) |
| TEST-2026-0002 | Test — Left-Recursion Guard and Parse Depth Bound | test | completed | capy-core | Capy Engine | 2026-09-16 | [`testing/test-2026-0002-recursion-guard.md`](../testing/test-2026-0002-recursion-guard.md) |
| TEST-2026-0003 | Test — No Behaviour Change, and Comment Retention | test | completed | capy-core, capy-cli, capy-wasm-abi | Capy Engine | 2026-09-16 | [`testing/test-2026-0003-no-behaviour-change.md`](../testing/test-2026-0003-no-behaviour-change.md) |
| TEST-2026-0004 | Test — Measured Results for the 0.21.0 Parser Changes | test | completed | capy-core, capy-wasm-abi | Capy Engine | 2026-09-16 | [`testing/test-2026-0004-measured-results.md`](../testing/test-2026-0004-measured-results.md) |
| RPT-2026-0001 | Validation of PLAN-2026-0001 | report | completed | capy-core, capy-cli | Capy Engine | 2026-09-16 | [`reports/rpt-2026-0001-plan-2026-0001-validation.md`](../reports/rpt-2026-0001-plan-2026-0001-validation.md) |
| DEMO-2026-0001 | Release Verification Guide — 0.21.0 | demo | active | capy-core, capy-cli | Capy Engine | 2026-09-16 | [`demos/demo-2026-0001-release-verification-0.21.0.md`](../demos/demo-2026-0001-release-verification-0.21.0.md) |
| MAN-2026-0001 | Manual — Source Positions, Comments and Recursion Limits | manual | active | capy-core | Capy Engine | 2026-09-16 | [`manuals/man-2026-0001-spans-comments-recursion.md`](../manuals/man-2026-0001-spans-comments-recursion.md) |
| SYS-2026-0001 | System — Lexer and Parser Pipeline as Implemented | system | active | capy-core | Capy Engine | 2026-09-16 | [`system/sys-2026-0001-parser-pipeline.md`](../system/sys-2026-0001-parser-pipeline.md) |
| ARCH-2026-0001 | Architecture — AST Node Shape and the Trivia Boundary | architecture | active | capy-core | Capy Engine | 2026-09-16 | [`architecture/components/arch-2026-0001-ast-node-shape.md`](../architecture/components/arch-2026-0001-ast-node-shape.md) |
| REL-0.21.0 | Release 0.21.0 — Parser Foundations | release | completed | capy-core, capy-cli | Release Management | 2026-09-16 | [`releases/rel-0.21.0-release-notes.md`](../releases/rel-0.21.0-release-notes.md) |

| PLAN-2026-0002 | Implementation Plan — Diagnostics, Error Recovery, AST Output and Operator Precedence | plan | completed | capy-core, capy-cli, docs | Capy Engine | 2026-09-16 | [`plans/plan-2026-0002-diagnostics-recovery-ast-output-precedence.md`](../plans/plan-2026-0002-diagnostics-recovery-ast-output-precedence.md) |
| TEST-2026-0005 | Test — Diagnostics and Error Recovery | test | completed | capy-core | Capy Engine | 2026-09-16 | [`testing/test-2026-0005-diagnostics-and-recovery.md`](../testing/test-2026-0005-diagnostics-and-recovery.md) |
| TEST-2026-0006 | Test — Operator Precedence and Expression Round-Trip | test | completed | capy-core | Capy Engine | 2026-09-16 | [`testing/test-2026-0006-precedence-and-round-trip.md`](../testing/test-2026-0006-precedence-and-round-trip.md) |
| TEST-2026-0007 | Test — AST Output Surface | test | completed | capy-core, capy-cli | Capy Engine | 2026-09-16 | [`testing/test-2026-0007-ast-output.md`](../testing/test-2026-0007-ast-output.md) |
| TEST-2026-0008 | Test — Measured Results for 0.22.0 | test | completed | capy-core, capy-wasm-abi | Capy Engine | 2026-09-16 | [`testing/test-2026-0008-measured-results-0.22.0.md`](../testing/test-2026-0008-measured-results-0.22.0.md) |
| RPT-2026-0002 | Validation of PLAN-2026-0002 | report | completed | capy-core, capy-cli | Capy Engine | 2026-09-16 | [`reports/rpt-2026-0002-plan-2026-0002-validation.md`](../reports/rpt-2026-0002-plan-2026-0002-validation.md) |
| DEMO-2026-0002 | Release Verification Guide — 0.22.0 | demo | active | capy-core, capy-cli | Capy Engine | 2026-09-16 | [`demos/demo-2026-0002-release-verification-0.22.0.md`](../demos/demo-2026-0002-release-verification-0.22.0.md) |
| REL-0.22.0 | Release 0.22.0 — Diagnostics, Recovery, AST Output and Precedence | release | completed | capy-core, capy-cli | Release Management | 2026-09-16 | [`releases/rel-0.22.0-release-notes.md`](../releases/rel-0.22.0-release-notes.md) |

| ADR-0003 | Approve PROP-2026-0004 — Ordered Alternation for Nonterminals | decision | approved | capy-core, docs, samples | Capy Engine | 2026-10-07 | [`decisions/adr-0003-approve-nonterminal-alternation.md`](../decisions/adr-0003-approve-nonterminal-alternation.md) |
| PLAN-2026-0003 | Implementation Plan — Ordered Alternation for Nonterminals (0.23.0) | plan | completed | capy-core, docs, samples | Capy Engine | 2026-10-07 | [`plans/plan-2026-0003-nonterminal-alternation.md`](../plans/plan-2026-0003-nonterminal-alternation.md) |
| TEST-2026-0009 | Test — Ordered Alternation in a Capture Type | test | completed | capy-core, samples, docs | Capy Engine | 2026-10-07 | [`testing/test-2026-0009-ordered-alternation.md`](../testing/test-2026-0009-ordered-alternation.md) |
| TEST-2026-0010 | Test — Measured Results for 0.23.0 | test | completed | capy-core, capy-wasm-abi | Capy Engine | 2026-10-07 | [`testing/test-2026-0010-measured-results-0.23.0.md`](../testing/test-2026-0010-measured-results-0.23.0.md) |
| TEST-2026-0011 | Test — Carried Docs and Samples Verification (PROP-2026-0002 R1 to R19) | test | completed | docs, samples, capy-core, playground | Capy Engine | 2026-10-07 | [`testing/test-2026-0011-carried-docs-and-samples-verification.md`](../testing/test-2026-0011-carried-docs-and-samples-verification.md) |
| RPT-2026-0003 | Validation of PLAN-2026-0003 — Ordered Alternation for Nonterminals (0.23.0) | report | completed | capy-core, docs, samples | Capy Engine | 2026-10-07 | [`reports/rpt-2026-0003-plan-2026-0003-validation.md`](../reports/rpt-2026-0003-plan-2026-0003-validation.md) |
| DEMO-2026-0003 | Release Verification Guide — 0.23.0 | demo | active | capy-core, capy-cli, docs, samples | Capy Engine | 2026-10-07 | [`demos/demo-2026-0003-release-verification-0.23.0.md`](../demos/demo-2026-0003-release-verification-0.23.0.md) |
| MAN-2026-0002 | Manual — Ordered Choice in a Capture Type | manual | active | capy-core, capy-cli | Capy Engine | 2026-10-07 | [`manuals/man-2026-0002-ordered-choice.md`](../manuals/man-2026-0002-ordered-choice.md) |
| INC-2026-0001 | Incident — `capy docs` Printed Unescaped Pipes in a Markdown Table Cell | incident | resolved | capy-core | Capy Engine | 2026-10-07 | [`incidents/resolved/inc-2026-0001-docs-table-unescaped-pipe.md`](../incidents/resolved/inc-2026-0001-docs-table-unescaped-pipe.md) |
| TRBL-2026-0001 | Troubleshooting — A Stale `capy` on PATH Rejects Shipped Samples | troubleshooting | active | capy-cli | Capy Engine | 2026-10-07 | [`troubleshooting/platform/trbl-2026-0001-stale-capy-on-path.md`](../troubleshooting/platform/trbl-2026-0001-stale-capy-on-path.md) |
| REL-0.23.0 | Release 0.23.0 — Ordered Choice for Grammars | release | completed | capy-core, capy-cli, docs, samples | Release Management | 2026-10-07 | [`releases/rel-0.23.0-release-notes.md`](../releases/rel-0.23.0-release-notes.md) |
| PROP-2026-0005 | Ordered-Choice Follow-Ups — Name the Nesting Bound, Expose `alts` to the Browser, Identify the Build | proposal | implemented | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`proposals/prop-2026-0005-ordered-choice-follow-ups.md`](../proposals/prop-2026-0005-ordered-choice-follow-ups.md) |
| PROP-2026-0006 | Scaling and Incremental Parsing — Remove the Quadratic State Cost, Establish a Scaling Baseline, Decide on Incremental Reparse | proposal | draft | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`proposals/prop-2026-0006-scaling-and-incremental-parsing.md`](../proposals/prop-2026-0006-scaling-and-incremental-parsing.md) |
| PROP-2026-0007 | Parser and Pipeline Speed Experiments — Measure Candidate Speed-Ups and Three Architectures Before Building Any of Them | proposal | draft | capy-core, capy-wasm-abi, docs | Capy Engine | 2026-10-08 | [`proposals/prop-2026-0007-parser-and-pipeline-speed-experiments.md`](../proposals/prop-2026-0007-parser-and-pipeline-speed-experiments.md) |
| TEST-2026-0014 | Test — Parser and Pipeline Speed Experiments (PROP-2026-0007) | test | completed | capy-core, capy-wasm-abi | Capy Engine | 2026-10-08 | [`testing/test-2026-0014-parser-speed-experiments.md`](../testing/test-2026-0014-parser-speed-experiments.md) |
| PROP-2026-0008 | A C ABI for Capy — a `capy-ffi` Crate That Exposes Handles, the Parse Tree, Expressions and Diagnostics | proposal | implemented | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`proposals/prop-2026-0008-c-abi-for-capy-capy-ffi.md`](../proposals/prop-2026-0008-c-abi-for-capy-capy-ffi.md) |
| ADR-0005 | Approve PROP-2026-0008 — A C ABI for Capy | decision | approved | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`decisions/adr-0005-approve-c-abi-for-capy.md`](../decisions/adr-0005-approve-c-abi-for-capy.md) |
| PLAN-2026-0006 | Implementation Plan — Statement continuation after a delimiter block close (0.27.0) | plan | completed | capy-core, docs | Capy Engine | 2026-11-16 | [`plans/plan-2026-0006-block-close-continuation.md`](../plans/plan-2026-0006-block-close-continuation.md) |
| PLAN-2026-0005 | Implementation Plan — A C ABI for Capy (0.26.0) | plan | completed | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`plans/plan-2026-0005-c-abi-for-capy.md`](../plans/plan-2026-0005-c-abi-for-capy.md) |
| INC-2026-0002 | Incident — Deeply Nested Expressions Overflow the Stack | incident | resolved | capy-core | Capy Engine | 2026-10-13 | [`incidents/resolved/inc-2026-0002-deep-expression-nesting-overflows-the-stack.md`](../incidents/resolved/inc-2026-0002-deep-expression-nesting-overflows-the-stack.md) |
| INC-2026-0003 | Incident — wasm_check.sh Fails on parse-recovery/broken.capy (Pre-Existing) | incident | active | capy-wasm-abi | Capy Engine | 2026-10-13 | [`incidents/active/inc-2026-0003-wasm-check-parse-recovery-mismatch.md`](../incidents/active/inc-2026-0003-wasm-check-parse-recovery-mismatch.md) |
| TEST-2026-0015 | Test — C ABI, Expression JSON and Nesting Bound, with Measured Results (0.26.0) | test | completed | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`testing/test-2026-0015-c-abi-measured-results-0.26.0.md`](../testing/test-2026-0015-c-abi-measured-results-0.26.0.md) |
| RPT-2026-0005 | Validation of PLAN-2026-0005 — A C ABI for Capy (0.26.0) | report | completed | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`reports/rpt-2026-0005-plan-2026-0005-validation.md`](../reports/rpt-2026-0005-plan-2026-0005-validation.md) |
| DEMO-2026-0005 | Release Verification Guide — 0.26.0 | demo | active | capy-ffi, capy-core, capy-cli, docs | Capy Engine | 2026-10-13 | [`demos/demo-2026-0005-release-verification-0.26.0.md`](../demos/demo-2026-0005-release-verification-0.26.0.md) |
| MAN-2026-0003 | Manual — Calling Capy from C | manual | active | capy-ffi, capy-cli, docs | Capy Engine | 2026-10-13 | [`manuals/man-2026-0003-calling-capy-from-c.md`](../manuals/man-2026-0003-calling-capy-from-c.md) |
| ARCH-2026-0002 | Architecture — The C ABI: Handles, Ids and Borrowed Strings | architecture | active | capy-ffi, capy-core | Capy Engine | 2026-10-13 | [`architecture/components/arch-2026-0002-c-abi-handles-ids-and-borrowed-strings.md`](../architecture/components/arch-2026-0002-c-abi-handles-ids-and-borrowed-strings.md) |
| PLAN-2026-0007 | Implementation Plan — A backtick in a comment or string no longer opens a literal (0.27.1) | plan | completed | capy-core, docs | Capy Engine | 2026-11-17 | [`plans/plan-2026-0007-backtick-in-comment-or-string.md`](../plans/plan-2026-0007-backtick-in-comment-or-string.md) |
| INC-2026-0004 | Incident — A Backtick in a Comment Drops the Rest of the File | incident | resolved | capy-core | Capy Engine | 2026-11-17 | [`incidents/resolved/inc-2026-0004-backtick-in-a-comment-drops-the-rest-of-the-file.md`](../incidents/resolved/inc-2026-0004-backtick-in-a-comment-drops-the-rest-of-the-file.md) |
| PLAN-2026-0008 | Implementation Plan — An E0001 names the token that did not fit, a lexer refusal has a position, one broken construct gives one message | plan | approved | capy-core, docs | Capy Engine | 2026-12-10 | [`plans/plan-2026-0008-e0001-names-the-token-lexer-refusal-placed-one-message.md`](../plans/plan-2026-0008-e0001-names-the-token-lexer-refusal-placed-one-message.md) |
| INC-2026-0005 | Incident — A Statement That Goes On After a Complete Shape Names an Earlier Token | incident | mitigated | capy-core | Capy Engine | 2026-11-29 | [`incidents/active/inc-2026-0005-end-of-statement-rejection-not-recorded-as-furthest.md`](../incidents/active/inc-2026-0005-end-of-statement-rejection-not-recorded-as-furthest.md) |
| REL-0.30.0 | Release 0.30.0 — a number literal may have an exponent (ADR-0048 of capylar-go) | release | completed | capy-core, docs | Release Management | 2026-12-20 | [`releases/rel-0.30.0-release-notes.md`](../releases/rel-0.30.0-release-notes.md) |
| REL-0.29.0 | Release 0.29.0 — the parser remembers what each shape matched (packrat memo) | release | completed | capy-core, docs | Release Management | 2026-12-15 | [`releases/rel-0.29.0-release-notes.md`](../releases/rel-0.29.0-release-notes.md) |
| REL-0.28.0 | Release 0.28.0 — an E0001 names the token that did not fit, a lexer refusal has a position | release | completed | capy-core, docs | Release Management | 2026-12-10 | [`releases/rel-0.28.0-release-notes.md`](../releases/rel-0.28.0-release-notes.md) |
| REL-0.27.1 | Release 0.27.1 — a backtick in a comment or string is text | release | completed | capy-core, docs | Release Management | 2026-11-17 | [`releases/rel-0.27.1-release-notes.md`](../releases/rel-0.27.1-release-notes.md) |
| REL-0.27.0 | Release 0.27.0 — } else { on one line | release | completed | capy-core, docs | Release Management | 2026-11-16 | [`releases/rel-0.27.0-release-notes.md`](../releases/rel-0.27.0-release-notes.md) |
| REL-0.26.0 | Release 0.26.0 — Capy from C | release | completed | capy-ffi, capy-core, capy-cli, docs | Release Management | 2026-10-13 | [`releases/rel-0.26.0-release-notes.md`](../releases/rel-0.26.0-release-notes.md) |
| ADR-0004 | Approve PROP-2026-0005 — Ordered-Choice Follow-Ups | decision | approved | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`decisions/adr-0004-approve-ordered-choice-follow-ups.md`](../decisions/adr-0004-approve-ordered-choice-follow-ups.md) |
| PLAN-2026-0004 | Implementation Plan — Ordered-Choice Follow-Ups (0.24.0) | plan | completed | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`plans/plan-2026-0004-ordered-choice-follow-ups.md`](../plans/plan-2026-0004-ordered-choice-follow-ups.md) |
| TEST-2026-0012 | Test — Nesting Bound, Browser alts and Build Identity | test | completed | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`testing/test-2026-0012-nesting-bound-wasm-alts-version.md`](../testing/test-2026-0012-nesting-bound-wasm-alts-version.md) |
| TEST-2026-0013 | Test — Measured Results for 0.24.0 | test | completed | capy-core, capy-wasm-abi | Capy Engine | 2026-10-07 | [`testing/test-2026-0013-measured-results-0.24.0.md`](../testing/test-2026-0013-measured-results-0.24.0.md) |
| RPT-2026-0004 | Validation of PLAN-2026-0004 — Ordered-Choice Follow-Ups (0.24.0) | report | completed | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`reports/rpt-2026-0004-plan-2026-0004-validation.md`](../reports/rpt-2026-0004-plan-2026-0004-validation.md) |
| DEMO-2026-0004 | Release Verification Guide — 0.24.0 | demo | active | capy-core, capy-cli, capy-wasm-abi, docs | Capy Engine | 2026-10-07 | [`demos/demo-2026-0004-release-verification-0.24.0.md`](../demos/demo-2026-0004-release-verification-0.24.0.md) |
| REL-0.24.0 | Release 0.24.0 — The Nesting Bound Has a Name | release | completed | capy-core, capy-cli, capy-wasm-abi, docs | Release Management | 2026-10-07 | [`releases/rel-0.24.0-release-notes.md`](../releases/rel-0.24.0-release-notes.md) |
| STD-2026-0000 | Project Standards Index | standard | active | All | Capy Engine | 2026-09-16 | [`standards/index.md`](../standards/index.md) |
| STD-2026-0001 | Project Goals | standard | active | All | Capy Engine | 2026-09-16 | [`standards/project-goals.md`](../standards/project-goals.md) |
| STD-2026-0002 | Engineering Philosophy | standard | active | All | Capy Engine | 2026-09-16 | [`standards/engineering-philosophy.md`](../standards/engineering-philosophy.md) |
| STD-2026-0003 | Codebase Rules | standard | active | All | Capy Engine | 2026-09-16 | [`standards/codebase-rules.md`](../standards/codebase-rules.md) |
| STD-2026-0004 | Architecture Rules | standard | active | All | Capy Engine | 2026-09-16 | [`standards/architecture-rules.md`](../standards/architecture-rules.md) |
| STD-2026-0005 | Quality Expectations and Validation Gates | standard | active | All | Capy Engine | 2026-09-16 | [`standards/quality-expectations.md`](../standards/quality-expectations.md) |
| STD-2026-0006 | Approved Exceptions | standard | active | All | Capy Engine | 2026-09-16 | [`standards/exceptions.md`](../standards/exceptions.md) |
| ADR-0002 | Consolidate PLAN-B through PLAN-E into One Plan and One Release | decision | approved | capy-core | Capy Engine | 2026-09-16 | [`decisions/adr-0002-consolidate-plans-b-to-e.md`](../decisions/adr-0002-consolidate-plans-b-to-e.md) |
| PROP-2026-0010 | A list of expectations holds each member once | proposal | approved | capy-core | Capy Engine | 2026-12-31 | [`proposals/prop-2026-0010-each-expectation-once.md`](../proposals/prop-2026-0010-each-expectation-once.md) |
| PLAN-2026-0011 | Implementation Plan — each expectation once (0.30.1) | plan | approved | capy-core | Capy Engine | 2026-12-31 | [`plans/plan-2026-0011-each-expectation-once.md`](../plans/plan-2026-0011-each-expectation-once.md) |
| TEST-2026-0018 | Test — memory and sameness with one member per expectation | test | completed | capy-core | Capy Engine | 2026-12-31 | [`testing/test-2026-0018-expectation-growth.md`](../testing/test-2026-0018-expectation-growth.md) |
| INC-2026-0010 | Incident — reading nested calls fills the memory | incident | mitigated | capy-core | Capy Engine | 2026-12-31 | [`incidents/active/inc-2026-0010-nested-calls-fill-memory.md`](../incidents/active/inc-2026-0010-nested-calls-fill-memory.md) |
| RPT-2026-0007 | Validation of PLAN-2026-0011 | report | under-review | capy-core | Capy Engine | 2026-12-31 | [`reports/rpt-2026-0007-plan-2026-0011-validation.md`](../reports/rpt-2026-0007-plan-2026-0011-validation.md) |
| DEMO-2026-0007 | Release verification 0.30.1 | demo | active | capy-core | Capy Engine | 2026-12-31 | [`demos/demo-2026-0007-release-verification-0.30.1.md`](../demos/demo-2026-0007-release-verification-0.30.1.md) |
| REL-0.30.1 | Release 0.30.1 — reading nested calls no longer fills the memory | release | under-review | capy-core | Capy Engine | 2026-12-31 | [`releases/rel-0.30.1-release-notes.md`](../releases/rel-0.30.1-release-notes.md) |

## By status

| Status | Documents |
|---|---|
| active | REF-2026-0001, STD-2026-0000…0006, DEMO-2026-0001…0005, MAN-2026-0001…0003, SYS-2026-0001, ARCH-2026-0001, ARCH-2026-0002, TRBL-2026-0001, INC-2026-0003, DEMO-2026-0007 |
| draft | PROP-2026-0003, PROP-2026-0006, PROP-2026-0007 |
| mitigated | INC-2026-0005, INC-2026-0010 |
| approved | ADR-0001, ADR-0002, ADR-0003, ADR-0004, ADR-0005, PLAN-2026-0008, PROP-2026-0010, PLAN-2026-0011 |
| completed | TEST-2026-0001…0015, RPT-2026-0001…0005, PLAN-2026-0001…0007, REL-0.21.0, REL-0.22.0, REL-0.23.0, REL-0.24.0, REL-0.26.0, REL-0.27.0, REL-0.27.1, REL-0.28.0, REL-0.29.0, REL-0.30.0, TEST-2026-0018 |
| implemented | PROP-2026-0001, PROP-2026-0002, PROP-2026-0004, PROP-2026-0005, PROP-2026-0008 |
| resolved | INC-2026-0001, INC-2026-0002, INC-2026-0004 |
| under-review | RPT-2026-0007, REL-0.30.1 |

## By component

| Component | Documents |
|---|---|
| capy-core | REL-0.30.1, RPT-2026-0007, DEMO-2026-0007, PROP-2026-0010, PLAN-2026-0011, TEST-2026-0018, INC-2026-0010, PLAN-2026-0008, INC-2026-0005, PROP-2026-0001, PROP-2026-0003, PROP-2026-0004, INC-2026-0001, REL-0.23.0, PLAN-2026-0001, PLAN-2026-0003, PLAN-2026-0004, PROP-2026-0005, ADR-0004, TEST-2026-0012, TEST-2026-0013, RPT-2026-0004, DEMO-2026-0004, ADR-0003, TEST-2026-0009…0011, RPT-2026-0003, DEMO-2026-0003, MAN-2026-0002, PROP-2026-0007, PROP-2026-0008, PLAN-2026-0005, ADR-0005, INC-2026-0002, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, ARCH-2026-0002, PLAN-2026-0005, ADR-0005, INC-2026-0002, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, ARCH-2026-0002 |
| capy-cli | PROP-2026-0001, PROP-2026-0002, PLAN-2026-0001, PROP-2026-0008, PLAN-2026-0005, ADR-0005, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, MAN-2026-0003 |
| capy-ffi | PROP-2026-0008, ADR-0005, PLAN-2026-0005, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, MAN-2026-0003, ARCH-2026-0002 |
| capy-wasm-abi | PROP-2026-0001, PROP-2026-0007, INC-2026-0003 |
| docs | PLAN-2026-0008, REF-2026-0001, PROP-2026-0001, PROP-2026-0002, PROP-2026-0003, PROP-2026-0004, PLAN-2026-0001, PLAN-2026-0003, ADR-0003, PROP-2026-0007, PROP-2026-0008, PLAN-2026-0005, ADR-0005, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, MAN-2026-0003 |

## Next available IDs

| Prefix | Next |
|---|---|
| `PROP` | PROP-2026-0011 |
| `STD` | STD-2026-0007 |
| `PLAN` | PLAN-2026-0012 |
| `TEST` | TEST-2026-0019 |
| `DEMO` | DEMO-2026-0008 |
| `MAN` | MAN-2026-0004 |
| `SYS` | SYS-2026-0002 |
| `ARCH` | ARCH-2026-0003 |
| `ADR` | ADR-0006 |
| `INC` | INC-2026-0011 |
| `TRBL` | TRBL-2026-0002 |
| `RPT` | RPT-2026-0008 |

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-09-16 | Olivier | Initial index |
| 2 | 2026-10-07 | Olivier | Added the 0.23.0 documents (ADR-0003, PLAN-2026-0003, TEST-2026-0009…0011, RPT-2026-0003, DEMO-2026-0003, MAN-2026-0002); PROP-2026-0002 and PROP-2026-0004 now `implemented`; next-ID table advanced |
| 3 | 2026-10-07 | Olivier | Added REL-0.23.0, INC-2026-0001, TRBL-2026-0001 |
| 4 | 2026-10-07 | Olivier | Added the 0.24.0 documents (PROP-2026-0005, ADR-0004, PLAN-2026-0004, TEST-2026-0012/0013, RPT-2026-0004, DEMO-2026-0004); PROP-2026-0005 `implemented`; next-ID table advanced |
| 5 | 2026-10-07 | Olivier | Added REL-0.24.0 |
| 6 | 2026-10-07 | Olivier | Added draft PROP-2026-0006 |
| 7 | 2026-10-08 | Olivier | Added draft PROP-2026-0007; next `PROP` advanced to 0008 |
| 8 | 2026-10-08 | Olivier | PROP-2026-0007 revised to revision 2 (title updated: three architectures added) |
| 9 | 2026-10-08 | Olivier | PROP-2026-0007 revised to revision 3 (ordering, exclusion proof, prefix handoff, AST compatibility, adoption rule) |
| 10 | 2026-10-08 | Olivier | Added TEST-2026-0014 (PROP-2026-0007 experiment results); next `TEST` advanced to 0015 |
| 11 | 2026-10-13 | Olivier, Claude | Added draft PROP-2026-0008 (C ABI for Capy); next `PROP` advanced to 0009 |
| 12 | 2026-10-13 | Olivier, Claude | Added the 0.26.0 documents (ADR-0005, PLAN-2026-0005, INC-2026-0002/0003, TEST-2026-0015, RPT-2026-0005, DEMO-2026-0005, MAN-2026-0003, ARCH-2026-0002); PROP-2026-0008 implemented; next IDs advanced |
| 13 | 2026-11-17 | Olivier, Claude | Added PLAN-2026-0007, INC-2026-0004 (0.27.1); next IDs advanced |
| 14 | 2026-11-17 | Olivier, Claude | Added REL-0.27.1 |
| 15 | 2026-11-29 | Olivier, Claude | Added draft PLAN-2026-0008 and INC-2026-0005 (mitigated, fixed on branch capyler-g01b); next `PLAN` advanced to 0009, `INC` to 0006 |
| 16 | 2026-12-10 | Olivier, Claude | PLAN-2026-0008 approved; added REL-0.28.0 |
| 17 | 2026-12-15 | Olivier, Claude | Added REL-0.29.0 |
| 18 | 2026-12-20 | Olivier, Claude | Added REL-0.30.0 |
| 19 | 2026-12-31 | Claude | Added PROP-2026-0010, PLAN-2026-0011, TEST-2026-0018, INC-2026-0010 (numbers taken on other branches skipped) |
| 20 | 2026-12-31 | Claude | PROP-2026-0010 and PLAN-2026-0011 approved; EXC-001 |
| 21 | 2026-12-31 | Claude | Added RPT-2026-0007, DEMO-2026-0007, REL-0.30.1 |
