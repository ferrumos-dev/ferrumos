# FerrumOS Greenlight documentation

Use the relevant guide when changing a component. Attach test evidence to the exact revision under review.

| Objective | Documents |
| --- | --- |
| Mandatory 1 · Technical challenge and experiments | [Priority scheduler](./objecitf_obligatoire_1/ordonnancement_a_priorites.md) · [Kernel heap research, prototypes, decision and integration](./objecitf_obligatoire_1/tas_noyau/README.md) |
| Mandatory 2 · Architecture and reliability | [Decision brief, T02/T04 diagrams, Rust standards, CI/CD, testing, operations and decision log](./objecitf_obligatoire_2/README.md) |
| Complementary 1 · External contributions | [Deliverables and presentation material](./objectif_complementaire_1/README.md) |

## Evidence to collect

| Requirement | Baseline | Validation evidence |
| --- | --- | --- |
| Kernel heap | The bump allocator stopped at 99 of 10,000 iterations in experiment 2. | Measure C1 to C7 before and after the change on the host and under QEMU. Link the reviewed and merged PR and the CI run for its revision. |
| Scheduling | Archived Round Robin harness and adaptive priority simulator | Run S01 through S06 against the chosen policy, then S07 on the integrated image. |
| Architecture and contracts | T02/T04 PDF and interface map | Review diagrams against the paths and revision of the selected prototype. |
| Code quality | Rust standards and PR review | Record check results, measured deviations and reasons for exceptions. |
| CI/CD | Pipeline configuration guide | Keep the job history, a detected check failure, images and logs for the tested revision. |
| Testing | The independent QEMU harness passed 8/8 tests and detected an intentional panic. | Test the integrated critical path, measure coverage and track observed regressions. |
| Operations | PoC commands and historical test procedure | Have another contributor reproduce the run and record the date, duration, difficulties and documentation fixes. |

## References

*Technical Track - Student Guide – Tech 4*, pp. 7–11 and 20–21, [technical organization](../ORGANIZATION.md) and the October 2026 FerrumOS evidence archive.
