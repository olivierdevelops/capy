---
document_id: INC-2026-0005
title: Incident — A Statement That Goes On After a Complete Shape Names an Earlier Token
document_type: incident
status: mitigated

created_date: 2026-11-29
last_updated: 2026-11-29
document_revision: 1

authors:
  - Olivier
  - Claude (Opus 5.5)

owner: Capy Engine
reviewers:
  - Capy Engine

systems:
  - Capy

components:
  - capy-core

severity: low
start_time: 2026-11-29T00:00:00+08:00
end_time: null
root_cause_status: identified

affected_versions:
  from: "0.22.0"
  to: "0.27.1"

applicable_environments:
  - development

audience:
  - engineers

scope: Records the defect in which the furthest-attempt record (PLAN-2026-0002 R14) missed the token where a complete shape should have ended, so a recovered E0001 named an earlier token, and its fix on branch capyler-g01b.

reason: DOCUMENTATION.md section 25 requires a defect found during implementation to be recorded. Found by the downstream Capyler compiler, stage g01c, while measuring the label of PLAN-2026-0008.

related_documents:
  - PLAN-2026-0008
  - PLAN-2026-0002

supersedes: null
superseded_by: null

tags:
  - incident
  - diagnostics
  - recovery
  - furthest-record

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-05-29
---

# Incident — A Statement That Goes On After a Complete Shape Names an Earlier Token

> **Status:** Mitigated (fixed on branch `capyler-g01b`, not yet merged or released; becomes Resolved at the release that ships 7b5feb9)
> **Created:** 2026-11-29
> **Last Updated:** 2026-11-29
> **Affected Versions:** 0.22.0 to 0.27.1 (the version that introduced R14 is taken from REL-0.22.0 and not bisected)
> **Owner:** Capy Engine
> **Affected Components:** capy-core

## Incident Summary

`PLAN-2026-0002` R14 says the parser "remembers the attempt that got furthest through the token stream and reports where
that one stopped" (`program_docs/plans/plan-2026-0002-diagnostics-recovery-ast-output-precedence.md:139`). The record is
written by `note_lazy` at each rejection site. The two rejections in `parse_stmt` that fire when a shape has matched
every element and the next token is not the end of the statement did not call it. The furthest record therefore stayed at
an earlier token, written by some other shape.

```text
   out[0] = lift(7) lift          inside a block, in capyler's grammar
                  ^ ^
        2:20 )    | 2:22 lift     what the statement parser stopped at
   reported: ")" at 2:20  (lit_method_call wanted "." after the 7)     <- not the token that did not fit
   expected: "lift" at 2:22  (assign_index_call matched through ")", then wanted the statement to end)
```

## Severity

Low. The diagnostic count, the primary span and the recovery were correct; only the token named (label 0 and the message
text) was earlier than the token that did not fit.

## Status

Mitigated: fixed by 7b5feb9 on branch `capyler-g01b`, with a test, not yet merged into `main` nor released. Moves to
`resolved` when the release that contains 7b5feb9 is made.

## Discovery Context

Found by the downstream Capyler compiler's stage g01c (its `docs/plans/notes/g01c-merge-notes.md`, section P3), while
it checked the token named by the new label (3bfbaa6) against the token a reader would name. Capyler's decision DD-158
(P3) said to find the cause first and fix it in the engine only if the furthest record missed the furthest token; DD-159
Q-G01c-2 (A) accepted that the named token is the engine's furthest token.

## Start Time

Present since R14 was implemented (0.22.0, `REL-0.22.0`). Not bisected.

## End Time

Open until released; the fix exists at 7b5feb9 (2026-11-29).

## Affected Systems

Every recovering parse (`Library::parse`, the C ABI's parse and diagnostics functions, the wasm module) where a shape
matches completely and the statement continues. `Library::run` stops at the first error and is not affected (its text
is the same).

## Affected Versions

0.22.0 to 0.27.1.

## Affected Components

`capy-core` (`rust/src/orchestrator/features/make_parser.rs`).

## Customer Impact

A consumer that names the token of a recovered E0001 (capyler, since 3bfbaa6) named a token before the one that did not
fit. Before 3bfbaa6 the token was only visible in the message text.

## Detection

Probe output recorded by the consumer (temporary `eprintln!` probes at the end-of-statement rejection in `parse_stmt`,
in `note_lazy` and in the recovering loop; reverted, never committed):

```text
end-of-statement reject shape=assign_index_call pos=18 tok=(2, 22, "lift") furthest.index=17 (not recorded)
recover ... furthest.index=17 tok=(2, 20, ")") expected={Literal(".")}
```

`furthest.index=17` is the `)`, recorded by `lit_method_call` wanting `.` after the `7` inside the parentheses. The
other statement, `out[0] = 7 lift`, named `lift` correctly: `lit_method_call` wants `.` after the literal, recorded at
`lift` (`furthest.index=15`), "a coincidence of the grammar" in the consumer's words.

## Reproduction Steps

With the engine at 3bfbaa6 and a grammar that has an index assignment and a literal method call (capyler's
`ambit.capy`), parse a block containing `out[0] = lift(7) lift` and read the recovered E0001's first label: 2:20, `)`.
In the engine's own tests, `let x = (1) g` with the `FN_LIB` of `rust/tests/diagnostics.rs` reproduces the same defect
with a smaller grammar: label `let` at 1:1 and message `no library function matches token "let"` before the fix,
`g` at 1:13 and `expected a newline, found "g"` after (the consumer's notes record the first pair as the failure of
the new test without the parser change).

## Timeline

| Time | Event |
|---|---|
| 2026-11-29 | 3bfbaa6 adds the label; the consumer measures its token against the corpus |
| 2026-11-29 | the consumer finds `out[0] = lift(7) lift` names 2:20, probes, finds the unrecorded rejection |
| 2026-11-29 | 7b5feb9 records the rejection (`LazyExp::Newline`), adds the test |
| 2026-11-29 | this incident and PLAN-2026-0008 written |

## Logs and Evidence

The probe lines above, and the consumer's measurement over its corpus (1156 files, built against 7b5feb9): 399
diagnostics before and after, no file with a different count, every primary span the same, 19 label-0 spans moved, all
later; `docs/plans/notes/g01c-merge-notes.md` lists them.

## Source Files

`rust/src/orchestrator/features/make_parser.rs`: `LazyExp::Newline`, `Furthest` expectation resolution, the two
end-of-statement rejections in `parse_stmt`. `rust/tests/diagnostics.rs`:
`a_statement_that_goes_on_after_a_complete_shape_labels_the_token_after_it`.

## Root Cause

An incomplete record. R14 relies on every rejection site noting the token it stopped at. The two rejections in
`parse_stmt` for "the shape matched everything, but the statement does not end here" returned without noting it, so the
furthest token and its expectation came from whichever shape last recorded something earlier.

## Contributing Factors

- Before 3bfbaa6 only the message text used the furthest token, and the text was close enough to look right.
- A grammar in which another shape happens to stop at the right token hides the defect (`7 lift`).
- No test put a complete shape followed by an extra token.

## Resolution

7b5feb9 notes `LazyExp::Newline` at both rejections; it is resolved to `Expectation::Kind("newline")`, so the message
reads `expected a newline, found "g"` and the label is that token. No allocation (it is a lazy expectation, as
PROP-2026-0007 E2). Recovery, `resync`, `should_report` and the number of diagnostics are unchanged.

## Verifying Tests

`a_statement_that_goes_on_after_a_complete_shape_labels_the_token_after_it` in `rust/tests/diagnostics.rs`. It fails
without the parser change.

## Corrective Actions

Done on the branch: the fix, the test and the `CHANGELOG.md` `[Unreleased]` entry. Open: the release (PLAN-2026-0008).

## Preventive Actions

Any new rejection site in `parse_stmt` must note what it expected before returning (R14). Effect on consumers, from the
consumer's corpus: some named tokens moved: FAIL-10 `1` to `catch` (better), DECL-03 `mut` to `a`, WORD-06 and TASK-02
name to `(`; no diagnostic count and no primary span changed.

## Owners

Capy Engine.

## Remaining Risks

The message of a statement of this kind changes (`no library function matches token "let"` to `expected a newline, found
"g"`); a consumer that matched the old text must be told (CHANGELOG, `docs/diagnostics.md`). P2 of PLAN-2026-0008 (one
broken construct, several messages) is a separate, open problem, not caused by this one.

## Lessons Learned

A record that is meant to hold "the furthest attempt" is only as good as its weakest rejection site; a test with the
extra token at the end of a complete shape would have caught it when R14 was written.

## Related Documents

- `PLAN-2026-0008`, `PLAN-2026-0002`

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-11-29 | Olivier, Claude | Initial record (mitigated on branch capyler-g01b) |
