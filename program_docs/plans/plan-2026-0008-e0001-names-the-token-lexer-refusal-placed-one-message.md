---
document_id: PLAN-2026-0008
title: Implementation Plan — An E0001 names the token that did not fit, a lexer refusal has a position, one broken construct gives one message
document_type: plan
status: approved

created_date: 2026-11-29
last_updated: 2026-12-10
document_revision: 3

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
  - docs

affected_versions:
  from: "0.27.1"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: Records the three E0001 changes already built on branch capyler-g01b for the consumer capyler (a label on a recovered E0001, a positioned lexer refusal, the end-of-statement rejection recorded as furthest), and proposes, without building it, one message for one broken construct.

reason: The consumer's decisions DD-154, DD-157, DD-158 and DD-159 (capyler docs/reference/ref-2026-0144-delegated-decisions-2026-11-16.md) authorised the first two commits before this plan existed; the third part (P2) is open and needs the owner's approval before any code.

related_documents:
  - INC-2026-0005
  - PLAN-2026-0002
  - PLAN-2026-0007
  - ADR-0001
  - REL-0.27.1

supersedes: null
superseded_by: null

tags:
  - diagnostics
  - recovery
  - lexer
  - release

confidentiality: internal
review_cycle: 6-months
next_review_date: 2027-05-29
---

# Implementation Plan — An E0001 names the token that did not fit, a lexer refusal has a position, one broken construct gives one message

> **Status:** Approved (revision 2, 2026-12-10). The owner: "use recommendations" (recorded in capylar-go REF-2026-0144 DD-166): this plan as written, the release numbered 0.28.0 as recommended below. The tag waits for the owner's authorization.
> **Created:** 2026-11-29
> **Last Updated:** 2026-11-29
> **Affected Versions:** proposed 0.28.0
> **Owner:** Capy Engine
> **Affected Components:** capy-core, docs

## Summary

```text
  BUILT on capyler-g01b                                   PROPOSED, NOT BUILT
  ─────────────────────                                   ───────────────────
  3bfbaa6  P1 label 0 = token that did not fit
  7b5feb9  P2' lexer refusal placed                       P2  one broken construct, one message
           P3  end-of-statement recorded (R14)                 │
                │                                              ▼
                ▼                                        read recovery loop ─► choose ─► code ─► measure
        gates ─► docs ─► B (version) ─► R (release doc) ─► merge --no-ff ─► tag (owner only)
```

Names: the consumer calls these items P1 (label), Q-G01b-1 (lexer), P3 (R14) and P2 (one message). This plan
uses the same letters for P1, P3 and P2 and calls the lexer part L1, so a reader of the consumer's notes can map them.

## Objective, Scope and Baseline

**Baseline.** `main` at `b7a3901` (0.27.1, REL-0.27.1). Branch `capyler-g01b`, head `7b5feb9`, two commits
(`git log b7a3901..7b5feb9`).

**Problem.** The consumer (capyler) must say, for every `E0001`, which token did not fit and where, without reading
the engine's message text (its DIAG-01, `language/12-diagnostics.md:19`; DD-153 Q8 and Q8b). Three engine gaps
stood in the way, and a fourth remains:

```text
  gap                                                            state
  ───                                                            ─────
  P1  recovered E0001 kept only the statement span; the          BUILT 3bfbaa6
      furthest token was computed and then dropped
  L1  lexer refusal had no position (span 0:0, line only         BUILT 7b5feb9
      in the text)
  P3  `out[0] = lift(7) lift` named `)` at 2:20, not             BUILT 7b5feb9
      `lift` at 2:22 (PLAN-2026-0002 R14; INC-2026-0005)
  P2  one mistake in a block gives several E0001s, the last      PROPOSED
      one refusing correct code
```

### Built already (branch `capyler-g01b`)

**3bfbaa6 — P1.** A recovered `E0001` carries label 0, the token that did not fit.

- `stopped_label` (`rust/src/orchestrator/features/make_parser.rs`, called in the recovering loop of the statement
  parser before `self.furthest` is reset) picks the furthest token when a shape got past the statement's first token
  (`self.furthest.index > stmt_start` and the lazy expectation list is not empty), else the statement's first token.
- A token with no place in the source (`col == 0`: a line end, an indent change, end of input) gives a zero-wide label
  just after the statement's last token, text `the statement ends here`; otherwise the label is the token, text
  `does not fit here`.
- Only `codes::NO_MATCH` (E0001) gets the label. The primary span stays the whole statement. The C API and
  `rust/ffi/include/capy.h` are unchanged (`git diff 3bfbaa6 -- rust/ffi` is empty).
- Test: `recovered_no_match_labels_the_token_that_did_not_fit` in `rust/tests/diagnostics.rs`.

**7b5feb9 — L1 and P3.**

- L1. The lexer's refusal is a positioned `E0001`: `refusal` (`make_lexer.rs`) builds a `Diagnostic` whose primary span
  and first label are the character the lexer could not take (the opening quote or backtick, the opening backtick of a
  literal never closed, the closing bracket that took the depth below zero, the unexpected character). It is returned by
  `tokenize_with_trivia_diag`, used only by `Library::parse` (`rust/src/capy.rs`). Every public tokenize function
  (`tokenize`, `tokenize_with`, `tokenize_with_trivia`) and `Library::run` and the CLI keep the old positionless
  `CapyError`, through `plain`, so message text and goldens are unchanged. Test:
  `a_lexer_refusal_is_placed_at_its_character` (four refusal kinds, message text unchanged, `Library::run` error
  unchanged).
- P3. `LazyExp::Newline` (`make_parser.rs`, resolved to `Expectation::Kind("newline")`) is noted at the two
  end-of-statement rejections of `parse_stmt` (a flat shape followed by more tokens, and a delimited block followed by
  more tokens on its closer's line), so the furthest record reaches the token where the statement should have ended.
  Recovery and the number of diagnostics are unchanged; the message can change (`no library function matches token
  "let"` to `expected a newline, found "g"`). Test: `a_statement_that_goes_on_after_a_complete_shape_labels_the_token_after_it`.
  See INC-2026-0005.
- `CHANGELOG.md` `[Unreleased]` and `docs/diagnostics.md` describe L1 and P3. **The changelog has no entry for the
  label of 3bfbaa6** (checked: `[Unreleased]` holds two `Fixed` entries only); it is added in commit B.

**Deviations.** 3bfbaa6 and 7b5feb9 were written before this plan existed; the consumer's decisions authorised the
change (DD-154 Q-S-1 (A) and DD-157 for the label; DD-158 Q-G01b-1 (A) and P3 for the rest, including the branch
`capyler-g01b` and a `--no-ff` merge with the engine's own version and release document, no tag). `DOCUMENTATION.md`
section 24 asks for an approved plan first. This plan is therefore written after the fact for those two commits, and
its approval by the owner is the record that the engine accepts them. Section 24 also asks that deviations be
repeated in the validation report and the release document; the release document will carry this note.

### Proposed, not built: P2 — one broken construct gives one message

**Evidence.** The consumer's reject program
`language/programs/reject/diagnostics/DIAG-01-a-statement-the-parser-cannot-read-names-no-grammar-rule.cly` (in
capylar-go) has one mistake, `def total = = 3` on line 6, inside `def main() int { ... }` (lines 5 to 8). Built against
7b5feb9 it gives three `E0001`s (consumer's g01c merge notes, "Built compiler" listing):

```text
   5 │ def main() int {            5:1   E0001  the whole `def main` statement
   6 │     def total = = 3         6:5   E0001  the real mistake (the second `=`, 6:17)
   7 │     return total
   8 │ }                           8:1   E0001  `"}"`  <- refuses CORRECT code
```

The engine's own aim is `docs/diagnostics.md:142-149`: "One broken construct should produce one message, not forty",
by suppressing a new diagnostic within a few tokens of the previous one and capping the output; "Both are tuning values,
not contracts."

**What is known (read in `make_parser.rs`).**

- The recovering loop (`// R20` comment, around the `match self.parse_stmt()`) reports a failed statement when
  `should_report(before)` is true, then resets `self.furthest`, calls `resync`, and records
  `self.last_reported = Some(before)`.
- `should_report(at)` is false when `diagnostics.len() >= MAX_DIAGNOSTICS` (20), else, when something was reported
  before, true only if `at.saturating_sub(prev) > SUPPRESS_WITHIN` (3). Both are token indices, not lines, and the
  comparison uses the failed statement's first token.
- `saturating_sub` means a failure whose start index is before `last_reported` is suppressed, never reported; so the
  order in which the three diagnostics above were produced is not the order of the source, and which loop iteration
  produced which is **not yet known**.
- `resync` stops at a newline at depth 0 (consumed), a dedent at depth 0, a statement-start identifier (any token that
  begins a known shape, checked with `starts_a_shape`), or the end of input; inside an unclosed bracket it does not stop
  at a statement start until a line break has been crossed.

**What must be found first (before choosing any design).**

1. Which loop iteration produces each of the three diagnostics: whether the inner `def total` statement is recovered
   inside the block body and the outer `def main` then also fails, or the reverse, and why the outer failure is not
   suppressed by `should_report`.
2. Why `}` at 8:1 fails to parse: where `resync` leaves `self.pos` after the inner failure, and whether the closer is
   then met by a statement parse instead of by the block's closer test (`at_closer`).
3. Whether the same pattern occurs for other block shapes of the consumer's grammar (`if`, `for`, `match`) and for the
   engine's own samples, so the fix is general and not shaped around this program (project rule: general, not specific).

**Candidate approaches (not checked, not claimed).** The consumer's DD-158 P2 names two, both unchecked against this
code: (a) report one diagnostic per failed top-level statement and resume after that statement's end; (b) record the
inner failure and leave the construct. A third, to be examined only if (1) and (2) show it applies, is to make the
block's closer test run before a statement parse after an inner recovery, so `}` is never offered to the statement
parser. None is chosen here. The choice, and whether it needs a new constant or removes one of
`SUPPRESS_WITHIN`/`MAX_DIAGNOSTICS`, goes to the owner after steps 1 to 3, as a revision of this plan.

## Design

Only the built parts have a design; P2 has none until its findings exist.

```text
  parse_recovering_with ─► recovering loop ──► parse_stmt ──Err──► should_report(before)
                                                   │                      │ yes
                                                   │ furthest record      ▼
                                                   │ (note_lazy,     stopped_label(before)  ──► label 0
                                                   │  now incl. Newline)      │
                                                   ▼                          ▼
                                           furthest_error text        Diagnostic::error(E0001, statement span)
                                                                              .with_label(label 0)

  Library::parse ─► tokenize_with_trivia_diag ──Err(Box<Diagnostic>)──► returned as the only diagnostic
  Library::run / CLI / tokenize / tokenize_with / tokenize_with_trivia ──Err──► plain(): CapyError::msg(text), no position
```

Frozen contract kept by both labels (ADR-0001, `Span` table): 1-indexed, source-absolute, `end_col` **exclusive**.
Checked in `rust/src/domain/ast.rs` (`Span` doc: "`end_col` is EXCLUSIVE") and at the two construction sites:
`stopped_label` builds `Span::new(tok.line, tok.col, tok.line, tok.col + width)` and `refusal` builds
`Span::new(line, col, line, col + width.max(1))`; the zero-wide "statement ends here" label is
`Span::new(line, end, line, end)`, a deliberate empty span at the column after the last token.

| Option | Verdict | Why |
|---|---|---|
| keep the label as a new first label, primary span unchanged | **chosen (built)** | additive; a consumer ignoring labels sees no change |
| change the primary span to the token | rejected | breaks the frozen statement span (ADR-0001) and the consumer's DD-153 Q8 (A) |
| put the lexer position into `CapyError` | rejected | its `Display` would print `L:C:` and change `samples/backtick-unclosed` golden and `Library::run` |
| prefer, among shapes, the one that failed inside its own elements (alternative to P3) | rejected | a guess about which attempt was meant; R14 already says "the attempt that got furthest" |

## Requirements and Acceptance

| Req | Outcome | Acceptance | Source outside this plan | Status |
|---|---|---|---|---|
| R1 | a recovered E0001 has label 0 on the token that did not fit; primary span, C API, header unchanged | `recovered_no_match_labels_the_token_that_did_not_fit`; `git diff 3bfbaa6 -- rust/ffi` empty | capyler DIAG-01 (`language/12-diagnostics.md:19`); DD-153 Q8 (A) and Q8b, DD-154 Q-S-1 (A), DD-157 | BUILT, awaiting approval |
| R2 | a lexer refusal from `Library::parse` is an E0001 placed at the character, label there, same text | `a_lexer_refusal_is_placed_at_its_character` | DIAG-01; DD-158 Q-G01b-1 (A); DD-159 Q-G01c-1 (A) | BUILT, awaiting approval |
| R3 | `Library::run`, the CLI and every public tokenize function keep the positionless error | same test (the `run` half) and the goldens (`samples/backtick-unclosed`) | engine golden `rust/tests/golden.rs` | BUILT, awaiting approval |
| R4 | the end-of-statement rejection is recorded as furthest; recovery and diagnostic count unchanged | `a_statement_that_goes_on_after_a_complete_shape_labels_the_token_after_it` | PLAN-2026-0002 R14 (`plans/plan-2026-0002-...:139`); DD-158 P3; DD-159 Q-G01c-2 (A) | BUILT, awaiting approval |
| R5 | both labels follow the frozen `Span` contract (1-indexed, exclusive `end_col`) | the three tests above assert `end_col`; `ast.rs` `Span` doc | ADR-0001 | BUILT, awaiting approval |
| R6 | one broken construct gives one message: the DIAG-01 program gives exactly one E0001 | consumer check of that program; engine test on an equivalent block sample added with the fix | capyler DIAG-01; DD-158 P2 (open); `docs/diagnostics.md:142-149` | PROPOSED, NOT BUILT |
| R7 | the corpus diagnostic count changes only where one construct gave several | measured as below | `docs/diagnostics.md:142-149` | PROPOSED, NOT BUILT |
| R8 | additive for consumers: no existing golden changes except those that held a cascade | `cargo test --workspace`; a list of any changed golden, each justified | PLAN-2026-0007 R5 (additive) | BUILT parts verified by the consumer; P2 not started |

**How R7 is measured, frozen before measuring.**

```text
  1. Freeze the procedure and the file list BEFORE the fix: the consumer's corpus of .cly files (1156 files in its
     g01c measurement: accept, reject, undecided, targets, tests, plus the 16 conformance fixtures), the library the
     consumer builds (its ambit.capy), the engine revision 7b5feb9.
  2. Baseline run on 7b5feb9: per file, the number of diagnostics and each primary span (start line:col).
     The consumer's last baseline is 399 diagnostics over that corpus (g01c notes).
  3. Run again with the P2 change. Report per file: count, spans.
  4. Pass: every file whose count differs held one broken construct that gave several diagnostics, shown
     by listing before and after for each; every file with equal count has equal primary spans.
     Any other difference is a failure, not a tuning.
```

The measuring harness is a throwaway test that is not committed, as the consumer did for g01c.

## Work Checklist

| ID | Task | Files | Status |
|---|---|---|---|
| W-01 | label on a recovered E0001 (`stopped_label`) | `rust/src/orchestrator/features/make_parser.rs`, `rust/tests/diagnostics.rs` | DONE (3bfbaa6) |
| W-02 | positioned lexer refusal, `plain` for every other entry point | `rust/src/orchestrator/features/make_lexer.rs`, `rust/src/capy.rs` | DONE (7b5feb9) |
| W-03 | record the end-of-statement rejection (`LazyExp::Newline`) | `rust/src/orchestrator/features/make_parser.rs` | DONE (7b5feb9) |
| W-04 | CHANGELOG `[Unreleased]` and `docs/diagnostics.md` for L1 and P3 | `CHANGELOG.md`, `docs/diagnostics.md` | DONE (7b5feb9); label entry added in B (`217e56e`) |
| W-05 | incident for the R14 defect | `INC-2026-0005` | DONE (this commit) |
| W-06 | P2 findings 1 to 3 (read-only), then revise this plan with a chosen approach | this plan | NOT STARTED, needs approval |
| W-07 | P2 code and tests | `make_parser.rs`, `rust/tests/diagnostics.rs` | NOT STARTED |
| W-08 | R7 measurement | harness not committed; result in the release document | NOT DONE: R7 belongs to P2 (not built); the corpus and harness are the consumer's and not in this repository (REL-0.28.0, Measured Results) |
| W-09 | docs: `docs/diagnostics.md` (label, one-message rule if P2 lands), `docs/whats-new.md`, `CHANGELOG.md` | `docs/**`, `CHANGELOG.md` | DONE for the built parts (`217e56e`); one-message rule waits for P2 |
| W-10 | gates (`cargo test --workspace`, clippy as the repository runs it, goldens, `mkdocs build --strict` if installed) | — | DONE: all exit 0, 189 passed 0 failed (REL-0.28.0, Tests) |
| W-11 | version (commit B), release document (commit R) | `rust/Cargo.toml`, six member pins, `rust/Cargo.lock`, `CHANGELOG.md`, `program_docs/**` | DONE: B `217e56e`, R the commit carrying REL-0.28.0; tag pending (owner) |

## Project Facts

No `vhco-contract.json` here. The C API and header are unchanged by the built parts, so
`docs/library-keywords.md` is not touched. The consumer rebuilds its FFI archive from the branch head; it records
`engine_revision` 7b5feb9 for its own gates.

## Version and Release

Proposed **0.28.0**. The `Added` heading of Keep a Changelog fits the label (a new, observable field on an E0001) and
the placed lexer refusal; the owner decides, because the precedent is mixed: 0.19.1 (`CHANGELOG.md`) added features in a
patch, while 0.27.0 and 0.27.1 follow the minor-for-feature, patch-for-fix rule. If P2 is not built, the owner may
prefer 0.27.2 (a refusal that now has a position and a better token reads as a fix); the choice is not made here.

Sequence, as REL-0.27.1 (`program_docs/releases/rel-0.27.1-release-notes.md`):

```text
  b7a3901 ─► 3bfbaa6 ─► 7b5feb9 ─► (P2 commits, if approved) ─► B  chore(release): 0.28.0
                                                                  │  rust/Cargo.toml [workspace.package] version,
                                                                  │  six member capy-core pins, rust/Cargo.lock, CHANGELOG
                                                                  ▼
                                                              R  docs(release): REL-0.28.0
                                                                  │  release notes + indexes; records B as code_revision
                                                                  ▼
                                              merge --no-ff into main ─► tag vX by the OWNER only
```

No tag and no push are performed by the agent. A tag cannot name a commit that contains its own hash, so the release
document names B and the tag points at R.

## Risks

| Risk | Mitigation |
|---|---|
| a consumer that parsed the old message text sees new text (`expected a newline, found "g"`) | documented in CHANGELOG and `docs/diagnostics.md`; the consumer's measurement: 399 diagnostics before and after, per-file identical, every primary span the same, 19 label-0 spans moved, all later |
| the furthest token moves in some corpus programs (FAIL-10 `1` to `catch`, DECL-03 `mut` to `a`, WORD-06 and TASK-02 name to `(`) | stated in INC-2026-0005 and accepted by the consumer in DD-159 Q-G01c-2 (A) |
| P2 changes which statements are reported and could hide a second, real error | R6 and R7: one real error per construct is the aim; the measurement lists every file whose count changes |
| P2 tuned to one reject program | finding 3 requires other block shapes to be checked first |
| engine code written before approval | listed under Deviations above; approval of this plan records the owner's acceptance |

## Rollback

Revert 7b5feb9 (L1, P3) and 3bfbaa6 (label) in that order; each is one commit and the C API did not change. P2, when
built, is its own commit.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-11-29 | Olivier, Claude | Draft for the owner's approval; documents 3bfbaa6 and 7b5feb9 after the fact and proposes P2 |
| 2 | 2026-12-10 | Claude | Approved by the owner ("use recommendations", capylar-go DD-166); release 0.28.0 as recommended. |
| 3 | 2026-12-10 | Claude | W-04, W-08 to W-11 status recorded after release 0.28.0 |
