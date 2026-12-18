# 09 · Integration and before / after measurements

> **Mandatory objective 1**, deliverables "Proof of integration: commit or merge, demonstration, tests" and "Before and after measurements on the success criteria".
> Integration done on 12 November 2026 (Elias Lebrun). Committed in `18fd351` on the `obj1/heap-allocator` branch, **not yet merged**: the "commit / merge" evidence will be the PR link once it has been reviewed (see §6).
>
> Technical terms: see the [glossary](glossary.md).

## 1. What was integrated

In plain words, the integration consisted of:

- **Replacing the way the kernel manages its memory reserve.** The old allocator, which never reused returned memory, gives way to the linked list chosen in [note 08](08_decision_note.md). The rest of the kernel did not have to change anything: it asks for and gives back memory exactly as before.
- **Sharing a single code base between the measurements and the kernel.** The allocators live in a small library, `ferrum_alloc`, used both by the measurement benchmark and by the kernel. What was measured is therefore exactly what runs.
- **Keeping the old behavior replayable.** A build option rebuilds the October kernel, to redo the "before" measurement whenever needed.
- **Making memory observable.** The kernel can now tell how much memory it really uses and how fragmented it is (criterion C7).
- **Adding a test.** Experiment 6 checks that memory returned in small pieces can be used again for large pieces.
- **Preventing a step backward.** The automatic checks now fail if someone puts back an allocator that does not meet the criteria. Replaying the old allocator makes them fail on 3 rules (§4).

The file-by-file detail, evidence of what changed in the code, is in the [appendix](#appendix--changed-files-in-detail). The technical words are explained in the [glossary](glossary.md).

## 2. What the integration replaces and makes possible

- **Replaces** the pointer allocator, which only gave memory back once everything was freed.
- **Makes possible** a kernel that runs for a long time: the total amount allocated is no longer capped by the heap size. With the bump, 100 KiB allocated in total (even if freed) was enough to stop the kernel.
- **Makes observable** the memory actually live (`live_bytes`) and the fragmentation (limits 4 and 5 of the October report, criterion C7). Rayan's shell and monitor can display them.
- **Keeps the "before" replayable**: `--no-default-features --features heap-bump` rebuilds exactly the October kernel.

## 3. Before / after measurements on the October criteria

Before = bump (October, reproduced on 12/11). After = integrated linked list, 3 runs of the complete QEMU suite, values identical across the 3 runs.

| # | Criterion | Threshold | **Before** | **After** | Met? |
|---|---|---|---|---|---|
| C1 | exp2, iterations held | ≥ 10,000 | **99** | **10,000** | ✅ (×101) |
| C2 | exp1, exhaustions | 0 | 13 | **0** | ✅ |
| C2 | `long_run`, refusals over 100,000 operations (host benchmark) | 0 | 2,058 | **0** | ✅ |
| C3 | errors, all experiments, exp1 with 6 seeds | 0 | 0 | **0** | ✅ |
| C4 | exp3, capacity in 1 KiB blocks | ≥ 95 | 100 | **100** | ✅ (no loss) |
| C4 | exp6, 1 KiB blocks after 64 B blocks | ≥ 95 | 100 | **100** | ✅ |
| C5 | `used` after complete free (exp1, exp3, exp6) | 0 | 0 | **0** | ✅ |
| C6 | p99 per operation on the host, exp1 / `long_run` | ≤ 1,000 ns | 17–23 / 22–23 ns | **51–54 / 51–52 ns** | ✅ (20× below the threshold) |
| C7 | live memory and fragmentation exposed | yes | no | **yes** | ✅ |

exp2 "used memory" measurement: **101,632 B before, 256 B after**, exactly the 4 live 64 B blocks.

**All criteria are met.** The price shows in C6: an operation costs about 2.5 times more than with the bump (which only moved a pointer forward), while staying 20 times below the threshold.

Under QEMU, for information (cycles, ±20%): exp1 goes from 666 M to 780 M cycles at the median (+17%, within the noise). The exp2 loop costs about 11,300 cycles per iteration after (including writing 1 KiB), versus 11,700 for the bump's 99 iterations.

## 4. Evidence that it works: tests

| Level | What | Result of 12/11 |
|---|---|---|
| Unit tests (host) | 9 tests in `libs/ferrum_alloc`: reuse, alignment without loss, exhaustion, double free, capacity, profile change, fallback | 9/9 ✅ (`cargo test`) |
| Kernel tests (QEMU) | 9 capability tests + 6 experiment images | 7/7 images ✅, 3 runs |
| Non-regression guard | `baseline.json` raised to the criteria | Replaying the bump gives **❌ 3 rules violated** (`exp1.exhaustions`, `exp2.iterations`, `exp2.used_after`): CI would block a step backward. See `results/qemu/bump_run1_report.md`. |
| Decision benchmark in CI | `heap-allocator` job of `kernel-tests.yml` | to be checked on the first CI run |

## 5. Demonstration

To do at a follow-up or at the defense (2 minutes):

```sh
cd POC/ferrum_Poc_adaptative_sheduller
# Before: exp2 stops at 99
cargo test --no-default-features --features heap-bump --test experiment_2
# After: exp2 reaches 10,000
cargo test --test experiment_2
```

Expected output, before then after:

```
heap allocator: bump
	churn of 1024 B survived 99 iterations out of 10000 (102400 B heap, 4 long lived blocks)
	freed memory is reusable: no
heap allocator: linked_list
	churn of 1024 B survived 10000 iterations out of 10000 (102400 B heap, 4 long lived blocks)
	freed memory is reusable: yes
```

(Excerpts from `results/qemu/bump_run1_2026-11-12.log` and `results/qemu/linked-list_run1_2026-11-12.log`.)

A screenshot of the demonstration still has to be added to `results/` on the day it is done.

## 6. Still to do for the evidence to be complete

- [ ] PR review by another member (Rayan or Mathias), then merge into `main` → **add the PR link and the merge commit hash here**.
- [ ] First green run of `kernel-tests.yml` in CI → **add the run link**.
- [ ] Update the architecture note (T04, `MemoryReporter` contract): the memory snapshot can now come from `allocator::stats()` (`live_bytes`, `free`).

## 7. Acknowledged limits

- **No interrupt masking** while the heap lock is held: if an interrupt handler allocated, the kernel would block. None does today; to be fixed (`without_interrupts`) before allocating in a handler.
- **Single core, no real multitasking**: real concurrency is still not tested (experiment 5, limit A of the October report).
- **Linear cost** in the number of holes: the solution would not hold a workload of thousands of small, highly fragmented live blocks; the hardest scenario measured has 48 live blocks.
- **Fixed 100 KiB heap**: reuse is solved, size is not. A single request larger than 100 KiB still fails.
- **Allocation failure still fatal on the standard path** (`Box`, `Vec`): the allocator returns a null pointer, Rust calls the allocation error handler, the kernel panics. It simply happens much later.
- **The kernel measurements were made with QEMU 10.2.1**, not 11.1.0 as in October: the deterministic values are identical, cycle counts are not comparable between the two.

## Appendix · Changed files in detail

| File | Change |
|---|---|
| `libs/ferrum_alloc/` | **new**: `no_std` library with no dependencies: bump, linked list (A), fixed blocks (B/B'), shared statistics, 9 unit tests |
| `POC/ferrum_Poc_adaptative_sheduller/Cargo.toml` | `ferrum_alloc` dependency; features `heap-linked-list` (**default**), `heap-fixed-block`, `heap-bump`; `experiment_6` image |
| `POC/.../src/allocator.rs` | the global allocator becomes `Locked<KernelHeap>`; the public API (`stats`, `try_alloc`, `free`, `HEAP_START`, `HEAP_SIZE`) is unchanged, `HeapStats` gains `live_bytes`, `largest_free_block`, `rejected_frees`, `fragmentation_permille()` |
| `POC/.../src/experiments.rs` | exp1 publishes `exhaustions=` in its RECORD; **new experiment 6** (profile change) |
| `POC/.../src/testing.rs` | `Record::report_with` for extra fields |
| `POC/.../src/lib.rs` | each image prints the compiled allocator (`heap allocator: linked_list`) |
| `POC/.../tests/experiment_6.rs` | image dedicated to experiment 6 |
| `POC/.../tests/baseline.json` | **thresholds raised to the success criteria** (see §3) |
| `scripts/kernel_tests/test_results.py` | the reference runs become those of the linked list; new test: the October bump logs are now **rejected** by the baseline (12/12 tests ✅) |
| `.github/workflows/kernel-tests.yml` | also triggered by `libs/ferrum_alloc/**` and `research/heap-allocator/**`; new job that runs the unit tests and the benchmark |
| `POC/.../test_environment.md` | allocator and QEMU version updated |
