# 03 · Research watch log

> **Mandatory objective 1**, deliverable "Complete research log". Fed from October to May, **at least 20 entries**, spread over time.
> Rule: an entry without a conclusion does not count. "Nothing to do, because…" is a conclusion.
>
> Technical terms: see the [glossary](glossary.md).

## Counter

| | |
|---|---|
| Entries as of 12/11/2026 | **11** (including 4 reconstructed from commits, marked ⓡ) |
| Goal | 20 by May 2027 |
| Used in the project | 7 ("Follow-up" column = **adopted**) |

The ⓡ entries were written on 12/11/2026 from dated traces in the repository (commit, report). Their date is that of the trace, not of the writing.

## Entries

| # | Date | Who | Source | Topic | What it changes for FerrumOS | Follow-up |
|---|---|---|---|---|---|---|
| 1 ⓡ | 2026-10-17 | Rayan | P. Oppermann, *Writing an OS in Rust: Testing* (os.phil-opp.com); trace: commit `702fb41` | `no_std` test framework: `custom_test_frameworks`, QEMU exit through the `isa-debug-exit` port, serial output | Lets us test the kernel under QEMU instead of watching the screen | **Adopted**: test harness of the scheduler PoC (`testing.rs`, `test-success-exit-code = 33`) |
| 2 ⓡ | 2026-10-17 | Rayan | Release notes of `bootimage` (0.10.5) and `x86_64` 0.14; trace: `test_environment.md` | `bootimage` ≥ 0.10.5 passes `-Zjson-target-spec`, unknown to our nightly; `x86_64` 0.14 breaks when the `Step` trait changes | A silent toolchain update breaks the build | **Adopted**: pinned versions (`nightly-2026-01-15`, `bootimage 0.10.3`) |
| 3 ⓡ | 2026-10-17 | Benjamin | Documentation of pacman, Guix and pkgutils (Redox); trace: branch `docs/package-management-research` | Package systems: signatures, generations, rollback | Leads for installing programs on FerrumOS later; host prototype, 14 experiments | Deferred: native tools not tested, to resume once FerrumOS runs ELF files (see the branch's `README.txt`) |
| 4 ⓡ | 2026-11-11 | Elias | GitHub Actions documentation; actions `dtolnay/rust-toolchain`, `Swatinem/rust-cache` | Pin a precise nightly in CI, cache the build | The QEMU tests run in CI with the same toolchain as locally | **Adopted**: `.github/workflows/kernel-tests.yml` (commit `c88bde4`) |
| 5 | 2026-11-12 | Mathias | Documentation of Redox, Asterinas, Theseus, Tock, Hubris; trace: `docs/greenlights/Objectif obligatoire 2/` (`main` branch) | Protection boundaries and structure of Rust OSes | Choice of a modular monolithic kernel, hardware code isolated in adapters | **Adopted**: architecture decision note (objective 2) |
| 6 | 2026-11-12 | Elias | P. Oppermann, *Allocator Designs* (os.phil-opp.com/allocator-designs) | Three designs: bump, linked list, fixed blocks | Basis of candidates A and B; the text itself notes that fixed blocks keep memory inside the classes | **Adopted**: design of B (`fixed_block.rs`), then variant B' with reclaim after measurement |
| 7 | 2026-11-12 | Elias | crates.io: `linked_list_allocator` 0.10.6, `talc` 5.1.1, `rlsf` 0.2.3, `buddy_system_allocator` 0.13.0, `slabmalloc` 0.11.0 | Maturity and maintenance of `no_std` allocators | `slabmalloc` has had no release since August 2022: slab lead dropped for maintenance reasons; the others are active in 2026 | Comparison in `05_state_of_the_art.md` |
| 8 | 2026-11-12 | Elias | Masmano et al., *TLSF*, ECRTS 2004; crate `rlsf` | Guaranteed O(1) allocation | Hypothesis: better p99 than the linked list | **Adopted** as the exploration prototype; negative result (no measurable gain, 33% of capacity lost on 64 B blocks) |
| 9 | 2026-11-12 | Elias | Redox, MR 76 "Use slab allocator for kernel heap" (gitlab.redox-os.org) | Redox considered moving from the linked list to fixed blocks up to 4 KiB | The same dilemma as ours, in a more advanced project | Confirmed the choice of the two candidates; the MR does not say whether the change was merged, to be checked |
| 10 | 2026-11-12 | Elias | Hermit docs (`hermit-kernel` 0.11.0, `mm/allocator`) and Asterinas docs (`ostd` 0.18.0, `osdk-heap-allocator`) | Allocators chosen by two active Rust kernels: Talc for Hermit, per-CPU slab for Asterinas | A crate alternative exists and is used in production (`talc`) | Nothing to do now: our implementation is enough (`08_decision_note.md`); `talc` added to the tracked sources |
| 11 | 2026-11-12 | Elias | Ubuntu QEMU package (10.2.1) versus 11.1.0 in `test_environment.md` | Version of the measurement emulator | The deterministic values from October are reproduced identically with 10.2.1; cycle counts are not comparable across versions | **Adopted**: version recorded in `test_environment.md` and in each run's `results.json` |

## Entry template

```
| n | YYYY-MM-DD | Who | Source (link, version, publication date) | Topic | What it changes or could change | Follow-up: adopted (where) / deferred (until when) / dropped (why) |
```

Point to watch for the defense: entries 5 to 11 all date from 12 November. The jury expects entries **spread over time**; the weekly rhythm of the setup (`02_watch_setup.md`) must fix this from now on.
