# 05 · State of the art: heap allocators for a `no_std` kernel

> **Mandatory objective 1**, deliverable "State-of-the-art note with the comparison of approaches and sources cited".
> Written on 12 November 2026 (Elias Lebrun). Crate data taken from the crates.io API on **12/11/2026**.
>
> Technical terms: see the [glossary](glossary.md).

## 1. The problem the approaches must solve

Reminder (`01_problem_characterization.md`): fixed 100 KiB heap, `GlobalAlloc` interface, no underlying allocator, arbitrary alignments up to 64 B (and more for pages), mostly small requests. Freed memory must be **reused** without losing capacity or making the cost unpredictable.

## 2. Existing approaches

| Approach | Principle | Where it is found |
|---|---|---|
| **Bump** (pointer) | The pointer moves forward; nothing is given back before a complete free | FerrumOS today; phil-opp, *Allocator Designs* |
| **Linked list of holes** (*free list*), first fit | Free areas form a list stored inside the free memory itself; neighbors are coalesced | crate `linked_list_allocator` (phil-opp, rust-osdev); Redox kernel (`linked_list_allocator` dependency, pinned to 0.6.1 in an MR) |
| **Fixed-size blocks / segregated lists** | One list per size class, O(1); fallback for large sizes | phil-opp, *Allocator Designs*; Redox MR "Use slab allocator for kernel heap" (fixed blocks up to 4,096 B, falling back to the linked list beyond) |
| **Slab** | Pre-initialized caches of objects of the same type, per core | Bonwick 1994 (Solaris); Linux SLUB; Asterinas (`osdk-heap-allocator`, per-CPU caches); crate `slabmalloc` |
| **Buddy** | Blocks of size 2^k, split and merged in pairs | Knowlton 1965; Linux (page allocator); crate `buddy_system_allocator` (rCore) |
| **TLSF** | Two levels of segregated lists + bitmaps, guaranteed O(1), boundary tags | Masmano et al. 2004 (real time); crate `rlsf` |
| **Talc** | Segregated lists by range, boundary tags, designed for kernels and wasm | crate `talc`; Hermit kernel (global kernel allocator) |

## 3. Comparison on our criteria

Criteria taken from the characterization. "Maturity" and "maintenance" according to crates.io on 12/11/2026; complexities according to the sources; **the "measured" row only covers what we ran ourselves** (`06_decision_prototype.md`, `07_exploration_prototype.md`).

| Criterion | Bump | Linked list | Fixed blocks | Slab | Buddy | TLSF | Talc |
|---|---|---|---|---|---|---|---|
| Reuses freed memory (C1) | **no** | yes | yes, per class | yes, per type | yes | yes | yes |
| Cost per operation | O(1) | O(holes) | O(1) | O(1) | O(log size) | guaranteed O(1) | O(1) in practice |
| Typical memory loss | none (nothing is given back) | 16 B rounding, no header | rounding to the class (≤ ×2) | rounding to the object, pages per cache | rounding to 2^k (≤ ×2) | header per block | header per block |
| External fragmentation | n/a | yes, limited by coalescing | memory stuck in the classes | low per cache | low (pairwise merging) | low | low |
| Integration complexity | trivial | low (~200 lines or 1 crate) | low + fallback | high (object typing, caches) | medium | crate or ~500 lines | crate |
| Added dependencies | 0 | 0 (in-house) or 1 crate | 0 (in-house) | 1 crate | 1 crate | 1 crate | 1 crate |
| License (crate) | — | Apache-2.0/MIT | — | MIT (`slabmalloc`) | MIT | MIT/Apache-2.0 | MIT |
| Maturity (crate) | — | `linked_list_allocator` 0.10.6 (14/04/2026), 7.2 M downloads, since 2016 | — | `slabmalloc` 0.11.0, **last release 24/08/2022** | `buddy_system_allocator` 0.13.0 (30/03/2026), 3.9 M | `rlsf` 0.2.3 (27/07/2026), 2.4 M | `talc` 5.1.1 (09/09/2026), 2.6 M |
| **Measured by us** | exp2 = 99 | exp2 = 10,000, p99 51–54 ns | B: fails on the profile change; B': p99 28–30 ns, worst case 243–343 µs | no | no | exp3 = 96, p99 47–49 ns | no |

## 4. Working hypothesis (before the prototypes)

Written on 12/11/2026 before the measurements: **the linked list with coalescing is the best approach at this stage**, because it is the simplest one that reuses all the memory without a header or significant rounding; fixed blocks are the serious competitor, faster but exposed to memory "stuck" in the classes.

Why slab and buddy are not prototyped:

- **Slab** assumes known, numerous object types (tasks, inodes, network buffers). The kernel does not have them yet; this would mean optimizing for a workload profile that does not exist. `slabmalloc` has had no release since 2022.
- **Buddy** wastes up to half a block on sizes that are not powers of two. With 100 KiB, that is too expensive. It remains relevant for **physical frames**, which is what Asterinas does (`osdk-frame-allocator`).

The two prototyped candidates are therefore **A, the linked list**, and **B, fixed blocks**; TLSF is explored separately (`07_exploration_prototype.md`). What followed confirmed the hypothesis, partly for unforeseen reasons (worst case of B', see `08_decision_note.md`).

## 5. Sources (consulted on 12/11/2026 unless stated otherwise)

**Publications**

- P. R. Wilson, M. S. Johnstone, M. Neely, D. Boles, *Dynamic Storage Allocation: A Survey and Critical Review*, IWMM 1995 (taxonomy of allocators, fragmentation).
- J. Bonwick, *The Slab Allocator: An Object-Caching Kernel Memory Allocator*, USENIX Summer 1994.
- M. Masmano, I. Ripoll, A. Crespo, J. Real, *TLSF: a New Dynamic Memory Allocator for Real-Time Systems*, ECRTS 2004.
- K. C. Knowlton, *A Fast Storage Allocator*, Communications of the ACM 8(10), 1965 (buddy).

**Documentation and code**

- P. Oppermann, *Writing an OS in Rust: Allocator Designs*: https://os.phil-opp.com/allocator-designs/ (bump, linked list, fixed blocks; basis of B).
- Redox OS, MR "Use slab allocator for kernel heap": https://gitlab.redox-os.org/redox-os/kernel/-/merge_requests/76; commit "Use older linked_list_allocator version" (MR 92).
- Asterinas OSTD, heap module: https://docs.rs/crate/ostd/0.18.0/source/src/mm/heap/mod.rs; `osdk-heap-allocator`: https://docs.rs/crate/osdk-heap-allocator/0.17.2/source/README.md.
- Hermit, kernel allocator based on Talc: https://docs.rs/hermit-kernel/0.11.0/src/hermit/mm/mod.rs.html.
- crates.io API, pages for `linked_list_allocator`, `talc`, `rlsf`, `buddy_system_allocator`, `slabmalloc` (versions, dates, downloads, licenses recorded on 12/11/2026).
- `rlsf` 0.2.3 source code (read for the exploration prototype's adapter: `Tlsf::insert_free_block_ptr`, `allocate`, `deallocate`).

**Internal sources**

- `docs/greenlights/mandatory_objective_1/kernel_heap/experiments/experiments_1_2_report.md` and `experiments_3_4_5_report.md` (Rayan, October 2026): protocol and limits that served as the evaluation grid.
- `docs/greenlights/Objectif obligatoire 2/` (Mathias, November 2026): Redox / Asterinas / Theseus / Tock / Hubris comparison on the architecture side.

> Limit of this note: the publications are cited from what the team knows of their content, not reread in full for this document. Only the "measured" rows come from our own runs.
