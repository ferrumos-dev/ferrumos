# 10 · Taking part in technical communities

> **Mandatory objective 1**, deliverable "Links and screenshots of your contributions in the communities".
> Requirements (November to May): at least **2 communities**, **5 public contributions**, including **1 external contribution**. For each: link, date, context, result.
>
> Technical terms: see the [glossary](glossary.md).

## 1. Target communities

| Community | Why us | Lead member |
|---|---|---|
| **rust-osdev** (GitHub `rust-osdev/*`, rust-osdev Zulip/Discord) | we depend on `x86_64`, `bootloader`, `bootimage`, `linked_list_allocator` and we have a reproducible problem to report | Benjamin, Elias |
| **OSDev** (forum.osdev.org, wiki.osdev.org) | the historical OS development community; our allocator measurements under QEMU are of interest to the *OS Design & Theory* section | Rayan, Mathias |

## 2. Contributions

**No public contribution has been made yet as of 12/11/2026.** Nothing must be added here without a verifiable link and a screenshot (in `results/communities/`).

| # | Date | Who | Community | Type | Link | Context | Result | Screenshot |
|---|---|---|---|---|---|---|---|---|
| | | | | | | | | |

## 3. Contributions ready to publish

Drafts written from facts checked in the repository. **To be reviewed, then published by a team member from their own account**; then add the link and the date to the table above.

### 3.1 Documented report: `bootimage` ≥ 0.10.5 with a January 2026 nightly (external contribution)

Where: issues of `rust-osdev/bootimage`, **after checking that no existing issue already covers it** (if one does, comment on the existing issue with our reproduction).

> **Title:** `bootimage 0.10.5 passes -Zjson-target-spec, rejected by nightly-2026-01-15`
>
> We build a small `no_std` kernel (bootloader 0.9.34, x86_64 0.14) with a custom JSON target and `build-std`. With `bootimage 0.10.3` everything works; with `0.10.5`, the build fails because `-Zjson-target-spec` is passed and our pinned `nightly-2026-01-15` (rustc 1.94.0-nightly 86a49fd71) does not know this flag.
>
> **Reproduction:** `rust-toolchain.toml` pinned to `nightly-2026-01-15`, `cargo install bootimage --version 0.10.5 --locked`, `cargo bootimage`. The kernel itself compiles, then:
>
> ```
> Building bootloader
> error: unknown `-Z` flag specified: json-target-spec
>
> For available unstable features, see https://doc.rust-lang.org/nightly/cargo/reference/unstable.html
> If you intended to use an unstable rustc feature, try setting `RUSTFLAGS="-Zjson-target-spec"`
> Error: Bootloader build failed.
> ```
>
> **Workaround:** pin `bootimage 0.10.3`. Would it make sense to detect the toolchain before passing the flag, or to document the minimum nightly for 0.10.5 in the changelog?

Error reproduced on 12/11/2026 (Elias) on a copy of the PoC at commit `c88bde4`, with `bootimage` 0.10.5 installed separately. To do before posting: check that no existing issue already covers the problem.

### 3.2 Shared experience: allocator measurements in a 100 KiB heap under QEMU

Where: OSDev forum, *OS Design & Theory* section; or a rust-osdev Zulip thread.

Proposed content: the table in §3.1 of `06_decision_prototype.md` (bump 99 iterations, linked list and fixed blocks at 10,000, TLSF 96 blocks), the O(n²) worst case of the fixed-block reclaim (243–343 µs), and an open question: *how do other hobby kernels handle the memory stuck in the classes of a fixed-block allocator?*

### 3.3 Question with context and reproduction: masking interrupts in `GlobalAlloc`

Where: rust-osdev Zulip/Discord, or the OSDev forum.

Context: our heap lock (`spin::Mutex`) does not mask interrupts (limit in `09_integration.md`). Question: is it better to use `without_interrupts` in `alloc`/`dealloc`, or to forbid allocation in handlers and check for it? Attach the link to `src/allocator.rs` once the PR is merged.

### 3.4 Feedback on `linked_list_allocator`

Where: a discussion or issue on `rust-osdev/linked-list-allocator`, only if our measurements bring something new (for example the behavior with alignments up to 1,024 B without padding loss). Read the crate's code first so as not to report a behavior it already handles.

### 3.5 Answering someone else's question

To look for in the weekly digest and on the OSDev forum: a question about heap allocators or testing under QEMU that our measurements can answer.
