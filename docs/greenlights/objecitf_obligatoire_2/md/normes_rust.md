# Rust standards and code quality

**T16 conventions · Rust, documentation and code review**

Apply these conventions to every Rust change. Examples from the PoCs and `ferrumos-kernel-core` illustrate contracts, unit tests and hardware integration.

## Coding rules

| Topic | Rule | What to check in review |
| --- | --- | --- |
| Formatting | Use `rustfmt` with the project's chosen Rust version. Keep the defaults until a shared need justifies custom settings. | The formatting check passes. Style fixes stay within the affected files. |
| Names and interfaces | Use `snake_case` for functions and modules, `UpperCamelCase` for types and traits and `SCREAMING_SNAKE_CASE` for constants. Name types after the concepts they represent, such as `TaskId`. | Each public item has a clear use. Units and error cases are easy to find. |
| Dependencies | Keep the portable library `no_std` and free of `unsafe` code. Adapters handle hardware details. Justify each new dependency in terms of its purpose, target support and maintenance cost. | Selection logic and contracts remain testable on the host. Hardware-specific types stay in the integration layer. |
| Errors and invariants | Use `Result` for errors the caller must handle. Reserve `Option` for expected absence, such as selection from an empty queue. Document error handling and concurrency assumptions. | Errors leave the state consistent. On the timer path, identify who handles acknowledgment and synchronization. |
| Low-level code | Wrap `unsafe` operations needed for hardware integration in small interfaces. Record the invariant in a `SAFETY` comment at each block and include a `Safety` section for each public `unsafe` function. | The reviewer can identify who establishes the preconditions and when they cease to hold. |
| Documentation | Update public contracts and examples alongside the change. Link architectural decisions to the relevant diagram or decision record. | Readers can find normal behavior, limitations and the verification command. |

The naming and documentation conventions follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html) and [Rustdoc guidance](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html).

## Checks before opening a PR

### Reference PoC in the repository

Run the formatting check in `POC/ferrumos_PoC/` with the project's Rust toolchain.

```sh
cargo fmt -- --check
```

Propagate the exit codes from `rustfmt` and Clippy in CI. Verify Clippy with the PoC's custom target and build options, then add `-D warnings`. Record the verified combination in the build documentation.

### Portable library in the evidence directory

Run these commands from `foundation/` in the extracted PoC directory with Rust, `rustfmt` and Clippy installed. The workspace README lists the same commands.

```sh
cargo fmt --all -- --check
cargo check --workspace --offline
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
```

Use `cargo fmt --all` to apply fixes before rerunning the check. Clippy treats warnings as errors on the Rust version chosen by the team. Limit any lint exception to the affected item and explain it in the code or PR. Offline options work for the archived workspace because it has no external dependencies. In later workspaces, install dependencies before running any offline checks. [rustfmt](https://github.com/rust-lang/rustfmt) · [Clippy in CI](https://doc.rust-lang.org/clippy/continuous_integration/index.html)

## Reviewing a change

1. The author describes the behavior change, the scope of the PR, the commands run and their results. Include the target and say whether results came from the host, the QEMU harness or the integrated kernel.
2. The reviewer checks the contract, errors, resource lifetimes and edge cases. In the scheduler, selecting a `TaskId` and actually switching contexts are separate events. For a memory contract change, check the caller and associated tests.
3. The author addresses feedback and adds a test when a new behavior or regression warrants it. Changes to the hardware integration path require evidence on the affected target as soon as it is available.
4. Before merging, another team member approves the PR and all required checks pass on the revision to merge. The team must confirm the rule and enable it where the repository supports it. [GitHub branch protection](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)

## Quality assessment and technical debt

For both the initial and final assessments, keep the revision, PoC or workspace, target, Rust version, command and raw log. Count compiler errors, Clippy warnings and files flagged by `rustfmt` separately. Compare the same scope using identical settings. Record any toolchain or rule changes alongside the result. If a command was skipped or its result suppressed, leave the measurement pending.

| Example of technical debt | Impact | What resolves it |
| --- | --- | --- |
| CI masks formatting and Clippy failures | A passing check can hide a defect | The command's status propagates and a test PR shows a visible failure. |
| Some scheduler simulator paths ignore rejected insertions | A task can disappear from the simulation when the destination queue is full. | Define full-queue behavior, return an error and test the scenario. |

For each item, record the issue, estimated effort and reason for deferral. Attach `rustfmt`, build, test and Clippy results to the PR. Identify resolved review comments and outstanding checks.

[Contributing to the repository](../../../../CONTRIBUTING.md) · [Continuous integration and delivery](./ci_cd.md)

## Applying the rules in FerrumOS

### Documenting page table access

In `POC/ferrumos_PoC/src/memory.rs`, `init` builds a mapper from the active page table. Its caller in `src/main.rs` reads the offset from `BootInfo` before initializing the heap. This proposal documents the preconditions and highlights the operations that depend on them. It keeps the same calls and expected behavior.

```rust
/// Builds a mapper for the active page table.
///
/// # Safety
/// `physical_memory_offset` must map physical memory at the given offset.
/// The caller guarantees exclusive mutable access to the active table
/// for the mapper's lifetime. Initialize the mapper only once at boot.
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
    // SAFETY: The caller guarantees direct mapping and exclusive access.
    let level_4_table = unsafe { active_level_4_table(physical_memory_offset) };
    // SAFETY: The offset describes the physical mapping this table uses.
    unsafe { OffsetPageTable::new(level_4_table, physical_memory_offset) }
}
```

At the call site in `src/main.rs`, add a `SAFETY` comment connecting the offset to `BootInfo` and one-time initialization. Also review the dereference in `active_level_4_table` and the preconditions of `BootInfoFrameAllocator::init` in the same file. Check that the code cannot create a second mapper while the first holds the table. Compile the PoC for its target, reboot the image and verify that the heap still initializes. [Rustdoc](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)

### Handling a full queue in the simulator

In `POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs`, `FixedQueue::push` returns `false` when it rejects an insertion. The proposed contract propagates the error and leaves the queue and next ID unchanged on failure. Declare `SpawnError` at module scope, then update `impl Scheduler` and the public function after the global lock.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    QueueFull,
    IdExhausted,
}
```

```rust
pub fn spawn(
    &mut self,
    name: &str,
    task_type: TaskType,
    work_ticks: u32,
) -> Result<u32, SpawnError> {
    let id = self.next_id;
    let next_id = id.checked_add(1).ok_or(SpawnError::IdExhausted)?;
    let task = Task::new(id, name, task_type, work_ticks);
    if !self.queues[0].push(task) {
        return Err(SpawnError::QueueFull);
    }
    self.next_id = next_id;
    Ok(id)
}
```

```rust
pub fn spawn(name: &str, task_type: TaskType, work_ticks: u32) -> Result<u32, SpawnError> {
    x86_64::instructions::interrupts::without_interrupts(|| {
        SCHEDULER.lock().spawn(name, task_type, work_ticks)
    })
}
```

In `POC/ferrum_Poc_adaptative_sheduller/src/main.rs`, handle the result of each task registration at boot. This snippet shows the `desktop` case. The boot contract must specify whether a rejection stops boot or lets the image start with a diagnostic message.

```rust
if let Err(error) = scheduler::spawn("desktop", scheduler::TaskType::Interactive, 1200) {
    println!("Task desktop rejected: {:?}", error);
}
```

In a method test, fill all 16 slots and call `spawn` once more. Expect `Err(SpawnError::QueueFull)` with the same length and `next_id`. Then test rejection when `next_id == u32::MAX`. Transfers between queues in `tick` and `drain_aged` need a separate rule for retaining the task when the destination is full. These snippets still need compilation and review.

### Verifying the change

From the repository root, target the simulator's manifest to limit formatting to the files in this PoC. Then build the image with its existing Makefile in the environment described in the prototype README.

```sh
cargo +nightly fmt --manifest-path POC/ferrum_Poc_adaptative_sheduller/Cargo.toml -- --check
cd POC/ferrum_Poc_adaptative_sheduller
make build
```

In the PR, link each change to its file, invariant and verification step. Ask reviewers to check the error contract and `unsafe` precondition. Attach the build result, full-queue scenario and boot check separately.
