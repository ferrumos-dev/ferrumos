# 02 · Research watch setup

> **Mandatory objective 1**, deliverable "Description of your research setup: sources, tools, automations, rhythm, split".
> Version of **12 November 2026** (Elias Lebrun). The guide expected it described before the end of October: **delay to report to the mentor**.
> Status: tooling in place and tested; **rhythm and split to be validated in a team meeting**.
>
> Technical terms: see the [glossary](glossary.md).

## 1. Tracked sources

Tooled list: [`scripts/veille/sources.json`](../../../../scripts/veille/sources.json) (checked automatically every week). Each source has a reason to be there and an owner.

| Source | Type | What it brings | Why we keep it | Owner |
|---|---|---|---|---|
| `linked_list_allocator` | crate (crates.io) | reference allocator for our choice A | compare, pick up fixes | Rayan |
| `talc` | crate | allocator of the Hermit kernel | mature alternative to our in-house code | Rayan |
| `rlsf` | crate | TLSF in Rust | exploration prototype | Rayan |
| `buddy_system_allocator` | crate | buddy (rCore) | lead for physical frames | Rayan |
| `rust-osdev/x86_64` | GitHub releases | kernel dependency | 0.14 breaks with recent nightlies | Benjamin |
| `rust-osdev/bootloader` | GitHub releases | PoC loader | 0.9 → 0.11 migration to plan | Benjamin |
| `rust-osdev/bootimage` | GitHub releases | build/test tool | pinned at 0.10.3, 0.10.5 breaks | Elias |
| `asterinas/asterinas` | GitHub releases | Rust OS, per-CPU slab heap | reference of the architecture note | Mathias |
| `theseus-os/Theseus` | GitHub commits | component-based Rust OS | reference of the architecture note | Mathias |
| phil-opp blog | RSS | basis of the PoCs, design of B | a new edition = direct impact | Benjamin |
| Redox OS | RSS | Rust microkernel | architecture comparison | Mathias |
| QEMU | RSS | emulator for all our measurements | a new version changes our cycle counts | Elias |
| This Week in Rust | RSS | nightlies, `no_std` crates | pinned toolchain to watch | Elias |
| Official Rust blog | RSS | stabilizations, targets | same | Elias |
| LWN | RSS | Linux kernel (SLUB, Rust for Linux) | allocator state of the art | Mathias |

Sources **tracked by hand** (no usable feed):

| Source | Why | Owner |
|---|---|---|
| OSDev forum and wiki (`forum.osdev.org`, `wiki.osdev.org`) | low-level questions, a community to contribute to; the forum feed refuses automated clients (HTTP 403 as of 12/11) | Benjamin |
| rust-osdev Discord / Zulip | discussions about `x86_64`, `bootloader` | Benjamin |
| Publications (ECRTS, USENIX ATC, OSDI) | allocators, schedulers | Mathias |

## 2. Tools and automation

| Tool | What it does | Demonstration |
|---|---|---|
| [`scripts/veille/check_sources.py`](../../../../scripts/veille/check_sources.py) | queries crates.io, the GitHub API and the RSS/Atom feeds, compares with the previous state, writes a **Markdown digest grouped by owner**; Python standard library only | `python3 scripts/veille/check_sources.py --state veille-state.json --digest digest.md`; tested on 12/11/2026: 15 sources reached, detection of new items checked by aging the state of 3 sources (`bootloader v0.11.17`, *This Week in Rust 676*, `talc 5.0.2` reported) |
| [`.github/workflows/veille.yml`](../../../../.github/workflows/veille.yml) | **every Monday at 6:00 UTC**: runs the script, publishes the digest in the run summary, **opens a "Veille du …" issue** if there is something new, keeps the state in a cache | Actions tab → *Veille* → *Run workflow* (after merge) |
| Automatic Discord channel | if the `DISCORD_WEBHOOK_VEILLE` secret is set, the digest is also posted to a team `#veille` channel | to configure: Channel settings → Integrations → Webhook, then a repository secret |
| Shared log | [`03_watch_log.md`](03_watch_log.md) in the repository: versioned, reviewed in PRs | Git history |

## 3. Rhythm (proposal)

| What | When | Duration | Who |
|---|---|---|---|
| Automatic digest | every Monday | — | CI |
| Read the digest, sort your part, add log entries | during the week | **1 h / week / member** | each for their own area |
| Watch round in the team meeting | every weekly meeting | 10 min | round table |
| Recorded internal presentation | **one per month** from November to May (7 in total, 6 required) | 15 min + 10 min of questions | rotation, see `04_internal_presentations.md` |

Quantified goal: **≥ 20 entries** in the log by May, at least **2 per month** for the whole team, each entry with a conclusion.

## 4. Split

| Member | Watch area | Link with their team area |
|---|---|---|
| **Rayan Benhabiles** | allocators, memory, performance measurement | author of the memory experiments |
| **Benjamin Ale** | loader, `x86_64`, drivers, OSDev | area 1 (boot, drivers) |
| **Mathias Desgranges** | Rust OS architecture, publications | author of the architecture note |
| **Elias Lebrun** | Rust toolchain, QEMU, CI, watch tooling | CI/CD role |

This split follows the technical roles in `docs/ORGANIZATION.md`. **Each member must confirm it**: a watch assigned without agreement will not be kept up.
