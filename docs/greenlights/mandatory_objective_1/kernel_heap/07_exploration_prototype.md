# 07 · Exploration prototype: TLSF (Two-Level Segregated Fit)

> **Mandatory objective 1**, deliverable "Exploration prototype: code, hypothesis stated beforehand, result including a negative one".
> No decision attached: the point is to test a lead the team has not mastered.
>
> Technical terms: see the [glossary](glossary.md).

## 1. Why this lead

Spotted during the state of the art (`05_state_of_the_art.md`, log entry of 12/11/2026): TLSF is the allocator of real-time systems (Masmano et al., ECRTS 2004). It promises allocation and free in **constant time**, whereas each of our two candidates has an O(n) path (list traversal for A, draining the lists for B'). Nobody in the team had implemented or used an allocator with two levels of segregated lists and bitmaps.

To explore without rewriting everything, the prototype uses the **`rlsf` 0.2.3** crate (yvt, MIT/Apache-2.0, published on 27/07/2026), plugged into the same benchmark as the candidates.

## 2. Hypothesis, written before the measurement (12 November 2026)

> **H1.** TLSF meets the same reuse criteria as the linked list: exp2 ≥ 10,000, exp1 without exhaustion, `long_run` without refusals, 0 errors.
>
> **H2.** Its p99 per operation is **lower** than the linked list's on `long_run` (fragmented workload), because it does not traverse a list.
>
> **H3.** Expected trade-off: one header per block (*boundary tag*), hence an exp3 capacity **below 100** blocks of 1 KiB, which we estimate between 96 and 99.
>
> **What would make us drop the lead**: H3 below 95 blocks (criterion C4 missed), or a p99 that is no better than A's or B''s (no gain on the one point where TLSF should win).

## 3. Protocol

Identical to the decision prototype (`06_decision_prototype.md`): same 100 KiB heap aligned on 4 KiB, same scenarios, same seeds, same machine, same build (`--release`), fresh heap for each scenario.

Deliberate difference: `rlsf` exposes no statistics (`used`, fragmentation). Those columns read "n/a"; C5 and C7 therefore cannot be assessed for TLSF.

Code: `research/heap-allocator/bench/src/heaps.rs` (type `Tlsf`), configuration `Tlsf<'static, u16, u16, 12, 16>`.

## 4. Result (measured on 12 November 2026, after the hypothesis was written)

Raw files: `results/host/bench_run{1,2,3}_2026-11-12.{md,json}`, row "X tlsf".

| Measurement | TLSF | A · linked list | B' · fixed blocks + reclaim |
|---|---|---|---|
| exp2 iterations | 10,000 | 10,000 | 10,000 |
| exp1 exhaustions, 6 seeds | 0 | 0 | 0 |
| `long_run` refusals | 0 | 0 | 0 |
| errors, all scenarios | 0 | 0 | 0 |
| exp3 capacity (1 KiB blocks) | **96** / 96 / 96 | 100 | 100 |
| 64 B blocks before saturation (profile change) | **1,066** | 1,600 | 1,600 |
| exp1 p99 (ns, 3 runs) | 49 / 48 / 48 | 52 / 54 / 51 | 28 / 28 / 29 |
| `long_run` p99 (ns) | 49 / 47 / 48 | 52 / 51 / 51 | 30 / 29 / 29 |
| 1st allocation after the profile change (ns) | 37 / 26 / 26 | 77 / 22 / 28 | 243,266 / 342,751 / 242,589 |

| Hypothesis | Verdict |
|---|---|
| **H1** same reuse criteria as A | **Confirmed.** |
| **H2** lower p99 than A on `long_run` | **Not demonstrated.** 47–49 ns versus 51–52 ns: a 2 to 5 ns gap, of the same order as the variation between runs and the cost of the timer. With a workload of 48 live blocks, A's list stays too short for TLSF's constant time to show. |
| **H3** exp3 capacity between 96 and 99 | **Confirmed, at the low end: 96.** The per-block header costs 4% on 1 KiB blocks, and **33%** on 64 B blocks (1,066 instead of 1,600), which we had not anticipated. |

## 5. Conclusion: lead dropped for now

The drop condition set in advance is met: no measurable p99 gain over A, and a real memory cost on small blocks, which make up most of a kernel's allocations. **TLSF is not chosen.**

What the exploration brings anyway:

- the only allocator tested whose worst case stays small **everywhere**, including on the profile change; this is the argument to bring back if FerrumOS ever adds real-time constraints;
- quantified confirmation that per-block headers are expensive with a 100 KiB heap, which strengthened the choice of header-free allocators (A and B store their metadata in free blocks only);
- hands-on experience with `rlsf`: 30 lines of adapter code, no difficulty building for `no_std`.

To reopen if: a much larger heap (the header's share drops), or a worst-case latency constraint.
