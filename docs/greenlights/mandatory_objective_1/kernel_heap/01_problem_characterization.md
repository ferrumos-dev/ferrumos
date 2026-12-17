# 01 · Characterizing the hard problem: reusing the kernel heap

> **Mandatory objective 1** of the Tech 4 guide, deliverable "Characterization note on the hard problem, dated October, with the success criteria".
>
> | | |
> |---|---|
> | Problem identified and measured | **17 October 2026** (Rayan Benhabiles, [report of experiments 1 and 2](experiments/experiments_1_2_report.md)) |
> | Measurements completed | 19 October 2026 (experiments 3 to 5) |
> | Note formalized | **12 November 2026** (Elias Lebrun), before any measurement of the candidate solutions |
> | Rewritten for a broad audience | 15 November 2026: simpler vocabulary, **criteria and thresholds unchanged** |
> | Mentor validation | **still needed** at the next follow-up (the guide expects it before the end of October: a delay to own up to with the mentor) |
>
> Technical terms: see the [glossary](glossary.md).

---

## In short

- **What FerrumOS must do.** Run for a long time: its different parts (shell, scheduler, drivers) constantly take memory and give it back.
- **What it cannot do.** Reuse the memory it gives back. That memory stays lost as long as anything is still in use, which in practice is always.
- **What the current simple solution gives.** A test that takes and returns 1 KiB in a loop stops at **round 99 out of 10,000**: the reserve is empty while almost nothing is actually in use.
- **When the problem will be solved.** When the **seven quantified criteria** in §4 are met, for example 10,000 rounds out of 10,000 in that same test.

## 1. Problem statement

The FerrumOS kernel has a small memory reserve, the **heap**, of 100 KiB. All its parts draw from it: the shell for the typed text, the scheduler for the task list, the drivers for their queues. Each takes memory, uses it, then gives it back.

To run for a long time, the kernel must **reuse the memory it gives back**. The total amount it uses over its lifetime must not be limited by the size of the reserve, only the amount used at a given moment.

Today this is not the case: returned memory is only reused once **everything** has been given back at the same time. A kernel always keeps something in use, so in practice returned memory is never reused. The system stops once it has gone through the reserve once.

## 2. What makes it hard

| Constraint | What it requires | Consequence for the solution |
|---|---|---|
| **Resources** | A small, fixed reserve, with no other system underneath to provide memory | The memory's bookkeeping must fit inside the memory itself, without wasting any |
| **Reliability** | An error in memory management damages the whole kernel, and so the whole machine | Prove through tests that nothing is damaged, before looking for speed |
| **Time** | The kernel must respond quickly, eventually including during hardware interrupts | A bounded, measured cost per operation, including in the slow cases, not just on average |
| **Compatibility** | The Rust language dictates the shape of requests, with alignment constraints | Respect these constraints without wasting space |
| **Concurrency** | Several pieces of work can ask for memory, and an interrupt can arrive right in the middle | Never block the system; keep the current lock-based protection |
| **Measurement** | Timings measured in the simulated machine vary by 15 to 20% from one run to the next | Judge first on measurements that do not vary (number of rounds, errors, bytes) |

## 3. What the simple approach gives, measured

The simple approach is the one in place: a "pointer" allocator (*bump*). It moves forward one notch at each request, like a stack of sheets you take without ever putting any back. It only goes back to the start if **all** requests have been given back.

Measurements from 17 and 19 October 2026, 3 identical runs in the QEMU simulated machine. They were **reproduced identically on 12 November 2026** (see [`results/qemu/`](results/qemu/)).

| Experiment | Result | What it shows |
|---|---|---|
| **exp2** · keep 4 small blocks, then take and return 1 KiB in a loop, target 10,000 rounds | **99 rounds** (1% of the target), then refusal | Returned memory is never reused: 99 × 1 KiB is the size of the reserve |
| exp2 · memory counted as "used" at the end | **101,632 B** for **256 B** actually in use | The kernel cannot measure what it really uses either |
| **exp1** · 10,000 varied requests, never more than 16 KiB in use at once | no errors, but **13 exhaustions** of the reserve | The test only survives by artificially giving everything back 13 times; a real kernel cannot do that |
| exp3 · fill with 1 KiB blocks, give everything back, 3 rounds | 100 / 100 / 100 blocks | The only strength of this approach: it loses no byte to organize itself |

**Why this is not enough**: with a 100 KiB reserve, a kernel that takes 1 KiB per second stops in under two minutes, even if it never uses more than 2 KiB at a time. Any request made after exhaustion **stops the kernel**.

## 4. Quantified success criteria

Set on 12 November 2026, **before** any measurement of the candidate solutions. They apply to the solution integrated into the kernel: C1 to C5 are measured in the kernel under QEMU, C6 and C7 on the host benchmark. These criteria describe the problem, not a solution: any allocator can be judged with them.

| # | Criterion | Success threshold | Before (bump) | Measurement source |
|---|---|---|---|---|
| **C1** | Freed memory is reusable | **exp2 ≥ 10,000 iterations** | 99 | experiment 2, under QEMU |
| **C2** | No more artificial reset | **exp1: 0 exhaustions**; `long_run` scenario (100,000 operations with no global free): **0 refusals** | 13; to be measured | experiment 1, under QEMU; host benchmark |
| **C3** | Correctness | **0 errors** (overlap, alignment, content) across all experiments, exp1 replayed with **6 seeds** | 0 with 1 seed | QEMU + host benchmark |
| **C4** | Usable capacity kept | exp3 **≥ 95 blocks of 1 KiB** per round (metadata loss ≤ 5%); after a profile change (64 B → 1 KiB), **≥ 95 blocks of 1 KiB** | 100; to be measured | experiment 3 + host benchmark |
| **C5** | Back to empty | `used_after = 0` after a complete free (exp1, exp3) | 0 | QEMU |
| **C6** | Bounded cost per operation | on the host (release), **p99 ≤ 1,000 ns** per allocation or free, on the exp1 workload and on `long_run` | to be measured | host benchmark |
| **C7** | Observable memory | the statistics expose the **memory actually live** and the **fragmentation** | no (limits 4 and 5 of the report) | heap statistics exposed by the kernel |

**In plain words:**

- **C1**: returned memory is used again, the loop test runs to the end.
- **C2**: the kernel no longer needs to give everything back at once to survive.
- **C3**: no damaged data, over several different series of requests.
- **C4**: the solution wastes no more than 5% of the reserve to organize itself, even when the size of requests changes.
- **C5**: when everything has been given back, the reserve becomes entirely free again.
- **C6**: every request stays fast, including the slowest (under one microsecond for 99% of them).
- **C7**: the kernel can tell how much memory it really uses and how fragmented it is.

**The problem is considered solved if C1 to C5 are met under QEMU and C6, C7 on the benchmark.** A missed criterion will be published with the gap, not reworded.

## 5. Out of scope (deliberately)

- **Growing the reserve** while the system runs (limit 6 of the report): the threshold stays at 100 KiB.
- **Page table memory** that is never given back (limit 7): that is a problem of the layer that manages pages, not of the heap.
- **Real concurrency between several tasks**: impossible to test as long as the scheduler cannot switch from one task to another (experiment 5).

## Sources

- [Report of experiments 1 and 2](experiments/experiments_1_2_report.md) and [of experiments 3, 4 and 5](experiments/experiments_3_4_5_report.md) (Rayan Benhabiles, 17 and 19 October 2026)
- [Raw output](experiments/logs/) and [test environment](../../../../POC/ferrum_Poc_adaptative_sheduller/test_environment.md)
- Reproduction of 12 November 2026: [`results/qemu/bump_run1_2026-11-12.log`](results/qemu/bump_run1_2026-11-12.log) (runs 1 to 3) and [`results/qemu/bump_old-baseline_2026-11-12.log`](results/qemu/bump_old-baseline_2026-11-12.log)
