# FerrumOS - Greenlight objectives

Proposal prepared on 22 September 2026 for the Technical Track, Tech 4, 2026/2027 academic year.

The guide requires **two mandatory objectives and two complementary objectives**, chosen with the mentor at the third session, in October, then kept for the whole year. The complementary objectives selected for this proposal are **C: work with technical experts** and **D: measure and optimize performance**. This choice was prepared at the team's request and will be validated later with the mentor. The other options in the guide are A: protect and promote the technology, and B: open the project to outside contributions.

**Why C and D for FerrumOS?** The project concentrates demanding low-level choices about memory, interrupts and scheduling: an expert eye can improve these decisions. It also contains an allocator and counters that need to evolve, which offers concrete ground for measuring and demonstrating progress. Both objectives match the scopes already split between the four members.

The numbers of deliverables and the academic deadlines come from the guide. The technical criteria specific to FerrumOS and the assignment of leads are proposals: they are neither results already obtained nor commitments already validated.

## Summary list to present

| Objective | Application to FerrumOS | Result to demonstrate to the jury |
|---|---|---|
| **1. Run a technology watch and solve the project's technical lock** - mandatory | Study, compare and integrate a scheduling approach suited to a Rust kernel, able to make tasks progress while preserving responsiveness. | A measured comparison, a justified choice and a solution integrated into the kernel with tests and a demonstration. |
| **2. Structure, document and make the technical architecture reliable** - mandatory | Converge the prototypes onto a common base, make boot, memory, interrupts and the shell reliable, then make the project testable and reproducible. | A reference image, a documented architecture, blocking checks and a successful launch by an outside person. |
| **3. Challenge our choices with technical experts** - proposed complementary C | Have scheduling, memory management and the critical Rust areas reviewed by outside specialists. | Two actual exchanges, two traceable changes and one rejected recommendation with justification. |
| **4. Measure and optimize memory management** - proposed complementary D | Instrument the allocator, measure its limits and improve memory reuse on reproducible workloads. | Two optimization cycles with before/after measurements and non-regression checks. |

## Starting point observed in the repository

This preparation is based on reading the documentation, the code and the local configuration. No build or QEMU run was performed for this analysis.

- Three distinct prototypes are present: reference kernel, adaptive scheduler and graphical interface. The boot chains differ: `bootloader 0.9` for the reference kernel and `bootloader 0.11` for the graphics prototype.
- The scheduling prototype contains priority queues, quanta, an aging mechanism and the `tasks` and `stats` commands. Task progress relies on `simulate_tick()`; it does not yet demonstrate running several tasks with saving and restoring their CPU context.
- The wait statistics must be made reliable before any comparison: the wait counter is reset when a task is selected, then used for the statistics when the task terminates.
- The Bump allocator reuses the heap once all allocations have been freed. Keeping one persistent allocation can therefore prevent recovering freed temporary space.
- The CI configuration includes builds and quality checks, but neutralizes formatting and Clippy failures. No test run is configured. The remote history and branch protections remain to be checked.

## Objective 1 - Technology watch and solving the technical lock

**Wording to present:** "We want to design and integrate a scheduling approach suited to FerrumOS, based on an organized technology watch and comparable experiments, in order to preserve responsiveness without preventing the other tasks from progressing."

**Proposed lock:** move from the simulated scheduling demonstrator to managing tasks actually run by the kernel, with a measured selection policy, safe context switches and controlled interactions with interrupts.

### Planned work

1. Describe the problem, the constraints and the limits of a first approach, with an initial measurement before the end of October.
2. Compare at least **three approaches**: Round Robin, priorities with aging, and adaptive multilevel feedback queues (MLFQ). Compare responsiveness, fairness, memory cost and integration complexity.
3. Build the **decision prototype**: implement two candidate solutions on the same scenario and keep their code, protocol and measurements. The current prototype can serve as a starting point once its instrumentation is fixed.
4. Build a **separate exploratory prototype**, for example on adjusting the quantum based on the observed behavior of tasks. Write the hypothesis before the experiment and document the result, even if negative.
5. Decide based on the measurements, document the rejected options and integrate the chosen solution into the main branch. Show it working with real kernel tasks; distinguish results obtained in simulation from those obtained in the kernel.

### Proposed technical criteria

- Run at least **three distinct kernel tasks**, with observable progress and verified context switches.
- On a mixed workload fixed before the comparison, aim for a reduction of at least **20% in the 95th percentile of the wait time of interactive tasks** compared with Round Robin, with a throughput loss of no more than **5%**.
- Check that no ready task is lost and that every ready task progresses during the scenario; also measure the maximum delay between two runs of a task.

The 20% and 5% thresholds are framing hypotheses, not observed gains. Their feasibility must be examined with a first measurement and the mentor before the criteria are frozen in October. Measurements will use a defined, stable clock, independent of the number of iterations of the shell loop.

### Evidence expected by the guide

- A demonstrable watch setup: justified sources, tools or alerts, a rhythm and topics split between the four members.
- At least **20 dated watch entries**, spread from October to May, each with a conclusion for the project.
- Internal sharing at least monthly from November, **6 recorded internal presentations** and **3 watch items actually reused**.
- A state of the art, the prototype code, the protocols, the measurements, the technical decision and the integration evidence: commits, tests and demonstration.
- Participation in **2 technical communities**, **5 documented public contributions** and at least **1 external contribution**. These activities remain to be carried out and recorded by the team.

**Proposed lead: Mathias.** Benjamin supports the low-level integration, Rayan the metrics and Elias their presentation in the shell. The watch involves the whole team.

**Guide deadlines:** problem and watch in October; state of the art in December; decision prototype in January; decision in February; exploration between February and April; integration before the end of April; watch and community review in May.

## Objective 2 - Reliable, documented and reproducible architecture

**Wording to present:** "We want to turn our prototypes into a coherent, documented and testable system that an outside person can build and run under QEMU from our instructions."

### Planned work

1. Choose a reference boot chain and progressively integrate boot, memory, interrupts, scheduler, shell and monitoring onto a common base. Justify the place of the graphics prototype in this architecture.
2. Produce an architecture diagram and a diagram of the internal data: tasks, queues, states, pages, allocations and metrics. Specify responsibilities, exchanges, capacities and failure modes.
3. Document the internal kernel/interface APIs, the build, the tests, the logs, the errors and the diagnostic procedure under QEMU.
4. Run formatting, static analysis, tests and the build on every change covered by CI; make failures blocking for the main branch and keep the history.
5. Test the critical path **boot → memory and interrupt initialization → task start → shell command → information display**. Also cover errors: invalid input, queue capacity reached, failed allocation and memory exception.
6. Have an outside person build and run FerrumOS using only the documentation; record the duration, blockers and corrections made.

### Expected criteria and evidence

- **4 dated architecture decisions**, each comparing at least two options, including one decision revisited during the year with justification.
- At least **1 complete integration test**, measured coverage with the scope of the critical path made explicit, and **3 regressions actually detected by the tests**, with dates and evidence. The measurement limits specific to the kernel must be stated.
- **15 merge requests reviewed** by another member, with comments; **3 cases** where the review leads to a change before merging.
- At least **1 faulty change blocked by CI**, documented.
- An initial and a final code quality review, justified exceptions to the rules and a technical debt register with estimated cost.
- A dated report of the external reproducibility test and documentation corrected accordingly.

**Proposed leads: Benjamin for the base and boot, Elias for the interfaces and documentation.** Mathias handles the kernel tests; Rayan provides the monitoring views and checks the consistency of the metrics. Reviews are shared among everyone.

**Guide deadlines:** first architecture in November; documentation, CI and initial quality measurement in December; critical-path coverage and external test before the end of March; final quality review in May. Decisions and reviews are recorded throughout the year.

## Objective 3 - Working with technical experts

**Proposed complementary C, to be validated with the mentor.**

**Wording to present:** "We want to challenge FerrumOS's sensitive technical choices with outside specialists and turn their feedback into concrete, justified improvements."

### Proposed topics

- Scheduling and context switches: preemption, fairness and interrupt handling.
- Memory management: allocator limits, block recovery and evolution of isolation.
- Safety of low-level code: invariants of `unsafe` blocks, hardware access and locking.

### Expected criteria and evidence

- Define **2 to 3 topics** with precise questions and still-open options before the end of December.
- Find and contact at least **6 experts** between January and April; keep a dated register and follow up on every request left unanswered.
- Hold at least **2 exchanges by video call or in person**, the first before the end of March and the second before the end of May.
- Send the preparatory file **48 hours before** each exchange and write the report **within 48 hours after**.
- Implement at least **2 concrete changes**, each linked to an expert's feedback and to a commit.
- Justify at least **1 recommendation not followed** and produce a review in May.

**Proposed split: Elias coordinates the follow-up; Benjamin and Mathias prepare the low-level questions; Rayan prepares the results and measurements to discuss.** The contacts and exchanges are future actions of the team.

## Objective 4 - Measuring and optimizing memory management

**Proposed complementary D, to be validated with the mentor.**

**Wording to present:** "We want to measure the limits of FerrumOS's current memory management, then improve heap reuse by demonstrating the effect of each change with a reproducible protocol."

The priority area is **memory consumption and reuse**. It complements the scheduling work by addressing another problem already visible in the code: the limited reuse of the Bump heap while a persistent allocation remains active.

### Proposed protocol and indicators

Fix the kernel version, the QEMU configuration, the heap size, the sequence of allocation sizes and alignments, their release order and the number of repetitions. Keep one persistent allocation and chain temporary allocations, with an amount of live data below the heap capacity. Plan a separate case of deliberate saturation.

| Indicator | Definition and collection | Proposed technical target |
|---|---|---|
| Allocation failure rate | Number of refused requests / number of requests; counters in the allocator and export of the results. | **0 failures over 10,000** allocation/free cycles for the defined nominal workload. |
| Peak heap occupancy | Maximum number of bytes unavailable for new allocations / heap capacity; allocator instrumentation. | Targeted reduction of at least **20%** on the workload prefix that both versions can run. |
| Memory recoverable after a cycle | Bytes available for new allocations at a fixed point after freeing; account for the persistent allocation and the metadata. | No cumulative decrease between cycles; documented metadata budget. |

These targets must be justified and frozen before the end of December after a first feasibility trial; the formal baseline measurement and the diagnosis are expected before the end of February. No performance figure is presented here as achieved. If the initial version exhausts the heap, compare the values on a common prefix and present the exhaustion point separately.

### Approach and expected evidence

- Define the indicators and the focus before the end of December, then deliver the reproducible protocol and the instrumentation before the end of January.
- Produce a dated initial measurement, a data-driven diagnosis, a hypothesis and an estimate of the gain before the end of February.
- Carry out **2 optimization loops**, each on an isolated change: for example recovering freed blocks, then a targeted improvement of their organization if the measurements justify it.
- For each loop: keep the commit, replay the protocol exactly, publish the absolute and percentage difference, discuss the complexity cost and check the tests as well as the other indicators.
- Keep the results with no gain, the measurement history and the protocol's limits. Automate the measurements and regression detection where possible.

**Proposed lead: Rayan for the measurements, with Mathias for the allocator.** Benjamin supports the instrumentation; Elias makes the results available from the shell and the documentation.

**Guide deadlines:** first loop before the end of March, second before the end of May; non-regression check after each.

## Greenlight dossier preparation milestones

The guide does not give separate dates for several Greenlight juries. The milestones below follow its work deadlines; the jury date remains to be confirmed with the school.

| Period | Priority deliverables |
|---|---|
| **October 2026** | Validate the two complementary objectives; characterize the lock and its quantified criteria; organize the watch and the responsibilities. |
| **November - December 2026** | Document the architecture; enable blocking CI; establish the state of the art; start the sharing and contributions; frame the expert topics and the memory indicators. |
| **January - February 2027** | Compare the two scheduling candidates; decide; establish the memory protocol, the baseline and the diagnosis; start contacting experts. |
| **March 2027** | Cover the critical path with tests; run the external reproducibility test; hold the first expert exchange; finish the first optimization loop. |
| **April 2027** | Integrate the scheduling solution and demonstrate the result; finish the exploratory prototype; have contacted the six experts. |
| **May 2027** | Finish the second loop and the second expert exchange; consolidate the evidence for the watch, reviews, tests, decisions and measurements; present the remaining gaps. |

For each objective, the dossier will present **the targeted result, the actual state, the dated evidence, the limits and the next step**. A feature announced in the roadmap is not proof of validation.

## Sources used

- Guide provided: *Technical Track - Student Guide - Tech 4*, 2026/2027, pages 2-3 (framework), 4-7 (objective 1), 8-11 (objective 2), 18-19 (C), 20-21 (D).
- Project documentation: `README.md`, `docs/ORGANIZATION.md`, `docs/eip/TASKS_FOR_FOLLOW_UP_2.md`, `docs/eip/repartitions.txt`, summaries of the dossiers and presentations.
- Code check: `POC/ferrum_Poc_adaptative_sheduller/src/scheduler.rs`, `main.rs`, `interrupts.rs` and `shell.rs`; `POC/ferrumos_PoC/src/allocator.rs` and `shell.rs`; manifests and entry point of the graphics prototype; `.github/workflows/ci.yml`.
