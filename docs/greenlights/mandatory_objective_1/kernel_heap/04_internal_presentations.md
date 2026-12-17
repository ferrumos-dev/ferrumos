# 04 · Internal sharing: presentations and what was reused

> **Mandatory objective 1**, deliverable "Records of the internal presentations".
> Requirements: ritual in place **from November**, at least monthly; **6 presentations** recorded over the year; **3 items** from the watch actually used in the project.
>
> Technical terms: see the [glossary](glossary.md).

## 1. Ritual

- **10 "watch" minutes** at every team meeting: each member says what they read in the week's digest (`02_watch_setup.md`).
- **One 15-minute presentation per month**, with 10 minutes of questions, **recorded** (Discord or OBS recording, or at the very least this report signed by those present).
- The automatic Monday digest arrives in the "Veille du …" GitHub issues (and on Discord if the webhook is configured).

## 2. Reports

**No presentation has taken place yet as of 12/11/2026.** The table below is the proposed schedule; a row only moves to "done" with the actual date, the attendees and the link to the recording.

| # | Date | Presenter | Topic | Audience | Recording | What we got from it | Status |
|---|---|---|---|---|---|---|---|
| 1 | November 2026 (before the next follow-up) | Elias | Heap allocators: 99 → 10,000, linked list versus fixed blocks, why B' was dropped | team | — | — | **to do** |
| 2 | December 2026 | Rayan | Memory measurement protocol and the limits of tests under QEMU | team | — | — | planned |
| 3 | January 2027 | Mathias | Architecture of Rust OSes (Redox, Asterinas, Theseus) | team | — | — | planned |
| 4 | February 2027 | Benjamin | `bootloader` 0.9 → 0.11 migration | team | — | — | planned |
| 5 | March 2027 | to be decided | topic taken from the digest | team | — | — | planned |
| 6 | April 2027 | to be decided | topic taken from the digest | team | — | — | planned |
| 7 | May 2027 | to be decided | review of the year's watch | team | — | — | planned |

Material ready for presentation 1: `06_decision_prototype.md` and `08_decision_note.md` (tables that can be projected as is).

Report template:

```
### Presentation n — YYYY-MM-DD
- Presenter:
- Attendees:
- Topic and sources:
- Recording: <link>
- Questions asked:
- Resulting decision or action (with owner):
```

## 3. What from the watch is used in the project

Requirement: at least 3. Each row refers to a log entry (`03_watch_log.md`).

| # | Item | Original source | What it changed | Where to see it |
|---|---|---|---|---|
| 1 | `no_std` test framework under QEMU (`isa-debug-exit`, serial output) | phil-opp blog, *Testing* (entry 1) | The memory experiments are automated tests instead of on-screen observations | `POC/ferrum_Poc_adaptative_sheduller/src/testing.rs` |
| 2 | Pinned toolchain and `bootimage` | release notes of `bootimage`, `x86_64` (entry 2) | The build no longer breaks when a new nightly comes out | `rust-toolchain.toml`, `test_environment.md` |
| 3 | Fixed-size block design | phil-opp blog, *Allocator Designs* (entry 6) | Candidate B of the decision prototype; its measured limit led to B' and then to the decision | `libs/ferrum_alloc/src/fixed_block.rs` |
| 4 | Comparison of Rust OSes | Redox, Asterinas, Theseus, Tock, Hubris docs (entry 5) | Modular monolithic architecture chosen | `docs/greenlights/Objectif obligatoire 2/` (`main` branch) |
| 5 | Pinning the toolchain in CI | actions `dtolnay/rust-toolchain`, `Swatinem/rust-cache` (entry 4) | Automatic QEMU tests on every push | `.github/workflows/kernel-tests.yml` |
