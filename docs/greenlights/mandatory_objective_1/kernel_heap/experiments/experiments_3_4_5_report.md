# Report of experiments 3, 4 and 5 on the memory allocator

> Follow-up to the report of experiments 1 and 2. These three experiments
> complete the baseline ("before") measurements for the objective **Measure and
> optimize memory performance**.
> Run on 19 October 2026 on `POC/ferrum_Poc_adaptative_sheduller`.
> No optimization has been applied yet.

---

## 0. Summary: each test and its result

| Test | What it checks | Result |
|---|---|---|
| **Experiment 3**, fill the heap with 1 KiB blocks until refusal, free everything, start again three times | Explicit failure without corruption, then recovery possible | **Passed, with a condition.** 100 blocks each round, complete recovery, 0 errors. But recovery requires freeing everything, which a real kernel will never do. |
| **Experiment 4**, 500 cycles of page allocation, mapping, writing, unmapping and freeing | Correct translations and no lost pages | **Passed, with a fixed cost.** 0 frames lost, 0 translation errors. But the 3 page table frames of the first mapping never come back. |
| **Experiment 5**, replay 10,000 allocations and 200 page cycles with the timer active | No deadlock and data preserved | **Passed, but lightly exercised.** 0 corruption, only 8 to 10 interrupts, and the timer handler does not allocate. |
| **Experiment 5**, "several tasks" part | The same with several tasks | **Impossible.** The scheduler simulates tasks, without context switches. |
| **Isolation**, one bootable image per experiment | Results no longer depend on the execution order | **Done.** The five experiments each boot a fresh kernel, identical results. |

**Of the protocol's five experiments, only one fails: the second.** It is the
one that defines the optimization work ahead.

---

## 1. What these three experiments must establish

| Experiment | What it must check |
|---|---|
| **3**, exhaust a bounded reserve with an allocation API that can fail, then free and start again | Explicit failure without corruption, then recovery possible |
| **4**, repeat page allocation, mapping, writing, unmapping and freeing | Correct translations and no unexplained page losses |
| **5**, replay the tests with interrupts enabled, then with several tasks once the scheduler allows it | No deadlock and data preserved |

Experiment 3 tests the behavior **at the limit**. Experiment 4 goes down one
level, below the heap, to physical pages. Experiment 5 checks that everything
above stays true when the hardware interrupts the kernel.

---

## 2. Measurement environment

Identical to that of experiments 1 and 2, frozen in
`POC/ferrum_Poc_adaptative_sheduller/test_environment.md`.

| Item | Value |
|---|---|
| Rust | `nightly-2026-01-15` |
| `bootimage` | 0.10.3 |
| `bootloader` | 0.9.34 |
| QEMU | 11.1.0, without hardware acceleration |
| Heap | 100 KiB |
| Physical frames available | 30,887 at the start of the experiments |
| Command | `cargo test` |

---

## 3. Experiment 3, exhaustion and recovery

### 3.1 Protocol

- Allocate **1 KiB** blocks with `try_alloc`, which returns an error instead of panicking, until the allocator refuses.
- On each allocation, check the alignment, the absence of overlap, and fill the block with a pattern specific to the current round.
- On refusal, check that **all already-allocated blocks are intact**, then try a small 8-byte allocation to confirm that the refusal is stable and not random.
- Free everything, then **start again for three full rounds**.
- Recovery is judged complete if the three rounds reach the **same capacity**.

### 3.2 Results

![Experiment 3, three runs](images/experience-3.png)

| Run | Round 1 capacity | Round 2 capacity | Round 3 capacity | Errors | Cycles |
|---|---|---|---|---|---|
| 1 | 100 blocks | 100 blocks | 100 blocks | **0** | 494,001,274 |
| 2 | 100 blocks | 100 blocks | 100 blocks | **0** | 508,222,813 |
| 3 | 100 blocks | 100 blocks | 100 blocks | **0** | 383,021,659 |

### 3.3 Interpretation

**The failure is explicit and clean.** The allocator refuses without panicking,
no already-allocated block is corrupted by the refusal, and the refusal repeats
consistently as long as nothing is freed.

**Recovery is complete**, but under a condition that is exactly the defect
measured in experiment 2: **absolutely everything** must be freed. The three
rounds reach 100 blocks, which confirms that the reset does give back the whole
heap.

The figure of 100 blocks is consistent: 100 × 1 KiB = 102,400 bytes, the exact
size of the heap. The allocator therefore wastes **nothing** on metadata, which
is the only real strength of a pointer allocator.

> **To keep in mind for the optimization cycles:** this capacity of 100 blocks
> is a second reference figure. A linked list of free blocks will add metadata,
> so this capacity **will drop**. That is the price to pay, and it will have to
> be announced and measured.

---

## 4. Experiment 4, page cycle

### 4.1 Protocol

- One complete cycle: allocate a physical frame, **map** it to a virtual address, **write** a unique value, **read it back**, **unmap**, **free** the frame.
- **500 cycles** on the same virtual address.
- On each cycle, two translation checks:
  1. after mapping, the virtual address must translate to **the exact frame** that was just allocated;
  2. after unmapping, the address must **no longer translate at all**.
- The number of free physical frames is recorded before and after the loop. The difference must be zero.

### 4.2 Results

![Experiment 4, three runs](images/experience-4.png)

| Run | Cycles | Free frames before | After 500 cycles | Lost | Translation errors |
|---|---|---|---|---|---|
| 1 | 500 | 30,887 | 30,887 | **0** | **0** |
| 2 | 500 | 30,887 | 30,887 | **0** | **0** |
| 3 | 500 | 30,887 | 30,887 | **0** | **0** |

### 4.3 Interpretation

**The translations are correct and no page is lost.** Over 500 cycles, the
virtual address always points to the right physical frame, and to nothing after
unmapping. The free frame count returns exactly to its starting point.

One detail matters: the loop is preceded by **a warm-up cycle**. This first
mapping on an untouched address range consumes **3 frames** to build the page
tables of the intermediate levels, and these 3 frames are never given back on
unmapping.

**So it is not "zero loss", it is "zero loss after a fixed cost of 3 frames per
address range"**, that is 12 KiB. As long as a kernel reuses the same ranges,
the cost stays negligible. A kernel that maps and unmaps ever-new ranges, which
a user space with real processes will do, will leak **12 KiB per range**.

Experiment 5 confirms it indirectly: it uses a different virtual address, and
the record shows `30887` frames before its page loop and `30884` after, exactly
**3 frames** consumed once and for all.

---

## 5. Experiment 5, under interrupts

### 5.1 Protocol

- **Unmask the timer** in the interrupt controller, which puts the kernel back in realistic conditions: the interrupt handler runs during the tests and advances the scheduler.
- Replay **10,000 allocations and frees** with varied sizes and alignments, with the same checks as experiment 1, but with a different seed.
- Follow with **200 page cycles** on a new address range.
- Record the number of timer interrupts that actually occurred **during** the measurement, to prove that interrupts were indeed enabled.
- A deadlock would show up as the test never finishing, detected by QEMU's maximum timeout.

### 5.2 Results

![Experiment 5, three runs](images/experience-5.png)

| Run | Operations | Timer interrupts | Scheduler ticks | Corruption | Errors |
|---|---|---|---|---|---|
| 1 | 10,200 | 8 | 10 | none | **0** |
| 2 | 10,200 | 9 | 10 | none | **0** |
| 3 | 10,200 | 8 | 10 | none | **0** |

Allocations actually performed: **5,211** across the three runs, none refused.
The rest of the 10,000 iterations are the randomly drawn frees.

### 5.3 Interpretation

**No deadlock, no corruption.** The test finishes, the patterns are intact, the
page cycles stay neutral, and the counters show that the timer did interrupt
the kernel during the measurement.

Two important caveats, which prevent us from drawing more than what is written:

**First caveat: 8 interrupts is not a serious test.** The timer ticks at about
18 Hz, so only a handful of times during the test. The probability that an
interrupt falls exactly while an allocator lock is held stays low. The absence
of deadlock is a good sign, not proof that there is no race.

**Second caveat: the interrupt handler does not allocate.** The function called
by the timer, `scheduler::tick`, works on fixed-size queues, without touching
the heap. The most dangerous scenario, an interrupt that allocates while an
allocation is already in progress, is therefore **never tested**. The
allocator's spinlock remains untested.

**The "several tasks" half remains impossible.** The scheduler simulates tasks:
it decrements work counters in queues, with no per-task stack and no context
switch. No user code actually runs in parallel. This part of the experiment is
waiting for the scheduler to preempt for real.

---

## 6. The limits revealed by these three experiments

As in the first report, this section separates the limits **of the kernel** from
the limits **of the tests themselves**.

### 6.1 Kernel limits brought to light

#### Limit 1: recovery requires a total reset, so it will never happen

Experiment 3 shows perfect recovery: 100 blocks, three rounds in a row. But it
gets there by freeing **everything**, which a real kernel will never do, because
the shell, the scheduler and the drivers permanently keep live allocations.

In other words, experiment 3 validates a recovery mechanism that is
**unreachable in production**. It is the same limit as experiment 2, seen from
the other end: where experiment 2 measured the waste, experiment 3 measures the
price of the only way out.

#### Limit 2: a single live allocation is enough to kill the heap, and it has been demonstrated

This limit was not planned in the protocol: it appeared when running the full
series.

The test harness kept a list of recovered frames **allocated on the heap**. A
single, tiny allocation, permanently live. Consequence: after experiment 4, the
live-allocation counter never dropped back to zero, so the reset no longer
happened, so experiment 5 exhausted the heap and then failed with **9,252
refused allocations**. The following tests, which used `Box`, panicked in turn
with "memory allocation of 8 bytes failed".

The fix was to replace this list with a fixed-size array, without the heap. But
the lesson goes beyond the harness: **in this kernel, a single long-lived data
structure makes the heap permanently non-renewable**. This is not a laboratory
hypothesis, it is what just happened.

#### Limit 3: the fixed cost of 3 frames per virtual address range

Measured by experiment 4, and confirmed by experiment 5 on another address. The
page tables built on the first mapping are never recovered.

Today, with two ranges in use, this represents 24 KiB, which is negligible
against 30,887 available frames. The day the kernel loads real processes, each
with its own ranges, this cost will become a leak proportional to the number of
processes created.

#### Limit 4: the allocator's lock is still untested

Experiment 5 cannot exercise it, since the timer handler does not allocate. The
kernel therefore has **no proof** that its allocator behaves correctly if an
interrupt arrives in the middle of an allocation.

This limit is all the more serious because a deadlock of this kind was already
encountered while building the harness, on the interrupt controller: writing
the masks without disabling interrupts freezes the machine. The same lock
pattern exists in the allocator.

#### Limit 5: the kernel does not survive running out of memory on the standard path

Already identified in the first report, but here **actually observed**: when the
heap was exhausted by experiment 5, the first `Box` of the next test caused a
kernel panic. `try_alloc` protects the tests, not the system.

### 6.2 Limits of the experiments themselves

#### Limit A: the experiments were not isolated; this is fixed

This was the most important limit of this series, and we found it the hard way.
The five experiments ran in **the same kernel, on the same heap, with no reboot
between them**. Experiment 5 did not fail because of its own scenario, but
because of an allocation left live by experiment 4.

**Fix applied:** each experiment became a standalone integration test, in
`tests/experiment_1.rs` to `tests/experiment_5.rs`. The kernel was turned into a
library, and each experiment produces **its own bootable image**. `cargo test`
therefore boots seven distinct machines: one for the capability tests, and one
per experiment, each on a fresh heap.

See section 8.1 for the measurements after isolation.

#### Limit B: experiment 3 measures a capacity, not a resilience

It fills the heap with blocks that are **all identical**, 1 KiB each. The result
of 100 blocks is therefore a division, not a discovery.

A stress test would do the opposite: heterogeneous sizes, to observe the
behavior at the precise moment the heap fills up. That is when real allocators
fragment and fail early, and that moment is not explored.

#### Limit C: experiment 4 tests only one virtual address

The 500 cycles reuse the same page. The page tables are therefore already
built, and the really interesting case, where each cycle uses a new range, is
run **only once**, during the warm-up.

The "zero loss" result is therefore true for a kernel that recycles its
addresses, and says nothing about a kernel that keeps discovering new ones.

#### Limit D: experiment 5 does not create real concurrency

Eight interrupts over a test of a few hundred milliseconds, and a handler that
does not allocate. The collision window is so narrow that the absence of
problems proves almost nothing.

For this experiment to carry weight, the timer frequency would have to be
increased, the interrupt handler would have to allocate, and a real context
switch would be needed.

#### Limit E: no measurement covers long durations

The longest experiment lasts a few hundred simulated milliseconds. Nothing
covers holding up over hours, even though that is precisely the scale at which a
slow leak becomes visible.

#### Limit F: timings still cannot be used finely

Same finding as for experiments 1 and 2: the cycle counter is emulated, and the
gap between identical runs reaches 20% on experiment 3 (383 million versus
508 million cycles). Only the deterministic counters can be trusted.

### 6.3 What these limits require for the next steps

| Limit | What it requires |
|---|---|
| Experiments not isolated | **Done**: one bootable image per experiment |
| One live allocation kills the heap | This is the target of the first optimization cycle |
| 3 frames per virtual range | Recover page tables on unmapping, or accept it and document it |
| Allocator lock untested | Make the interrupt handler allocate in a dedicated test |
| Panic when out of memory | Decide on a degradation strategy and test it |
| Capacity measured with identical blocks | Add a scenario with heterogeneous sizes before optimizing |
| A single virtual address in experiment 4 | Add a scenario with new ranges |
| Unreliable timings | Rely on the deterministic counters |

---

## 7. Reliability of the measurements

| Value | Reproducible? | Value |
|---|---|---|
| Capacity per round, experiment 3 | **yes**, across the three runs | 100 / 100 / 100 |
| Errors, the three experiments | **yes** | 0 |
| Frames lost, experiment 4 | **yes** | 0 |
| Translation errors, experiment 4 | **yes** | 0 |
| Allocations performed, experiment 5 | **yes** | 5,211 |
| Interrupts during experiment 5 | **no**, 8 or 9 | depends on execution speed |
| Cycles | **no**, up to a 20% gap | counter emulated by QEMU |

---

## 8. Isolating the experiments

After the measurements above, limit A was removed: each experiment now boots its
own kernel.

| Before | After |
|---|---|
| One kernel, one heap, five experiments in a row | Five kernels, five fresh heaps |
| The execution order could change the results | Each result is independent of the others |
| A live allocation in one broke the following ones | Impossible, the kernel reboots between each |

### 8.1 Measurements after isolation

![Isolation, one bootable image per experiment](images/isolation-une-image-par-experience.png)

| Experiment | Measurement | Before isolation | After isolation |
|---|---|---|---|
| 1 | Errors, exhaustions | 0, 13 | **0, 13** |
| 2 | Iterations held | 99 | **99** |
| 3 | Capacity per round | 100 / 100 / 100 | **100 / 100 / 100** |
| 4 | Frames lost over 500 cycles | 0 | **0** |
| 5 | Corruption under interrupts | none | **none** |

All the deterministic values are **identical**, across the three runs. This is
the expected result, and it retroactively validates the previous measurements:
the contamination existed, but it had not distorted the published figures, it
only threatened those to come.

Only one record changes, and that is normal: the number of free physical frames
goes from 30,887 to 30,939, because each experiment now boots a kernel that has
not yet consumed frames for the others.

### 8.2 Running a single experiment

```
cargo test --test experiment_2
```

---

## 9. Evidence of a complete run

The whole suite, **14 tests**, as it appears when running `cargo test`:

![Complete suite, 14 tests](images/suite-complete-14-tests.png)

The raw output of the three runs is kept in `logs/exp3-exp4-exp5-runs.log`.

> The images above are a faithful rendering of this console output, formatted
> for readability. The log file is their source.

### Reproducing these measurements

```
cd POC/ferrum_Poc_adaptative_sheduller
cargo test
```

---

## 10. Summary of the five experiments

| Experiment | Verdict | Reference figure |
|---|---|---|
| 1, sequence of 10,000 operations | correct | 0 errors |
| 2, long-lived versus short-lived allocations | **failing** | 99 iterations out of 10,000 |
| 3, exhaustion and recovery | correct, with a condition | 100 blocks, complete recovery |
| 4, page cycle | correct, with a fixed cost | 0 lost, 3 frames per range |
| 5, under interrupts | correct, lightly exercised | 0 corruption, 8 interrupts |

**The protocol is complete.** The "before" measurements are established, and only
one experiment fails: the second. It is the one that defines the optimization
work.

**Next steps:**

| Step | Content |
|---|---|
| Optimization cycle 1 | A single change to the allocator, then new measurements on the five experiments |
| Optimization cycle 2 | Same, starting again from the measurements of cycle 1 |

**Lead for the first cycle, to be confirmed by measurement:** replace the
pointer allocator with a linked list of free blocks. The quantified goal is
twofold: bring experiment 2 from 99 to 10,000 iterations, **without** degrading
experiments 1, 3, 4 and 5. The capacity of 100 blocks measured by experiment 3
will drop, since metadata takes up space: this drop will have to be measured and
accepted rather than discovered after the fact.

---

## Appendix: defects discovered while building these experiments

| Defect | Consequence | Status |
|---|---|---|
| List of recovered frames allocated on the heap | Permanently prevented the allocator's reset, and made the following tests fail | fixed, replaced by a fixed-size array |
| Error counter mixing corruption and allocation refusals | Running out of memory was reported as data corruption | fixed, the two counters are separate |

These two defects were in the test harness, not in the kernel. They illustrate a
simple rule: a failing test must always be understood before it is fixed,
because it sometimes measures a real problem in the system.
