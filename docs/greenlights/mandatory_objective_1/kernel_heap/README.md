# Mandatory objective 1: research watch and solving the hard problem

> EIP Tech 4 2026-2027 guide, objective 1: *Track what's out there and use it to crack your project's hard problem*.
>
> **Chosen hard problem: the kernel heap does not reuse freed memory** (experiment 2: 99 iterations out of 10,000 with the bump allocator).
>
> Status as of **12 November 2026**. Folder committed on the `obj1/heap-allocator` branch, **not yet reviewed or merged** by the team.
>
> Technical terms: see the [glossary](glossary.md).

## Result in one line

Linked-list allocator with coalescing, integrated into the kernel: **exp2 goes from 99 to 10,000 iterations**, 0 exhaustions, 0 errors, no loss of capacity, p99 of 51–54 ns. Criteria C1 to C7 are all met (`09_integration.md`).

## Deliverables ("What you submit")

| # | Required deliverable | Guide deadline | Document | Status |
|---|---|---|---|---|
| 1 | Characterization note dated October, with success criteria | end of October | [01_problem_characterization.md](01_problem_characterization.md) | ✅ written; problem measured on 17/10, note dated 12/11 (**late**), **mentor validation still needed** |
| 2 | Description of the watch setup: sources, tools, automation, rhythm, split | end of October | [02_watch_setup.md](02_watch_setup.md) + [`scripts/veille/`](../../../../scripts/veille/) + [`veille.yml`](../../../../.github/workflows/veille.yml) | ✅ tooling tested; ⚠️ rhythm and split **to be validated by the team**; Discord webhook to configure |
| 3 | Complete watch log | October → May, ≥ 20 entries | [03_watch_log.md](03_watch_log.md) | 🟡 11 / 20; to be fed every week |
| 4 | Reports of the internal presentations | from November, 6 over the year | [04_internal_presentations.md](04_internal_presentations.md) | 🔴 0 / 6; ritual and schedule defined, 1st presentation due in November; 5 reused items listed (3 required) |
| 5 | State-of-the-art note, comparison of at least 3 approaches, cited sources | end of December | [05_state_of_the_art.md](05_state_of_the_art.md) | ✅ 7 approaches, 4 compared by measurement |
| 6 | Code and protocol of the 2 prototypes, with the measurements | decision: end of January; exploration: February–April | [06_decision_prototype.md](06_decision_prototype.md), [07_exploration_prototype.md](07_exploration_prototype.md); code: [`libs/ferrum_alloc/`](../../../../libs/ferrum_alloc/), [`research/heap-allocator/bench/`](../../../../research/heap-allocator/bench/) | ✅ measurements on the host and under QEMU, 3 runs each |
| 7 | Technical decision note | end of February | [08_decision_note.md](08_decision_note.md) | ✅ proposed; **to be validated by the team** |
| 8 | Integration evidence: commit or merge, demonstration, tests | end of April | [09_integration.md](09_integration.md) | 🟡 integrated and tested (QEMU + unit tests); **missing: reviewed and merged PR, green CI run, demo capture** |
| 9 | Before / after measurements on the criteria | end of April | [09_integration.md §3](09_integration.md) | ✅ |
| 10 | Links and captures of the community contributions | November → May | [10_communities.md](10_communities.md) | 🔴 0 / 5; 2 communities chosen, 5 drafts ready to publish |

✅ done · 🟡 partial · 🔴 depends on team actions that have not happened yet

## What the team still has to do (none of this can be produced without you)

1. **Get the mentor to validate** the characterization note and its criteria at the next follow-up, owning up to the delay.
2. **Validate in a meeting** the watch split and rhythm; create the Discord webhook (`DISCORD_WEBHOOK_VEILLE`).
3. **Keep the log**: about 2 entries per month for the team, each with a conclusion.
4. **Give and record the 1st presentation** (material: notes 06 and 08) before the end of November, then one per month.
5. **Review and merge the PR** (reviewer ≠ author), then add the PR link, the merge hash and the CI run link to `09_integration.md`.
6. **Publish the contributions** prepared in `10_communities.md` from your accounts and archive their links and captures.

## Review feedback from 15 November 2026

Each piece of feedback was checked against the Tech 4 guide before being applied. Simplifying the vocabulary is possible everywhere; removing a measurement or a piece of evidence required by the guide is not, because "an objective with no evidence counts as not validated".

| Document | Feedback | Follow-up |
|---|---|---|
| All | Glossary of the technical keywords | ✅ [Shared glossary](glossary.md), linked from every document |
| 01 | Less technical, aimed at a broad audience, talk about the project rather than the code, keep the tables and criteria | ✅ "In short" summary, statement and constraints rephrased at project level, criteria explained "in plain words". Thresholds and measurements unchanged |
| 01 | Use a broader problem as the example ("make the layers work together efficiently") | ⏸️ **Team decision needed.** The guide asks for **one** precise hard problem, measured with the simple approach and with quantified criteria, which the state of the art, prototypes and integration then address. A subject that broad cannot be measured. A broader version can exist alongside, as a model, without replacing this note |
| 02, 03, 05 | Nothing to report | — (02: rhythm and split still to be validated by the team) |
| 04 | To discuss as a group | ⏸️ Ritual expected from November: 1st presentation before the end of November |
| 06 | Explanation too technical | ✅ "In short" summary, picture-style comparison of the candidates, each table read in one sentence, commands and raw files moved to the appendix. Protocol and measurements kept side by side |
| 07 | Add a second exploration prototype and compare in a table | ⏸️ **Team decision needed.** The guide asks for one exploration prototype, already provided (TLSF, compared with A and B′ in §4). A second is possible before April, provided its hypothesis is written and dated **before** the measurement. Leads: `talc`, buddy |
| 08 | Add a glossary | ✅ "In short" summary and a glossary specific to the note |
| 09 | Explain "What was integrated" in plain words | ✅ Plain-language summary; the file-by-file table, evidence of the integration, moves to the appendix |

## Folder tree

```
docs/greenlights/mandatory_objective_1/kernel_heap/
├── README.md                       ← this file
├── 01 … 10 *.md                    ← the deliverables
├── glossary.md                     ← the technical words explained simply
├── experiments/                    ← reports of experiments 1 to 5 ("before" measurements), captures and logs
└── results/
    ├── host/                       ← host benchmark: 3 runs (.md + .json)
    └── qemu/                       ← QEMU suite: 3 runs × 3 allocators (log, results.json, baseline report)
libs/ferrum_alloc/                  ← library integrated into the kernel (bump, A, B/B')
research/heap-allocator/bench/      ← decision prototype benchmark + TLSF exploration
scripts/veille/                     ← automated research watch
```

[Back to mandatory objective 1](../README.md) · [Greenlight index](../../README.md)
