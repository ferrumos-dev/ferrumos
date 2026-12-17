# Technical decision log

Record each decision when the team approves it. Keep the context, options actually considered, consequences and evidence in each entry. A proposal retains that status until the team decides.

| Topic | Status | Proposal and alternatives | Evidence to attach after the decision |
| --- | --- | --- | --- |
| Kernel architecture | Proposed | A modular monolithic kernel to integrate the PoCs. A microkernel to move services behind protection boundaries. | [Decision brief](../pdf/01_FerrumOS_Note_de_decision.pdf), dated decision, accepted cost and updated diagram |
| Task selection policy | Proposed | Fixed priorities with FIFO ordering for ties. Compare a per-priority time quantum with adaptive calculation. | [Specification and scenarios S01 to S07](../../objecitf_obligatoire_1/ordonnancement_a_priorites.md), results and selected policy |
| Kernel heap allocator | Proposed | An address-ordered linked list with coalescing (A). Compare against the existing bump allocator, fixed blocks with and without reclamation (B′ and B respectively) and TLSF using criteria C1 to C7. | [Decision brief](../../objecitf_obligatoire_1/tas_noyau/08_note_decision.md), [measurements](../../objecitf_obligatoire_1/tas_noyau/06_prototype_decision.md), [integration evidence](../../objecitf_obligatoire_1/tas_noyau/09_integration.md), reviewed PR and CI run |
| CI validation | Proposed | Separate quality, build and QEMU checks. Compare with validation limited to compiling the PoCs. | [CI plan](./ci_cd.md), links to passing and failing runs, merge conditions |

## Entries

### ADR-002 · Kernel heap allocator

- 2026-11-12 · Proposed, pending a team meeting and PR review.
- With the bump allocator, experiment 2 stops after 99 of 10,000 iterations because it can reuse freed memory only after all allocations have been released. The team defined the [problem and criteria C1 to C7](../../objecitf_obligatoire_1/tas_noyau/01_caracterisation_probleme.md) before measuring the candidates.
- The options were the bump allocator (baseline), a linked list with coalescing (A), fixed blocks (B), fixed blocks with reclamation (B′) and an exploratory TLSF design. The same scenarios ran on the host and in QEMU, three times each.
- Both A and B′ meet every threshold. The proposal favors A for its worst-case lock hold time (22-77 ns versus 243-343 µs for B′), double-free rejection and size.
- Accepted costs include O(number of holes) operations, 16-byte granularity, custom code with `unsafe` blocks to review and a lock that leaves interrupts unmasked.
- The affected files are `libs/ferrum_alloc/src/linked_list.rs` and `POC/ferrum_Poc_adaptative_sheduller/src/allocator.rs` (default Cargo feature `heap-linked-list`).
- See the [measurements](../../objecitf_obligatoire_1/tas_noyau/06_prototype_decision.md) and [integration evidence](../../objecitf_obligatoire_1/tas_noyau/09_integration.md). Add the PR link, merged revision and CI run after review.
- Revisit if the `long_run` p99 exceeds 500 ns, fragmentation exceeds 500 ‰ or a real context switch reveals contention.

### ADR-003 · BIOS boot and drivers for the shared project

- 2026-11-16 · Proposed and implemented on the working branch, pending team review.
- The shared project under `src/` needs its own image, display and input, with reusable modules for the shell and kernel.
- The team considered reusing the PoCs' `bootloader 0.9`/VGA setup or adopting `bootloader 0.11.15` with its framebuffer ABI. The criteria were separation of responsibilities, version control and the ability to test drivers on the host and then in the actual image.
- The implementation uses `bootloader_api 0.11.15` in the kernel built with Rust `1.94.0` and `bootloader 0.11.15` in a separate host image builder pinned to `nightly-2026-03-07`. Drivers expose the framebuffer and keyboard events. A fixed-capacity UTF-8 line buffer prepares input for the shell.
- This requires two Rust toolchains and matching boot interface versions. A single CPU polls the PS/2 keyboard with interrupts disabled. Testing covers BIOS in QEMU. UEFI and physical hardware remain unverified. Polling occupies the CPU until IRQ integration.
- The affected paths are `src/main.rs`, `src/boot/`, `src/arch/x86_64/`, `src/drivers/`, `tools/image-builder/`, `scripts/boot.py` and `.github/workflows/kernel.yml`.
- Run host tests for the drivers and line buffer, then `python scripts/boot.py test --timeout 30` on the integrated image. Check serial markers, PS/2 input and correction, and a nonuniform framebuffer capture. Attach `summary.json`, logs and the PR revision. See the [protocol and limitations](../../../boot.md).
- Revisit when integrating the timer, IRQs and scheduler, or if the project needs multiple CPUs, a new boot protocol or features beyond the initial console.

## Entry template

```markdown
### Decision title

- Date and status
- Context and problem
- Options evaluated against the same criteria
- Selected option and rationale
- Accepted consequences and conditions for review
- Links to the diagram, PR and relevant tests
```

When revising a decision, retain the original entry. Add its replacement and identify the fact or measurement that justifies the change.

## Recording and using a decision in a PR

Add the entry to this log when a PR introduces the choice. Reference its ID in the PR description and test strategy. Use a `YYYY-MM-DD` date and the status `Proposed`, `Accepted` or `Superseded`. Compare at least two options using the same criteria. Identify the affected file, required evidence and conditions that would justify reconsideration.

### Example to adapt for the priority policy

Add an entry like this to `docs/greenlights/objecitf_obligatoire_2/md/registre_decisions.md` when the team opens the discussion. Fill in the date, status and links as decisions and results become available.

```markdown
### ADR-001 · Selecting the next task

- Enter the review date.
- Proposed
- The adaptive PoC simulates task progress.
- Option A uses fixed priorities and FIFO ordering for ties.
- Option B uses priority levels and a time quantum for tasks at the same level.
- Compare observed order, maximum wait and selection cost.
- Choose A to test a deterministic contract with event sequences.
- A sustained high-priority load can delay low-priority tasks.
- See the simulator in POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs.
- Run S01 to S06 on the portable selector, then S07 on the integrated image.
- Add the issue, PR, revision, log and diagram links after validation.
- Revisit if measured waits exceed shell or background task requirements.
```

### Turning a decision into code checks

Associate each rule with a distinct observation. S02 checks the highest-priority-first rule through the returned ID. S03 and S04 check FIFO order before and after a yield or wake-up. S07 requires a context-switch trace to demonstrate CPU execution. Link the scenarios to the PR and state what each piece of evidence covers.

Run these commands from the repository root to record the revision and check the files before review.

```sh
git rev-parse HEAD
git diff --check
git diff -- 'docs/greenlights/objecitf_obligatoire_2/md/registre_decisions.md'
```

**Review criterion.** The reviewer can trace the selected rule to a file, change and acceptance scenario. If a measurement or test motivates a change, keep both entries and link the evidence to the superseding decision.
