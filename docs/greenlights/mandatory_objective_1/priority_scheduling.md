# Priority scheduler

## Selection policy

A priority policy selects the ready task with the highest level. The contract also defines how equal priorities, wake-ups, voluntary yields and saturation are handled. The Unix policies below provide references for comparing these choices.

- **Round Robin comparison.** Replay the same sequence with the selector from the `foundation/kernel-core/src/scheduler.rs` archive. The `resultats/qemu_*.stdout.log` logs establish the reference scope of the standalone benchmark.
- **Adaptive comparison.** The `POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs` simulator uses three queues with quanta of 2, 4 and 8 ticks. `Task::simulate_tick` measures a simulated progression. To compare a CPU execution, use the context-switch traces of the integrated image.

## Three reference approaches

| Approach | Selection rule | Consequence for FerrumOS |
| --- | --- | --- |
| Fixed priorities and FIFO, inspired by `SCHED_FIFO` | Select the head of the non-empty queue with the highest priority. At equal priority, a woken task goes to the end of the queue and a voluntary yield puts the task back at the end of the queue. | An explicit order without a quantum makes the rule testable in the portable layer. A ready low-priority task can wait indefinitely. |
| Fixed priorities with a quantum, inspired by `SCHED_RR` | Keep the same order between levels and rotate the tasks of the same level when their quantum expires. | Sharing the CPU between tasks of the same priority requires tracking execution time. Lower-priority tasks can still be left waiting. |
| Computed priorities for time sharing, inspired by FreeBSD's ULE | Estimate interactivity from voluntary sleep time and execution time. This score feeds into the priority computation of time-sharing tasks. | Consider this approach if shell responsiveness and background task progress become measured criteria. It requires additional execution data. |

Primary sources. [Linux man-pages 6.19, sched(7), sections SCHED_FIFO and SCHED_RR](https://man7.org/linux/man-pages/man7/sched.7.html). [Jeff Roberson, ULE, BSDCon 2003, sections 3.2–3.4](https://papers.freebsd.org/2003/BSDCon/jeff-ule_scheduler.files/jeff-ule_scheduler-paper.pdf).

## Proposed architecture decision

**Status of the described policy.** Proposal. Record the chosen rule and the validation results in the decision register.

**Proposal.** Adopt a strict fixed priority with FIFO order between tasks of the same level. For the first trial, use three levels named `High`, `Normal` and `Low`, in that order, and a fixed total capacity `N`. The priority is set at registration. A newly runnable task joins the end of its level's queue. Selection looks at the head of the best queue and leaves it in place. A voluntary yield moves the task to the end of the queue. The executor removes blocked or finished tasks. A blocked task joins the end of its queue when it becomes runnable again.

**Rationale and limit.** The rule lets us compare the choices on a reproducible sequence of events, with the PoC's fixed capacity and unique identifiers. A continuous high-priority load can starve the lower levels of CPU. A task that stays at the head can also delay its peers. Revisit the discipline if the integration traces show waiting times incompatible with the needs of the shell or the background tasks.

**Scope.** The portable policy chooses a `TaskId` among the runnable tasks. The executor manages states, synchronization and the context switch. The timer counts its ticks. The context-switch counter changes after an effective switch. The x86_64 integration will have to set the re-evaluation points and the preemption conditions. The adaptive prototype serves as the reference for queue and event handling. When wiring it in, handle insertion refusals explicitly, in particular when a destination queue is full.

## Acceptance scenarios to run

| ID | Setup | Expected result |
| --- | --- | --- |
| S01 | Empty list, then a registration attempt with zero capacity. | Selection returns `None` and the registration is refused. |
| S02 | Register `A` at low priority, `B` at normal, `C` at high. | Selection returns `C`. After removing `C`, selection returns `B`, then `A` after removing `B`. |
| S03 | Register `B` then `A` at the same level. Call selection twice. | `B` on both calls. After `B` yields, selection returns `A`. |
| S04 | Register `A` then `B` at the same level. Remove `A` to simulate blocking, then register it again. | `B` stays at the head. `A` becomes selectable again after `B` leaves. |
| S05 | Register `A` at high priority, then try to register the same `A` at low. Fill the total capacity `N` and try to add an absent identifier. | The duplicate is refused, then the addition is refused for capacity reached. Size and order are kept after each refusal. |
| S06 | Keep a high task and a low task eligible over several decisions. Remove the high one. | The high one is chosen on every call until it is removed. The low one is then selected. |
| S07 | On the integrated image, record a tick, a selection without a switch, then an effective context switch. | The traces distinguish the three events. Only the switch increments the context-switch counter. |

## Recording the results

Replay the same task arrivals on the reference rotation and on the proposed policy. Record the returned identifiers, the tested revision and the results of S01 to S06. Once the executor is wired in, keep the QEMU traces of S07 and the version of the integrated image separately. Carry the validated rule, the re-evaluation points and the links to the evidence over to the architecture decision and the T02/T04 sheets.

[Decision register](../objecitf_obligatoire_2/md/registre_decisions.md) · [Test strategy](../objecitf_obligatoire_2/md/strategie_de_tests.md)

## Proposed implementation in the repository

**Isolate the portable selection.** The example uses `foundation/kernel-core/`, matching the workspace of the reference benchmark. A PR on the policy can be limited to the library and its host tests. List the calls to the selector before changing its interface.

| Location | Expected work |
| --- | --- |
| `foundation/kernel-core/Cargo.toml` | Declare the Rust 2021 library with no dependencies. |
| `foundation/kernel-core/src/lib.rs` | Declare `no_std`, forbid `unsafe` and export the `scheduler` module. |
| `foundation/kernel-core/src/scheduler.rs` | Add the selection contract, the priority type, the errors and the module's tests. |
| `POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs` | Review the `spawn`, `tick` and `snapshot` calls. They serve as landmarks for the integration PR. The prototype runs `Task::simulate_tick` on three queues and measures its simulated events. |
| `POC/ferrum_Poc_adaptative_sheduller/src/interrupts.rs` | Examine the `scheduler::tick()` call in the timer handler and the acknowledgement. Document the chosen order before any hardware change. |

### Contract of the first increment

The capacity `N` is global and fixed at compile time. The first `len` slots hold the eligible tasks in order of registration or re-registration. The following ones are free. Each `TaskId` appears only once. The numeric value `0` corresponds to the `High` level, which comes before `Normal` and then `Low`. A duplicate identifier or a full queue returns an error and keeps the state. For `N = 0`, a registration fails and selection returns `None`.

The array keeps the FIFO order at each level. `min_by_key` returns the first element when the minimum keys are equal. Selection keeps the order. Removal shifts the remaining slots. On a wake-up, `register` adds the task at the end of the array. A voluntary yield moves the task to the end of the array and keeps its level. With a high task continuously ready, a low task can be left waiting. The selection, removal and yield operations go through at most `N` elements. Record this limit and measure the cost before any call from an interrupt path. [Rust documentation of `min_by_key`](https://doc.rust-lang.org/core/iter/trait.Iterator.html#method.min_by_key)

### Starter files to copy into the branch

In `foundation/kernel-core/Cargo.toml`.

```toml
[package]
name = "ferrumos-kernel-core"
version = "0.1.0"
edition = "2021"
```

In `foundation/kernel-core/src/lib.rs`.

```rust
#![no_std]
#![forbid(unsafe_code)]

pub mod scheduler;
```

In `foundation/kernel-core/src/scheduler.rs`. Keep any other modules of the library if they exist in the branch.

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskId(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Priority {
    High = 0,
    Normal = 1,
    Low = 2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterError {
    Duplicate,
    Full,
}

#[derive(Clone, Copy)]
struct ReadyTask {
    id: TaskId,
    priority: Priority,
}

/// List with a global capacity N, in FIFO order within each priority.
pub struct PriorityScheduler<const N: usize> {
    ready: [Option<ReadyTask>; N],
    len: usize,
}

impl<const N: usize> Default for PriorityScheduler<N> {
    fn default() -> Self {
        Self {
            ready: [None; N],
            len: 0,
        }
    }
}

impl<const N: usize> PriorityScheduler<N> {
    /// Adds a task at the end of the queue and keeps the state on error.
    pub fn register(&mut self, id: TaskId, priority: Priority) -> Result<(), RegisterError> {
        if self.index_of(id).is_some() {
            return Err(RegisterError::Duplicate);
        }
        if self.len == N {
            return Err(RegisterError::Full);
        }
        self.ready[self.len] = Some(ReadyTask { id, priority });
        self.len += 1;
        Ok(())
    }

    /// Returns the identifier of the next eligible task without changing the queue.
    pub fn select_next(&self) -> Option<TaskId> {
        self.ready[..self.len]
            .iter()
            .flatten()
            .min_by_key(|task| task.priority)
            .map(|task| task.id)
    }

    /// Removes the task after it blocks or finishes. Returns false if it is absent.
    pub fn remove(&mut self, id: TaskId) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        self.ready.copy_within(index + 1..self.len, index);
        self.len -= 1;
        self.ready[self.len] = None;
        true
    }

    /// Moves the yielding task to the end of its priority.
    pub fn yield_now(&mut self, id: TaskId) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        let task = self.ready[index];
        self.ready.copy_within(index + 1..self.len, index);
        self.ready[self.len - 1] = task;
        true
    }

    fn index_of(&self, id: TaskId) -> Option<usize> {
        self.ready[..self.len]
            .iter()
            .position(|slot| slot.is_some_and(|task| task.id == id))
    }
}
```

Add these first tests at the bottom of the same file. Continue with scenarios S01 to S06 of the main sheet.

```rust
#[cfg(test)]
mod tests {
    use super::{Priority, PriorityScheduler, RegisterError, TaskId};

    #[test]
    fn higher_priority_preserves_fifo_of_other_tasks() {
        let mut scheduler = PriorityScheduler::<3>::default();
        let first = TaskId(2);
        let second = TaskId(1);
        let urgent = TaskId(3);
        assert_eq!(scheduler.register(first, Priority::Normal), Ok(()));
        assert_eq!(scheduler.register(second, Priority::Normal), Ok(()));
        assert_eq!(scheduler.select_next(), Some(first));
        assert_eq!(scheduler.register(urgent, Priority::High), Ok(()));
        assert_eq!(scheduler.select_next(), Some(urgent));
        assert!(scheduler.remove(urgent));
        assert_eq!(scheduler.select_next(), Some(first));
        assert_eq!(scheduler.select_next(), Some(first));
        assert!(scheduler.yield_now(first));
        assert_eq!(scheduler.select_next(), Some(second));
    }

    #[test]
    fn capacity_and_duplicate_failures_preserve_the_queue() {
        let mut scheduler = PriorityScheduler::<1>::default();
        let existing = TaskId(1);
        let rejected = TaskId(2);
        assert_eq!(scheduler.register(existing, Priority::Low), Ok(()));
        let duplicate = scheduler.register(existing, Priority::High);
        assert_eq!(duplicate, Err(RegisterError::Duplicate));
        assert_eq!(scheduler.register(rejected, Priority::High), Err(RegisterError::Full));
        assert_eq!(scheduler.select_next(), Some(existing));
        assert!(scheduler.remove(existing));
        assert_eq!(scheduler.select_next(), None);
        assert_eq!(scheduler.register(rejected, Priority::High), Ok(()));
        assert_eq!(scheduler.select_next(), Some(rejected));
    }

    #[test]
    fn zero_capacity_has_no_eligible_task() {
        let mut scheduler = PriorityScheduler::<0>::default();
        assert_eq!(scheduler.select_next(), None);
        assert_eq!(scheduler.register(TaskId(1), Priority::Low), Err(RegisterError::Full));
        assert!(!scheduler.remove(TaskId(1)));
        assert!(!scheduler.yield_now(TaskId(1)));
    }
}
```

### PR checks and standards

In `foundation/kernel-core/`, with Rust, rustfmt and Clippy installed. Use the Rust version validated by the team. The archived campaign used Rust 1.90.0. The commands below apply to the portable library.

```sh
rustc --version
cargo fmt --all
cargo fmt --all -- --check
cargo check --offline
cargo test --offline
cargo clippy --offline --all-targets -- -D warnings
```

Apply the repository's T16 proposal. Name types in `UpperCamelCase`, functions in `snake_case` and constants in `SCREAMING_SNAKE_CASE`. Document the priority order and the capacity contract. Reserve `Result` for failures and `Option` for an expected absence. Stay `no_std` in the library. In the hardware layer, justify each `unsafe` with a `SAFETY` comment stating the precondition. Have the rule, the failure scenarios and the impact on callers reviewed. Archive the revision, the toolchain, the command and its result. [Rust standards proposed by FerrumOS](../objecitf_obligatoire_2/md/normes_rust.md)

### Wiring to the CPU in a separate PR

1. Choose the target PoC with the team. Plug the library in as a local dependency once the host tests are validated. The executor owns the states, the contexts and the synchronization. Have it call the selector at the points defined with the team, for example when a task blocks, finishes or yields voluntarily.
2. On each wake-up, re-register the task at its level. Handle `Full` and `Duplicate` at the call site. For a reinsertion in the simulator, make sure the task stays accounted for if the destination is full. Then choose the re-evaluation mechanism when a new high task arrives. The IRQ path and its acknowledgement require a dedicated review.
3. In the telemetry, distinguish `tick`, the selected `TaskId` and the context actually switched. A selection counter measures a decision. The context-switch counter advances after the switch. Prepare scenario S07 with serial traces of these three events. The CPU evidence depends on the integration of the executor.
4. From `POC/ferrum_Poc_adaptative_sheduller/`, on the Garuda or Arch environment set up according to the README, use `make build`, then `make run` for the VGA display. `make run-serial` starts QEMU without a window and exposes the serial port. Add serial instrumentation in the integration PR so that this mode can provide the S07 traces.

Attach the architecture decision, the selection traces and the results of the portable tests to the PR. Tie the QEMU traces to the revision of the tested image. [Linux `sched(7)` manual for the FIFO discipline](https://man7.org/linux/man-pages/man7/sched.7.html)
