---
document_id: DEMO-2026-0007
title: Release verification 0.30.1
document_type: demo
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
  from: "0.30.1"
  to: null

applicable_environments:
  - development

audience:
  - engineers

scope: Commands that show the change of 0.30.1.

reason: Every release has a verification guide.

related_documents:
  - REL-0.30.1
  - TEST-2026-0018

supersedes: null
superseded_by: null

tags:
  - demo

confidentiality: internal
review_cycle: on-release
next_review_date: 2027-07-01
---

# Release verification 0.30.1

> **Status:** Active
> **Created:** 2026-12-31
> **Last Updated:** 2026-12-31
> **Owner:** Capy Engine

## Purpose
Show that nested lines now end with a result in little memory.

## Verified Against Version
The source of commit `efaa683` (`capy version`: 0.30.1).

## Prerequisites
cargo 1.99.1, python3.

## Setup
From the repository root; files go to a new folder.
```sh
cargo build --manifest-path rust/Cargo.toml --profile release -p capy-cli
CAPY=$PWD/rust/target/release/capy
D=$(mktemp -d)
sed -n '/^const LIBRARY/,/^"##;/p' rust/tests/expectation_growth.rs | sed '1d;$d' > "$D/lib.capy"
nest() { python3 -c 'import sys; d=int(sys.argv[1]); print("return "+"f("*d+sys.argv[2]+")"*(d if len(sys.argv)<4 else 0))' "$@"; }
nest 12 'a b' > "$D/comma.txt"; nest 12 a open > "$D/open.txt"; nest 22 a > "$D/ok.txt"; nest 32 a > "$D/deep.txt"
```

## Steps
### Command / Request
```sh
for f in comma open ok deep; do /usr/bin/time -l "$CAPY" ast --json "$D/lib.capy" "$D/$f.txt"; done
```
### Expected Output / Response
As the table below; each takes a few MB. **Run 0.30.0 on these files only under a memory limit.**

## Release Updates
| Update | Inciting User Requirement | What Changed | Do This | Expected Result | Evidence Source |
|---|---|---|---|---|---|
| U-01 | PROP-2026-0010 R1 | a wrong line gets its message | `comma.txt` | exit 1, `E0001`, "expected `(` or `)` ..."; about 2 MB (0.30.0: 200 MB) | TEST-2026-0018 |
| U-02 | PROP-2026-0010 R1 | the same, no closing bracket | `open.txt` | exit 1, `E0001`, "... found end of statement in `call`"; about 2 MB (0.30.0: 200 MB) | TEST-2026-0018 |
| U-03 | PROP-2026-0010 R2 | a correct line reads as before | `ok.txt` | exit 0, about 5 MB (0.30.0: the same) | TEST-2026-0018 |
| U-04 | PROP-2026-0010 R1, R4 | past the depth bound, a result | `deep.txt` | exit 1, `E0003` nesting too deep; about 2 MB (0.30.0: stopped above 400 MB) | TEST-2026-0018 |

## Cleanup
```sh
rm -rf "$D"
```

## Verification Record
| Step | Verified By | Verified At | Result |
|---|---|---|---|
| U-01 to U-04, under a 400 MB guard, both engines | Claude (Sonnet 5.6) | 2026-12-31 | as stated |

The Setup and Steps were run as written, except that the program was built into another target folder. The 0.30.0
figures come from runs under a memory guard.

## Known Caveats
A capture that names itself still overflows the stack, as on 0.30.0.

## Related Documents
TEST-2026-0018, PROP-2026-0010.

## Change History

| Revision | Date | Author | Change |
|---|---|---|---|
| 1 | 2026-12-31 | Claude (Sonnet 5.6) | Created |
