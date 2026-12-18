# 06 · Decision prototype: linked list (A) versus fixed-size blocks (B)

> **Mandatory objective 1**, deliverable "Decision prototype: code of both candidates, protocol, measurements side by side".
> Measurements from **12 November 2026** (Elias Lebrun). Criteria set before the measurement in [note 01](01_problem_characterization.md).
>
> Technical terms: see the [glossary](glossary.md). Commands and raw files: [appendices](#appendix-a--reproduce).

## In short

- **The question.** Which way of organizing the kernel's memory solves the problem of note 01?
- **The two candidates.** A keeps free memory in a sorted list and glues neighboring pieces back together. B keeps it in boxes of standard sizes, like a cabinet with compartments.
- **The method.** Both candidates, plus the current allocator as a reference, go through exactly the same tests, under the same conditions, three times. The tests run in two places: as an ordinary program on the PC, to measure timings precisely, and in the real kernel, under QEMU.
- **The result.** Both candidates reuse memory (99 → 10,000 rounds). B, in its original version, fails as soon as the size of requests changes. Once fixed (B′), it is slightly faster on average, but it can block the kernel for 240 to 340 µs in one specific case. A does not have this flaw: it is the one chosen ([note 08](08_decision_note.md)).

## 1. The two candidates

Chosen at the end of the state of the art (`05_state_of_the_art.md`) because they are the two most common families in Rust kernels and the simplest to integrate without a dependency:

| | **A · linked list** | **B · fixed-size blocks** |
|---|---|---|
| Principle | List of free areas sorted by address, first fit, neighbors coalesced on free | Classes 16, 32, … 2048 B; a freed block goes to the head of its class's list; above 2 KiB, or if the class is empty, fall back to A |
| Origin | Crate `linked_list_allocator` (phil-opp), Redox kernel; rewritten for FerrumOS | "Writing an OS in Rust" blog, *Allocator Designs* chapter |
| Expected cost | O(number of holes) | O(1) for small sizes |
| As a picture | A parking lot where free spaces are written down in order; two free spaces side by side become one large space | A cabinet with fixed-size compartments; an object stored in a 64 B compartment only comes out for an object of that size |
| Code | [`libs/ferrum_alloc/src/linked_list.rs`](../../../../libs/ferrum_alloc/src/linked_list.rs) | [`libs/ferrum_alloc/src/fixed_block.rs`](../../../../libs/ferrum_alloc/src/fixed_block.rs) |

Variant **B'**: B plus a **reclaim**: when the fallback fails, all the class lists are given back to A, which coalesces them, then the request is retried. It was added **after** a first measurement showed that B, as described in the blog, did not meet criterion C4 (see §4). Both B and B' are measured.

The current **bump** is measured under the same conditions as the "before" reference ([`bump.rs`](../../../../libs/ferrum_alloc/src/bump.rs), same algorithm as in October).

The three allocators live in a single `no_std` library with no dependencies, **the same one** that is compiled into the kernel (`09_integration.md`): the measured code is the integrated code.

## 2. Protocol

For the comparison to be fair, all allocators go through the same tests, under the same conditions. Only the allocator changes.

### 2.1 Two benchmarks, same scenarios

| | Host benchmark | Kernel benchmark |
|---|---|---|
| Where | `research/heap-allocator/bench` | `POC/ferrum_Poc_adaptative_sheduller`, under QEMU |
| Command | `cargo run --release` | `bash scripts/kernel_tests/run.sh -- --no-default-features --features heap-<name>` |
| Measures | deterministic values + time per operation (ns) | deterministic values + cycles (indicative, ±20%) |
| Why | reliable timings, extra scenarios, 7 repetitions in 0.4 s | real conditions: real heap at `0x4444_4444_0000`, interrupts, lock |

### 2.2 Identical conditions for all allocators

- **100 KiB** heap, start aligned on 4 KiB (as in the kernel).
- **Fresh heap for each scenario** (new region on the host, new booted image under QEMU).
- Same xorshift seeds: `0x2026_1017` (exp1, as in October), plus `1, 2, 3, 0xDEAD_BEEF, 0x1234_5678` for the exp1 repetition; `0x2026_1112` for `long_run`.
- Same machine: Intel Core i7-1355U, WSL2 (Linux 6.18), stable `rustc 1.99.1` for the host, `nightly-2026-01-15` + `bootimage 0.10.3` + QEMU 10.2.1 for the kernel.
- 3 complete runs of the host benchmark (each timing in it is already the median of 7 repetitions) and 3 runs of the QEMU suite per allocator.

### 2.3 Scenarios

| Scenario | Description | Criterion assessed |
|---|---|---|
| exp1 | 10,000 operations, sizes 8–512 B, alignments 1–64 B, ≤ 32 live blocks; global free on exhaustion | C2 (exhaustions), C3, C5 |
| exp1 × 6 seeds | exp1 with 6 different seeds | C3 (limit B of the October report) |
| exp2 | 4 live 64 B blocks, allocate/free 1 KiB in a loop, target 10,000 | **C1** |
| exp3 | fill with 1 KiB blocks until refusal, free everything, 3 rounds | C4, C5 |
| profile change (exp6 in the kernel) | fill with 64 B blocks, free everything, then fill with 1 KiB blocks | C4 |
| `long_run` | 100,000 operations, 7/8 small requests (16–256 B) and 1/8 large ones (512–2048 B), ≤ 48 live blocks, **no global free**; a refusal is counted | C2, fragmentation |
| timing | each allocation and free timed on its own (`Instant`), without the checks; p50, p99, max | C6 |

The correctness checks are those of Rayan's harness: alignment, no overlap with live blocks, pattern read back before freeing.

## 3. Measurements side by side

### 3.1 Deterministic values, host benchmark (identical across the 3 runs)

This table counts what does not vary from one run to the next: number of rounds held, errors, exhaustions, blocks served. The bold column, exp2, directly answers the question of note 01.

| Allocator | exp1 errors | exp1 exhaustions | 6 seeds: errors / exhaustions | **exp2 iterations** | exp2 `used` | exp3 capacity | profile: 64 B then 1 KiB | `long_run` refusals | max fragmentation |
|---|---|---|---|---|---|---|---|---|---|
| bump (before) | 0 | **13** | 0 / 13 ×6 | **99** | 101,632 | 100/100/100 | 1600 then 100 | **2,058** | 0 ‰ |
| **A** linked list | 0 | **0** | 0 / 0 | **10,000** | 256 | 100/100/100 | 1600 then **100** | **0** | 193 ‰ |
| B fixed blocks (blog) | 0 | 0 | 0 / 0 | 10,000 | 256 | 100/100/100 | 1600 then **0** | 0 | 420 ‰ |
| **B'** fixed blocks + reclaim | 0 | **0** | 0 / 0 | **10,000** | 256 | 100/100/100 | 1600 then **100** | **0** | 420 ‰ |

exp2 `used` = 256 B: exactly the 4 live 64 B blocks (versus 101,632 B with the bump, which counted how far the pointer had moved).

### 3.2 Time per operation, host benchmark (ns; values of the 3 runs)

This table gives the time of one request, in billionths of a second. The last column measures the slowest case: the first large request after a series of small ones.

| Allocator | exp1 p50 | exp1 p99 | `long_run` p99 | **1st 1 KiB allocation after the profile change** |
|---|---|---|---|---|
| bump (before) | 15 / 15 / 15 | 20 / 23 / 17 | 23 / 22 / 22 | 22 / 32 / 21 |
| **A** linked list | 32 / 33 / 32 | 52 / 54 / 51 | 52 / 51 / 51 | **77 / 22 / 28** |
| B fixed blocks (blog) | 20 / 20 / 19 | 29 / 30 / 28 | 34 / 31 / 29 | refused |
| **B'** fixed blocks + reclaim | 20 / 20 / 20 | 28 / 28 / 29 | 30 / 29 / 29 | **243,266 / 342,751 / 242,589** |

The timer itself costs 15 to 20 ns (that is most of the bump's figure). Isolated maxima (tens of µs, for every allocator including the bump) are preemptions by the host system; they are in the raw files but are not interpreted.

### 3.3 Kernel benchmark under QEMU (3 runs of the complete suite per allocator)

The same tests, this time in the real kernel. The numbers of rounds and blocks must be identical to those of the host benchmark: they are. Cycle counts are only indicative.

| Allocator | exp1 exhaustions | **exp2 iterations** | exp2 `used` | exp3 | exp6: 1 KiB blocks | exp6: cycles of the 1st 1 KiB allocation (median) | exp2 cycles (median) | baseline report |
|---|---|---|---|---|---|---|---|---|
| bump | 13 | 99 | 101,632 | 100/100/100 | 100 | 129,664 | 1,162,170 (for 99 iterations) | ❌ 3 rules violated |
| **A** linked list | 0 | **10,000** | 256 | 100/100/100 | 100 | **149,682** | 113,270,456 | ✅ |
| **B'** fixed blocks + reclaim | 0 | **10,000** | 256 | 100/100/100 | 100 | **4,632,592** | 140,776,588 | ✅ |

Errors: **0** for all three allocators, across the 3 runs, on all 7 images. The deterministic values are identical from one run to the next and identical to those of the host benchmark.

Cycle counts under QEMU without acceleration vary by 15 to 20%: only the exp6 gap (×31 between A and B') goes far beyond this noise. For exp2, A is 20% faster than B' at the median, which is at the limit of the noise and **is not used as an argument**.

## 4. Reading the results

In one sentence: A and B′ both solve the problem, and A is chosen because its slowest case stays short and it detects a programming error that B′ lets through. The details:

1. **Both candidates break the lock.** exp2 goes from 99 to 10,000 (C1), no more artificial exhaustion (C2), no errors over 6 seeds (C3), capacity intact (C4), back to empty (C5).
2. **B as described in the blog fails on the profile change**: the memory freed in 64 B blocks stays in the 64 class list and can no longer serve a 1 KiB request (0 blocks instead of 100). This measurement is what motivated B'.
3. **B' is 1.7 times faster than A at the p99** (≈ 29 ns versus ≈ 52 ns), but both are **20 times below the threshold** of C6 (1,000 ns): the gain is not needed.
4. **B' has a pathological worst case**: the reclaim gives the blocks back one by one to a sorted list, which is O(n²). Measured: **240 to 340 µs** for a single allocation on the host, **4.6 million cycles** under QEMU, with the heap lock held the whole time.
5. **A detects double frees** (`rejected_frees` counter, `double_free_is_rejected` test); B''s class lists cannot.
6. **A fragments less** on `long_run` (193 ‰ versus 420 ‰). For B', the memory parked in the classes counts as free but only serves its own class.

The decision is written up in `08_decision_note.md`.

## Appendix A · Reproduce

```sh
# Host benchmark (stable Rust)
cd research/heap-allocator/bench
cargo run --release -- --output bench.json

# Unit tests of the library
cd libs/ferrum_alloc && cargo test

# Kernel benchmark, one allocator (environment: test_environment.md)
bash scripts/kernel_tests/run.sh -- --no-default-features --features heap-fixed-block
```

## Appendix B · Raw files

| Content | File |
|---|---|
| Host benchmark, 3 runs (table + JSON) | `results/host/bench_run{1,2,3}_2026-11-12.{md,json}` |
| QEMU suite, 3 × 3 runs (serial log, results, baseline report) | `results/qemu/{bump,fixed-block,linked-list}_run{1,2,3}_*` |
| Bump reproduction with the old baseline (before any change) | `results/qemu/bump_old-baseline_*` |

The runs of 12/11 were made on the uncommitted working tree, on top of commit `c88bde4` (`results.json` gives this commit). These changes were then committed in `18fd351`; each QEMU report says so, along with the target and the date. The `branch` field of the `results.json` files gives the branch where the work was committed (`obj1/heap-allocator`).
