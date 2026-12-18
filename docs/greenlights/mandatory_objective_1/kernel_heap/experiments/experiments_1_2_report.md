# Report of experiments 1 and 2 on the memory allocator

> Baseline ("before") measurements for the objective **Measure and optimize memory performance**.
> Run on 17 October 2026 on `POC/ferrum_Poc_adaptative_sheduller`.
> No optimization has been applied yet: this document establishes the starting point.

---

## 0. Summary: each test and its result

| Test | What it checks | Result |
|---|---|---|
| **Experiment 1**, 10,000 allocations and frees, sizes from 8 to 512 bytes, alignments from 1 to 64 | No overlap between live blocks, content and alignments preserved | **Passed.** 0 errors across the three runs. The allocator is correct. |
| **Experiment 2**, 4 blocks kept live while a loop allocates and frees 1 KiB | Freed memory remains reusable | **Failed.** The loop dies at iteration 99 out of 10,000. No freed byte is reused. |

**The number to remember: 99.** This is the "before" measurement that the
optimization cycles will have to bring to 10,000.

The harness's capability tests, which check that the measurements themselves are
reliable, also pass: memory counters, fallible allocation, frame statistics,
timer and record format.

---

## 1. What these two experiments must establish

| Experiment | What it must check |
|---|---|
| **1**, fixed sequence of 10,000 allocations and frees, varied sizes and alignments | No overlap between live blocks; content and alignments preserved |
| **2**, keep some allocations for a long time, create and destroy the others | Freed memory remains reusable |

Experiment 1 answers the question "is the allocator **correct**?".
Experiment 2 answers the question "is the allocator **efficient**?".
The first must be answered yes before we have the right to optimize the second.

---

## 2. Measurement environment

The measurements are only comparable in this exact environment. It is frozen
in `POC/ferrum_Poc_adaptative_sheduller/test_environment.md`.

| Item | Value |
|---|---|
| Rust | `nightly-2026-01-15` (rustc 1.94.0-nightly) |
| `bootimage` | 0.10.3 |
| `bootloader` | 0.9.34 |
| QEMU | 11.1.0, without hardware acceleration |
| Heap | 100 KiB, starting at `0x4444_4444_0000` |
| Allocator | bump: the pointer moves forward, and only moves back if **all** allocations are freed |
| Command | `cargo test` |

The protocol requires measurements "with identical versions, QEMU configuration
and workload". That is the case here: the three runs below come from the same
command, on the same machine, with nothing else running.

---

## 3. Experiment 1, sequence of 10,000 allocations and frees

### 3.1 Protocol

- **10,000 iterations** driven by an xorshift pseudo-random generator with a **fixed seed** (`0x2026_1017`). The sequence is therefore identical on every run.
- Sizes drawn between **8 and 512 bytes**, alignments drawn between **1 and 64 bytes**.
- Up to **32 live blocks** at once. At each iteration, the draw decides whether to allocate or to free an existing block.
- Each block is filled with a **pattern** that depends on its iteration number.
- Three checks on every operation:
  1. the returned address respects the requested alignment;
  2. the new block does not **overlap** any live block;
  3. before freeing, the pattern is **read back and compared**.
- Any violation increments an error counter. The test fails if this counter is not zero.

### 3.2 Results

![Experiment 1, three runs](images/experience-1.png)

| Run | Iterations | Errors | Heap exhaustions | Cycles |
|---|---|---|---|---|
| 1 | 10,000 | **0** | 13 | 1,348,639,884 |
| 2 | 10,000 | **0** | 13 | 1,503,054,432 |
| 3 | 10,000 | **0** | 13 | 1,560,599,499 |

### 3.3 Interpretation

**The allocator is correct.** Over 10,000 operations, no overlap, no corrupted
pattern, no violated alignment. This result is **identical across the three
runs**, which was expected since the seed is fixed.

But the "exhaustions" column reveals the problem. **Thirteen times**, the
100 KiB heap was entirely consumed while at most 32 blocks of 512 bytes were
live, that is **16 KiB at most**. At each exhaustion, *all* the live blocks had
to be freed for the allocator to start again from the beginning.

In other words, the 10,000 operations consumed about **1.3 MiB** of cumulative
heap for an actual need that never exceeded 16 KiB.

---

## 4. Experiment 2, long-lived allocations versus short-lived ones

### 4.1 Protocol

- **4 blocks of 64 bytes** allocated at the start and **kept live** until the end.
- Then a loop that allocates **1 KiB**, writes into it, and frees it **immediately**. Only one 1 KiB block is therefore live at a time.
- Target: **10,000 iterations**. The loop stops at the first allocation that fails.
- The patterns of the 4 long-lived blocks are checked at the end.

An allocator that recovers freed memory should reach 10,000 iterations
without difficulty: it keeps reusing the same kilobyte.

### 4.2 Results

![Experiment 2, three runs](images/experience-2.png)

| Run | Iterations held | Target | Errors | Memory used at the end | Cycles |
|---|---|---|---|---|---|
| 1 | **99** | 10,000 | 0 | 101,632 B | 1,971,768 |
| 2 | **99** | 10,000 | 0 | 101,632 B | 1,796,580 |
| 3 | **99** | 10,000 | 0 | 101,632 B | 2,159,434 |

### 4.3 Interpretation

**Freed memory is not reusable.** The loop dies at **iteration 99** out of
10,000, that is **1% of the target**.

The arithmetic confirms the cause: 99 × 1 KiB ≈ 101 KiB, which is **exactly the
size of the heap**. Each free therefore gave nothing back at all. The
allocator's pointer moves forward on every allocation and never moves back,
because the 4 long-lived blocks prevent the live-allocation counter from
dropping back to zero.

The 4 long-lived blocks, for their part, are **intact**: memory is not
corrupted, it is simply wasted.

**This is the technical lock to break.** And the reference number is simple:

> **99 iterations.** After optimization, this same loop must reach 10,000.

---

## 5. The limits revealed by these two experiments

This section is the heart of the report. It separates two things that are too
often confused: the limits **of the kernel**, which the tests brought to light,
and the limits **of the tests themselves**, that is, everything they do not
prove.

### 5.1 Kernel limits brought to light

#### Limit 1: the memory reuse rate is zero

Experiment 2 quantifies it unambiguously. Over 99 frees of a 1 KiB block,
**zero bytes** were given back to the heap. This is not a low yield, it is a
zero yield.

The consequence can be stated simply: **the total amount of memory a program
can allocate over its whole lifetime is capped at the size of the heap**,
regardless of what it frees. With a 100 KiB heap, a kernel that allocates
1 KiB per second dies in under two minutes, even if it never keeps more than
2 KiB live.

#### Limit 2: the reset cannot be used in real conditions

The allocator only recovers memory if the live-allocation counter drops back
to **zero**, that is, if absolutely everything is freed at the same moment.

Experiment 1 had to cause this situation artificially **13 times**, by freeing
all its blocks. A real kernel cannot do that: the shell keeps its input buffer,
the scheduler keeps its task structures, the drivers keep their queues.
**There will always be at least one live allocation**, so the reset will never
happen.

The 13 exhaustions are therefore not good news, they measure the trick that was
needed for the test to survive.

#### Limit 3: allocation failure remains fatal on the standard path

`try_alloc` does return an error, and that is what allowed both experiments to
finish cleanly. But it is a function added for the tests.

Rust's normal path, the one used by `Box`, `Vec` or `String`, goes through the
global allocator, which returns a null pointer, which triggers a
**kernel panic**. In other words: **any ordinary allocation that happens after
the heap is exhausted stops the system**. The kernel has no degradation
strategy.

#### Limit 4: fragmentation cannot be measured today

The protocol asks for fragmentation to be tracked. That is impossible as things
stand, for an amusing reason: **a pointer allocator that only moves forward does
not fragment**, it wastes. There are no holes between blocks, only a consumed
area and an untouched area.

Fragmentation will only become a measurable value **after** the first
optimization cycle, once a list of free blocks exists. The metric will then have
to be added, otherwise a measured problem will be replaced by an invisible one.

#### Limit 5: the memory actually live is not known

The allocator's `used` counter measures **how far the pointer has moved**, not
the sum of the blocks actually live. In experiment 2, it shows 101,632 bytes at
the end of the test while **only 256 bytes** were actually used by the
4 long-lived blocks.

As long as this distinction is not instrumented, no statement of the form "the
kernel consumes X bytes" can be defended.

#### Limit 6: the heap is fixed and tiny

100 KiB is hard-coded, with no way to grow it at run time. This limit is
independent of the allocator: even a perfect one would stay bound by this
ceiling. Experiment 2 therefore does not only measure a weakness of the
algorithm, it also measures a sizing choice.

#### Limit 7: page table frames are never given back

Discovered while building the harness, and confirmed by the page cycle test:
the first mapping of a new address range consumes **3 page table frames** that
never come back when unmapping. It is a leak one level below the heap, which
will concern experiment 4.

### 5.2 Limits of the experiments themselves

What these two tests **do not prove**, and what it would be dishonest to present
as established.

#### Limit A: nothing is proven under concurrency

Both experiments run **single-task, with timer interrupts masked**. Yet the
allocator is protected by a spinlock, so it is designed for concurrent use. This
lock has **never been put to the test**: no reentrancy from an interrupt
handler, no race between two tasks.

That is precisely the purpose of experiment 5, and its "several tasks" half
will remain impossible as long as the scheduler does not perform real context
switches.

#### Limit B: only one sequence was tested

The seed is fixed, which makes the results reproducible. That is intended, but
the flip side is direct: **one tested sequence does not mean there are no
bugs**. The 10,000 operations explore one path among an infinite number.

A more complex allocator, for example a linked-list one, will have edge cases
that this single sequence can easily miss. The test will then have to be
replayed with several seeds.

#### Limit C: one-byte overflows are not detected

The pattern is only checked **inside** each block. A one-byte write just before
or just after a block would not be seen, unless it happens to overwrite a
neighbor's pattern. Canary bytes on either side of each allocation are missing.

#### Limit D: the covered range is narrow

| Parameter | Tested | Not tested |
|---|---|---|
| Block size | 8 to 512 bytes | beyond 512 bytes, in particular blocks larger than a page |
| Alignment | 1 to 64 bytes | 128 bytes and beyond |
| Live blocks | 32 at most | thousands of live blocks |
| Duration | 10,000 operations | holding up over hours |

Large allocations are precisely the ones that put a free-block list in
difficulty. They will have to enter the tested range at the time of the first
optimization cycle.

#### Limit E: the timings allow no fine conclusion

The cycle counter is emulated by QEMU, without hardware acceleration. The gap
between two identical runs reaches **15%**.

In practice: a performance gain below 20% **cannot be claimed** on the basis of
cycle counts alone. And no per-operation latency or worst-case measurement is
possible today.

#### Limit F: the experiment 1 scenario hides the real capacity

To hold 10,000 operations on a 100 KiB heap, experiment 1 frees everything as
soon as it runs out of space. It therefore **works around** the limit it runs
into.

The 13 exhaustions are an artifact of this choice: with larger blocks or a
wider window of live blocks, that number would change. This figure measures the
scenario, not the kernel. **The only figure that measures the kernel is the one
from experiment 2: 99.**

### 5.3 What these limits require for the next steps

| Limit | What it requires before or during the optimization cycles |
|---|---|
| Zero reuse rate | This is the target: bring experiment 2 from 99 to 10,000 |
| Live memory unknown | Add a counter of the sum of live blocks, separate from the pointer |
| Fragmentation not measurable | Add the metric together with the free-block list |
| Fatal failure on the standard path | Decide whether the kernel must survive running out of memory, and test it |
| No proof under concurrency | Experiment 5, then a real context switch in the scheduler |
| A single sequence | Replay with several seeds for non-regression |
| Unreliable timings | Average several runs, and rely first on the deterministic values |
| Narrow range | Extend to large blocks and high alignments |

---

## 6. Reliability of the measurements

| Value | Reproducible? | Comment |
|---|---|---|
| Number of errors | **yes**, 0 across the three runs | fixed seed |
| Heap exhaustions | **yes**, 13 across the three runs | deterministic |
| Iterations held | **yes**, 99 across the three runs | deterministic |
| Memory used | **yes**, 101,632 B across the three runs | deterministic |
| Cycles | **no**, gap of about 8 to 15% | counter emulated by QEMU |

---

## 7. Evidence of a complete run

The whole suite, 11 tests, as it appears when running `cargo test`:

![Complete test suite](images/suite-complete.png)

The raw output of the three runs is kept in `logs/exp1-exp2-runs.log`.

> The images above are a faithful rendering of this console output, formatted
> for readability. The log file is their source.

### Reproducing these measurements

```
cd POC/ferrum_Poc_adaptative_sheduller
cargo test
```

---

## 8. Conclusion and next steps

**Established:**

- the allocator is correct: 0 errors over 10,000 operations;
- its limit is measured, quantified and reproducible: 99 iterations instead of 10,000;
- the protocol can be replayed by any team member with a single command.

**Next steps:**

| Step | Content |
|---|---|
| Experiment 3 | Exhaust a bounded reserve, check the explicit failure and the recovery |
| Experiment 4 | Cycle of page allocation, mapping, writing, unmapping, freeing |
| Experiment 5 | Replay everything with interrupts enabled |
| Optimization cycle 1 | A single change to the allocator, then new measurements |
| Optimization cycle 2 | Same, starting again from the measurements of cycle 1 |

**Lead for the first cycle, to be confirmed by measurement:** replace the
pointer allocator with a linked list of free blocks. It is the simplest solution
that meets the criterion "freed memory remains reusable", which matches the
principle chosen in the protocol: prefer the simplest solution that meets the
criteria.

---

## Appendix: side findings

These four defects were discovered while building these experiments. They are
not part of the protocol, but they have been fixed.

| Defect | Consequence | Status |
|---|---|---|
| SSE2 enabled in the target although the kernel never enables SSE | Invalid instruction at boot, triple fault hidden by QEMU's reboots | fixed |
| The test runner wrote 33 instead of 0x10 to the exit port | Every test was counted as a failure | fixed |
| PIC masks written without disabling interrupts | Deadlock: the interrupt handler tries to take a lock that is already held | fixed |
| `allocations -= 1` without protection | Overflow and kernel panic on one free too many | fixed |
