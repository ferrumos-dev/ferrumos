# 08 · Technical decision note: kernel heap allocator

> **Mandatory objective 1**, deliverable "Technical decision note".
>
> | | |
> |---|---|
> | Date | 12 November 2026 |
> | Author | Elias Lebrun |
> | Status | **proposed**, to be validated in a team meeting and in PR review (proposed reviewers: Rayan for memory, Mathias for the kernel) |
> | Measurements | [`06_decision_prototype.md`](06_decision_prototype.md) |
>
> Technical terms: the [note glossary](#note-glossary) below, and the [full glossary](glossary.md).

## In short

FerrumOS will keep solution A, a list of free memory areas that glues neighboring areas back together when memory is given back. It and its competitor B′ meet all the quantified goals. A is chosen for three reasons: its slowest case stays very short, it catches a common programming error instead of letting it damage memory, and its code is smaller. The accepted price: each request costs a little more time than before, and the code has to be maintained by the team.

## Note glossary

| Term | In plain words |
| --- | --- |
| Heap | The kernel's memory reserve, 100 KiB, where it takes space and then gives it back. |
| Allocator | The code that hands out this memory and takes back what is returned. |
| Bump | The original allocator: it only moves in one direction and only reuses memory once everything has been given back. |
| Linked list sorted by address, coalescing (A) | The list of free areas, in memory order. When a returned area touches a free area, the two are glued back together. |
| Fixed-size blocks, reclaim (B, B′) | Compartments of standard sizes. B′ adds a reclaim: when memory runs out, the empty compartments are given back and glued together. |
| TLSF, buddy, slab | Three other allocator families studied in the state of the art ([note 05](05_state_of_the_art.md)). |
| Crate | A Rust library, here a public library we could have used instead of our own code. |
| Header per block | A few bytes placed in front of each piece of memory to organize it. They take up space. |
| 16 B granularity | The smallest amount handed out: a request for 8 bytes receives 16. |
| p99 | The duration below which 99% of requests fall: it describes the slow requests, not the average. |
| Worst case | The slowest request observed. For a kernel, it matters more than the average. |
| ns, µs | Billionth and millionth of a second. 243 µs is about 5,000 times more than 50 ns. |
| O(n), O(n²) | The cost grows like the number of elements (n), or like its square (n²): twice as many elements, four times as much time. |
| Lock held | During a request, the heap is locked: any other piece of work that wants memory waits. A long worst case therefore blocks the whole kernel. |
| Interrupt | A hardware signal that interrupts the kernel for a short piece of work. If it waits for the lock, the system freezes. |
| Double free | Giving the same piece of memory back twice, a programming error. A refuses it; B′ does not see it. |
| Fragmentation, ‰ | Free memory is scattered in small pieces. Measured per mille: 0 ‰ means a single free piece. |
| `unsafe` | Code the Rust compiler cannot check by itself; each block is justified by a comment. |
| Cargo feature | A build option, which lets you choose the kernel's allocator. |
| Context switch, contention | Actually moving from one task to another; contention is when several tasks wait for the same lock. |
| C1 to C7, exp1 to exp6, `long_run` | The criteria of [note 01](01_problem_characterization.md) and the tests of the [decision prototype](06_decision_prototype.md). |

## Decision

**The kernel heap uses the linked-list allocator sorted by address, with coalescing of neighbors (candidate A)**, implemented in `libs/ferrum_alloc` and selected by default in the kernel (Cargo feature `heap-linked-list`).

## Which measurements it rests on

| Criterion | Threshold | A, measured | B', measured |
|---|---|---|---|
| C1 reuse (exp2) | ≥ 10,000 | **10,000** | 10,000 |
| C2 exp1 exhaustions / `long_run` refusals | 0 / 0 | **0 / 0** | 0 / 0 |
| C3 errors (6 seeds, all experiments) | 0 | **0** | 0 |
| C4 exp3 capacity / after profile change | ≥ 95 / ≥ 95 | **100 / 100** | 100 / 100 |
| C5 `used` after complete free | 0 | **0** | 0 |
| C6 p99 per operation (host) | ≤ 1,000 ns | **51–54 ns** | 28–30 ns |
| Measured worst case: 1st allocation after profile change | (not set in advance) | **22–77 ns**; 150 k QEMU cycles | **243–343 µs**; 4.6 M QEMU cycles |
| Double free | (not set in advance) | detected and refused | not detected |
| Max fragmentation `long_run` | (C7: exposed) | 193 ‰ | 420 ‰ |

Both candidates meet all the thresholds set in advance. The decision therefore comes down to what the thresholds did not settle, **also measured**:

1. B''s p99 gain (about 23 ns) changes nothing with respect to the criterion: A is already 20 times below the threshold.
2. B''s worst case is **four orders of magnitude** above its usual case, and happens **with the lock held**. In a kernel where an interrupt can wait for that lock, this is the more serious flaw of the two.
3. A refuses a double free instead of silently corrupting the heap.
4. A is about 210 lines of code excluding tests; B' is A plus about 150 lines and a second state to keep consistent.

## Rejected approaches, and why

| Approach | Reason for rejection |
|---|---|
| **Bump** (existing) | Fails C1 (99/10,000) and C2 (13 exhaustions, 2,058 refusals on `long_run`). Kept behind `heap-bump` to replay the "before". |
| **B · fixed blocks, blog version** | Fails C4: 0 blocks of 1 KiB after a profile change, instead of 100. |
| **B' · fixed blocks + reclaim** | Passes all the criteria, but has a worst case of 243–343 µs (O(n²)) with the lock held, no double-free detection, and about 70% more code. Could come back if a future workload profile makes the p99 critical *and* the reclaim is made linear (merge-sort the list before coalescing). |
| **TLSF** (exploration, `07_exploration_prototype.md`) | No measurable p99 gain over A (48–49 ns versus 51–54 ns), and a per-block header that costs 4% of capacity on 1 KiB blocks and 33% on 64 B blocks. |
| **Buddy, slab** (state of the art only) | Not prototyped. Buddy: rounding to powers of two (a 520 B request consumes 1,024). Slab: assumes typed object caches the kernel does not have yet. See `05_state_of_the_art.md`. |
| **Use a crate** (`linked_list_allocator`, `talc`) | Adds a dependency to a kernel that already pins its versions (`test_environment.md`). Our implementation is small, tested, and carries the statistics we need (C7). To be reassessed if it becomes a burden: `talc` is the lead tracked in the watch. |

## Accepted consequences

| Cost | What it means | What we do |
|---|---|---|
| **O(number of holes) complexity** on every allocation and free | Under heavy fragmentation, the cost grows with the number of holes; on `long_run`, it stays at 51–54 ns at the p99 | The `long_run` benchmark is in CI: any drift will be visible |
| **16 B granularity** | An 8 B request consumes 16 | Accepted: no request below 16 B in the kernel today |
| **In-house code to maintain** (≈ 210 lines excluding tests, 10 `unsafe` items: 6 blocks, 3 functions, 1 `impl Send`, each justified by a `SAFETY` comment that Clippy requires) | No community to fix our bugs | 9 unit tests, 7 QEMU images, review of the `unsafe` blocks requested from Benjamin (area 1, task 1.7) |
| **Possible external fragmentation** (193 ‰ at the worst measured) | A request can fail even though the sum of the holes would be enough | The metric is now exposed (`largest_free_block`, `fragmentation_permille`) |
| **Lock without interrupt masking** (unchanged) | An interrupt handler that allocated during an allocation would block the kernel | Limit documented in `09_integration.md`; no handler allocates today |

## Review

This decision must be revisited if one of these measurements changes: the `long_run` p99 exceeds 500 ns, a new scenario pushes fragmentation above 500 ‰, or the kernel gains a real context switch (multi-task experiment 5) that reveals contention.
