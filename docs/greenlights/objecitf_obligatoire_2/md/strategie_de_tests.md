# Test strategy and evidence

Verify the library contracts on the host, the standalone harness in QEMU x86_64 and the integrated image's critical path separately. Associate each result with the revision and environment under test. Document performance measurements in a separate protocol.

The matrix defines which checks apply to each PR based on its scope. Formatting, build and lint checks complement functional validation. Keep their logs with the test results.

## Reference results

The archived October 2026 campaign compares `foundation_avant/` with `foundation/`. The optimized version returns `None` immediately when the round-robin list is empty. Both versions pass all eight tests on macOS x86_64 through Rosetta and on the standalone QEMU x86_64 harness. The harness enters long mode and runs the same assertions. The negative control triggers a panic after the eight assertions. Formatting, Cargo checks, Clippy and the library build for `x86_64-unknown-none` also pass in the reference campaign.

| ID | Module and scenario | Acceptance criterion | Archived evidence |
| --- | --- | --- | --- |
| T01 | Memory, inconsistent snapshot | Reject usage of 17 for a capacity of 16. | 8/8 before and after on both targets |
| T02 | Memory, free space calculation | `(16, 6)` gives 10 and `(0, 0)` gives 0. | Same as T01 |
| T03 | Telemetry, separate counters | Two ticks and one reported context switch give 2 and 1. | Same as T01 |
| T04 | Telemetry, saturation | A counter at `u64::MAX` stays at that value. | Same as T01 |
| T05 | Scheduler, rotation | Select runnable tasks in the order 1, 2, 3, 1, 2, 3. | Same as T01 |
| T06 | Scheduler, empty queue and zero capacity | Selection from an empty queue returns `None`. A zero-capacity queue rejects insertion. | Same as T01 |
| T07 | Scheduler, registration errors | Reject duplicates and overflow without changing the task count. | Same as T01 |
| T08 | Scheduler, removal | Skip the removed task and allow reuse of its slot. | Same as T01 |

T01 to T08 identify test cases here. Cargo output and QEMU console `PASS` lines give the corresponding function names. The archived tests establish how round-robin selection and simulated snapshots behave. The shared prototype still needs coverage for the real allocator, hardware interrupts, context switches, preemption and user isolation.

In the Rosetta microbenchmark, the empty case fell from 61.733 to 0.463 ns per selection, measured as the median of the loop averages. Results for nonempty workloads stayed close across versions. These figures describe selection under laboratory conditions on the reference machine.

## Proposed test matrix

P0 marks a proposed blocking check before merging or enabling the component. P1 marks an extension to schedule once the interfaces and test workload stabilize.

| Priority | Level and scenario | Acceptance criterion and expected evidence |
| --- | --- | --- |
| P0 | Host, formatting, build, Clippy and T01-T08 | All checks pass. Logs identify the revision. |
| P0 | Standalone QEMU, normal run and negative control | Long mode, eight named `PASS` lines and a `passed=8 failed=0` summary with code 33. The negative control requires the deliberate panic marker, code 35 and no success summary. |
| P0 | Integrated QEMU, boot → timer → selection → task | The image reaches the kernel. A tick is processed and acknowledged. Two tasks demonstrate progress. Counters distinguish ticks from actual context switches. Keep serial output and assertions. |
| P0 | Integrated QEMU, allocation → exhaustion → free | Exhaustion returns the error defined by the contract. After release, the block can be allocated again and the memory snapshot stays consistent. Keep snapshots from before and after exhaustion and after recovery. The scheduler PoC covers this with `experiment_2` and `experiment_3` using the linked-list allocator. See [initial measurements](../../objecitf_obligatoire_1/tas_noyau/experiences/compte_rendu_experiences_3_4_5.md), [integration](../../objecitf_obligatoire_1/tas_noyau/09_integration.md) and [QEMU automation](./automatisation_tests_qemu.md). |
| P1 | Integrated QEMU, user-space fault | Once Ring 3 is available, stop the faulty task and reclaim its resources. The kernel and another task remain active. An invalid user pointer takes the expected error path. Keep the log and counters. |

For a scheduling policy, check selection order, equal priorities, progress of lower-priority tasks and saturation. Set criteria before measuring. Traces must identify simulated ticks and actual context switches.

## Execution, traceability and regressions

The proposed CI runs host checks followed by QEMU with an explicit timeout. A build error, timeout, unexpected exit code or missing serial marker fails the check. For every run, save the date, revision or SHA-256 hashes, configuration, commands, logs, exit code and result. Historical files are under `resultats/`, particularly `manifest.json`, `commandes.json` and `qemu_*.stdout.log`. The operations guide covers verification and rerun commands.

The eight passes count the cases executed. Measure critical path coverage once integration tests are in place. For each actual regression caught, record the date, broken behavior, test that caught it and fix. The deliberate panic checks the harness and its ability to report a failure.

Sources include the FerrumOS x86_64 PoC archive and its logs and manifests, `.github/workflows/ci.yml` and `POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs` in the FerrumOS repository, and the Technical Track Student Guide, Tech 4, pp. 9-11 and 20-21.

[Priority scenarios S01 to S07](../../objecitf_obligatoire_1/ordonnancement_a_priorites.md) · [QEMU guide](./exploitation_qemu.md)

## Adding a test and linking it to evidence

In a working copy of `foundation/`, create `kernel-core/tests/round_robin_capacity.rs`. This host test exercises the public contract. It checks that a rejected registration preserves queue contents and rotation. Once a task is removed, the previously rejected ID can take the vacant slot.

```rust
use ferrumos_kernel_core::scheduler::{RegisterError, RoundRobin, TaskId};

#[test]
fn accepts_previously_rejected_task_after_slot_is_freed() {
    let mut ready = RoundRobin::<2>::new();
    assert_eq!(ready.register(TaskId(10)), Ok(()));
    assert_eq!(ready.register(TaskId(20)), Ok(()));

    assert_eq!(ready.register(TaskId(30)), Err(RegisterError::Full));
    assert_eq!(ready.runnable_count(), 2);
    assert_eq!(ready.select_next(), Some(TaskId(10)));
    assert_eq!(ready.select_next(), Some(TaskId(20)));

    assert!(ready.remove(TaskId(10)));
    assert_eq!(ready.register(TaskId(30)), Ok(()));
    assert_eq!(ready.runnable_count(), 2);
    assert_eq!(ready.select_next(), Some(TaskId(30)));
    assert_eq!(ready.select_next(), Some(TaskId(20)));
}
```

From `foundation/`, run the individual test, then check the whole workspace. Save the test output with the Git SHA or source hash. When using a Cargo filter, confirm the names and count of the tests that actually ran.

```sh
cargo +1.90.0 test --locked --offline -p ferrumos-kernel-core --test round_robin_capacity
cargo +1.90.0 test --locked --offline --workspace
cargo +1.90.0 fmt --all -- --check
cargo +1.90.0 clippy --workspace --all-targets --offline --locked -- -D warnings
```

The archived harness extracts eight unit tests from `src/`. Cargo runs the file in `tests/` on the host. To use the scenario in QEMU, add its assertions to `mod tests` in `kernel-core/src/scheduler.rs` in the working harness. Update the test count and expected summaries in `run_campaign.py` to match the new manifest. The `harness/main.rs.in` template already calculates the pass count from the cases it runs. Keep the historical campaign's sources, hashes and logs for comparison.

### Acceptance record for the shared PoC

| Field | Proposed value for the first integrated scenario |
| --- | --- |
| ID and risk | `INT-TIMER-01` · Distinguish a processed tick from an executed task. |
| Setup | Revision, image hash, QEMU command, configuration and two identifiable tasks A and B. |
| Action | Boot the image. Wait for the first acknowledged tick, then for evidence that each task ran. |
| Criterion | The serial console shows initialization, tick, acknowledgment and progress markers for A and B within the agreed timeout. |
| Failure case | Remove evidence of B's progress from a test image. The check fails and retains the traces. |
| Result status | Pending execution. Add the date, result and log link afterward. |

The QEMU check combines an exit code, serial markers and a timeout. In the archived harness, code 33 requires eight `PASS` lines and a success summary. Only the negative control expects code 35 and requires the deliberate panic marker. Define the shared PoC's protocol before reusing those values. A missing or empty file, expired timeout or missing marker must fail the run.

To track critical path coverage, link each requirement to a test, its error branches and the result of an identifiable run. Keep the list of outstanding cases current, including allocation failure, IRQ handling and actual task progress. Store measured code coverage in a separate report when a compatible tool becomes available.

See [running Cargo tests](https://doc.rust-lang.org/cargo/commands/cargo-test.html) and the scripts and logs in the FerrumOS archive.
