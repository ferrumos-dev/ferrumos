# FerrumOS — Technical Organization Document

> Reference document for steering the **FerrumOS** project and, above all, for the
> **detailed split of the work** between the 4 team members.
>
> It is the full expansion of `docs/eip/repartitions.txt`: each area is broken down into
> concrete, ordered tasks assigned to an owner, based on all the deliverables in the
> repository (dossiers, presentations, PoCs).
>
> **Purpose of the deliverable (first EIP follow-up)** — answer the 5 expected points:
> 1. Project pitch · 2. Current progress · 3. One-year goals ·
> 4. Team organization · 5. Each member's commitments until the next follow-up (October).
>
> Consolidated sources:
> - `docs/eip/repartitions.txt` → Technical split between members (**basis of this document**)
> - `docs/dossiers/FerrumOS_Dossier_1_Besoins_Détaillé.pdf` → Needs & scope (MVP, MoSCoW)
> - `docs/dossiers/FerrumOS_Dossier_2_Contexte_Détaillé.pdf` → Context, choice of Rust, security
> - `docs/dossiers/FerrumOS_Dossier_3_Architecture_Détaillé.pdf` → Layered architecture, memory, scheduling
> - `docs/dossiers/FerrumOS_Dossier_4_Chiffrage_Détaillé.pdf` → CAPEX/OPEX, resources
> - `docs/dossiers/FerrumOS_Dossier_5_Risques_Détaillé.pdf` → Risks, Green IT, resilience
> - `docs/presentations/FerrumOS_Presentations_Summary.md` → General presentation + EIP Block 1
> - `POC/` → 3 proofs of concept (`ferrumos_PoC`, `ferrum_Poc_adaptative_sheduller`, `ferrum_Poc_graphic`)

---

For the Greenlight follow-up, see the [document index](./greenlights/README.md). The [contribution rules](../CONTRIBUTING.md) say where to document a change and how to attach its evidence. The scheduling proposed for the shared kernel is described in the [priority scheduling sheet](./greenlights/objecitf_obligatoire_1/ordonnancement_a_priorites.md). The split and historical milestones of the first follow-up are below.

## 1. Project pitch

**FerrumOS** is an operating system developed **entirely in Rust**, with a
**pedagogical and experimental** approach. The goal is not to compete with existing
operating systems but to **master in depth** the fundamental layers of a modern OS:
boot (bootloader), memory management (x86_64 paging), interrupts (IDT), scheduling and
kernel architecture.

Rust's native memory safety (ownership / borrowing) is used as an **architectural
advantage** from the design stage, with `unsafe` blocks strictly limited to critical
areas (IRQs, context switching, physical memory access).

> **Analogy (plain-language explanation)**: FerrumOS today is the foundation of a
> house — concrete poured, load-bearing walls built, roof frame in place. Without this
> foundation, nothing that comes next can stand.

---

## 2. Current progress

The project already has **3 working Proofs of Concept** that validate the key building blocks:

| PoC | Role | Key content |
|-----|------|-------------|
| `ferrumos_PoC/` | **Reference PoC (MVP)** | Boot (`bootloader` + `cargo bootimage`), VGA text, IDT (timer/keyboard), paging + Bump Allocator, CLI shell (`help`, `version`, `mem`) |
| `ferrum_Poc_adaptative_sheduller/` | **Adaptive scheduling** | Kernel base + `scheduler.rs` + `ui.rs`, VGA welcome screen, QEMU automation through a `Makefile` |
| `ferrum_Poc_graphic/` | **Graphics rendering** | Modern `bootloader 0.11` + `bootloader_api` pipeline, linear framebuffer, desktop, search bar, mouse + keyboard |

**Validated MVP** (Dossier 1 + EIP):
- Stable, reproducible boot under QEMU
- Memory initialization without critical errors
- Working hardware interrupts
- CLI shell with the `help` / `version` / `mem` commands

> The 3 PoCs are currently separate. A first cross-team work item is to
> **converge on a single code base** (kernel + scheduler + input) onto which each
> team area will graft its scope — see §5.

---

## 3. One-year goals

Aligned with the forward-looking study (EIP B1-C05-1), horizon **H2 (6–18 months)**:

- Isolated user space (Ring 3)
- POSIX-like syscall table
- ELF support to load binaries
- Minimal network driver (e1000)
- Dynamic-priority scheduler (beyond the MVP's Round Robin)
- Minimal FAT16 file system
- Real-time task manager + resource statistics (CPU/RAM/storage)
- Automated kernel unit tests in CI/CD

> Target picture: an isolated user space, processes running side by side,
> a real binary loader → **FerrumOS becomes something you can experiment with**.

---

## 4. Tech stack & architecture

| Tool | Role | Rationale |
|------|------|-----------|
| **Rust nightly** | Language & kernel compilation | Memory safety (ownership), `no_std`, `build-std`, `x86_64-unknown-none` target |
| **cargo-bootimage / bootloader** | Bootable image | Builds a bootable image from the Rust source |
| **QEMU x86_64** | Execution & validation | Isolation, reproducibility, easier debugging |
| **GDB** | Kernel debugging | Live inspection of registers, memory, IDT |
| **Git + GitHub + CI/CD** | Versioning & integration | Per-component traceability, automatic validation |
| **Make** | Build/boot automation | `install`, `boot`, `build`, `run`, `run-debug`, `run-serial` targets |
| **Custom target** | `x86_64-ferrumos.json` | Bare-metal specification of the kernel |

**Layered architecture (C4 model)** — each layer is assigned to a team area (see §5):

```
+---------------------------+
|         Programs          |  User applications
+---------------------------+
|         Services          |  Files, network (added progressively)    → Area 1 / 2
+---------------------------+
|         UI / Shell        |  CLI shell, task manager, stats           → Area 3 / 4
+---------------------------+
|          Drivers          |  Keyboard, mouse, VGA, framebuffer        → Area 1
+---------------------------+
|          Kernel           |  CPU | Memory (paging) | IRQ | Scheduler  → Area 2
+---------------------------+
|        Bootloader         |  Hardware initialization                  → Area 1
+---------------------------+
```

- **Memory**: x86_64 paging, 4-level tables, strict isolation, custom Bump allocator (→ evolving toward a richer allocator).
- **Scheduling**: Round Robin (quantum + timer preemption) → evolving toward dynamic priorities.

---

## 5. Team organization & detailed work split

The team has **4 members**, each responsible for a **technical area** derived from
`docs/eip/repartitions.txt`. This section breaks each area down into **concrete**,
prioritized and testable **tasks**, and spells out the **collaborations** between areas.

### 5.1 Split principles

- **A single owner per scope** to avoid overlaps, but with **clear interfaces**
  between areas (see §5.7 collaborations).
- **Self-contained low-level scopes** (boot, drivers, kernel) kept separate from the
  UI/monitoring scopes, which plug into them through stable APIs.
- **Pair work** on cross-cutting building blocks (optimization AI, task manager) to
  secure skill growth and quality.

### 5.2 Area 1 — Benjamin Ale · Low-level system core & compatibility

> `repartitions.txt` scope: *Kernel technical work, bootloader, drivers, VM compatibility, optimization AI.*

| # | Task | Deliverable / validation criterion |
|---|------|------------------------------------|
| 1.1 | Consolidate the boot pipeline (`bootloader` / `bootimage`, custom target) | Reproducible boot under QEMU, build documentation |
| 1.2 | Input drivers: PS/2 keyboard, mouse | Reliable keyboard/mouse events in the shell/desktop |
| 1.3 | Display drivers: VGA text + linear framebuffer | Stable output in text and graphics mode |
| 1.4 | Base disk driver (FAT16 preparation) + start of a network driver (e1000) | Test disk block read; e1000 card detection |
| 1.5 | VM & bare-metal compatibility: QEMU matrix, Make targets (`run`, `run-debug`, `run-serial`) | Documented compatibility matrix |
| 1.6 | ELF support / binary loader (low-level part) | Loading a minimal ELF binary |
| 1.7 | Review and documentation of `unsafe` blocks (IRQs, context switch, physical access) | Justified `unsafe` inventory |
| 1.8 | Low-level instrumentation (perf counters/kernel metrics) for the optimization AI | Hooks exposed to Area 4 |

### 5.3 Area 2 — Mathias Desgranges · Kernel & technical foundations

> `repartitions.txt` scope: *Low-level kernel technical work, other technical work.*

| # | Task | Deliverable / validation criterion |
|---|------|------------------------------------|
| 2.1 | Memory management: 4-level paging, kernel/user isolation | Isolation verified, no leak between spaces |
| 2.2 | Evolve the allocator (Bump → linked list / fixed-size blocks) | Dynamic alloc/dealloc tested |
| 2.3 | Interrupts: IDT, PIC/APIC, timer, robust exception handling | No triple fault on nominal cases |
| 2.4 | Scheduler: Round Robin → **dynamic priorities** (adaptive quantum) | Priority scheduling demonstrated under QEMU |
| 2.5 | **Kernel unit test** framework (`no_std`) integrated into CI | Green tests in CI/CD |
| 2.6 | Cross-team technical support for the other areas (low-level review) | Regular code reviews |

### 5.4 Area 3 — Elias Lebrun · High-level system UI (Shell) & integration

> `repartitions.txt` scope: *Technical UI, not low level (shell, etc.).*

| # | Task | Deliverable / validation criterion |
|---|------|------------------------------------|
| 3.1 | Robust command parser (history, tokenization, error handling) | Shell tolerant of invalid input |
| 3.2 | Extend the command set (`help`, `version`, `mem`, `clear`, `echo`, `uptime`, `ps`…) | New commands documented |
| 3.3 | Monitoring commands connected to Area 4 (`ps`, `top`-like) | Stats displayed through the shell |
| 3.4 | Define the **kernel ↔ UI API** (memory, scheduler, drivers) | Stable interface reused by Areas 2 & 4 |
| 3.5 | Documentation & accessibility (structured docs, code commented in English, accessible CLI) | Docs meeting the accessibility criteria (§appendix) |

### 5.5 Area 4 — Rayan Benhabiles · Dynamic monitoring & optimization AI

> `repartitions.txt` scope: *Technical UI for dynamic memory (task/performance manager with optimized memory and CPU/GPU/RAM/storage stats), optimization AI.*

| # | Task | Deliverable / validation criterion | Pair |
|---|------|------------------------------------|------|
| 4.1 | Task manager: real-time list of processes/threads | Dynamic, refreshed display | Mathias (scheduler data) |
| 4.2 | Resource statistics: CPU, RAM, storage (GPU later) | Counters displayed continuously | Benjamin (low-level hooks) |
| 4.3 | Optimized memory tracking (allocator usage, fragmentation) | Readable memory metrics | Mathias (allocator) |
| 4.4 | Integration into the UI/shell | Monitor view reachable from the shell | Elias (UI) |
| 4.5 | **Optimization AI** prototype (scheduling/memory heuristic based on metrics) | Optimization demonstrator | Benjamin (metrics) |

### 5.6 Responsibility matrix (simplified RACI)

| Component | Benj | Mathias | Elias | Rayan |
|-----------|:----:|:-------:|:-----:|:-----:|
| Bootloader | **R** | C | I | I |
| Low-level kernel (memory/IRQ) | C | **R** | I | I |
| Drivers / VM compatibility | **R** | C | I | I |
| Scheduler (RR → priorities) | C | **R** | I | C |
| ELF support / loader | **R** | C | I | I |
| Shell / CLI | I | C | **R** | C |
| Kernel ↔ UI API | C | C | **R** | C |
| Task manager & stats (CPU/RAM/storage) | C | C | C | **R** |
| Optimization AI | C | C | I | **R** |
| Kernel unit tests & CI/CD | C | **R** | C | I |
| Documentation & accessibility | C | C | **R** | C |

> **R** = Responsible · **C** = Contributor/Consulted · **I** = Informed

### 5.7 Key collaborations & pairs

- **Rayan ↔ Benjamin**: low-level hooks/metrics → stats & optimization AI.
- **Rayan ↔ Mathias**: scheduler/allocator data → task manager.
- **Rayan ↔ Elias**: integrating the monitor into the UI/shell.
- **Elias ↔ Mathias**: kernel ↔ UI API.
- **Benjamin (self-contained)**: boot, drivers, VM compatibility.

---

## 6. Commitments per member — until the next EIP follow-up (October)

Concrete goals, **testable under QEMU**, before the next review.

| Member | Commitments until October |
|--------|---------------------------|
| **Benjamin** | Consolidate the bootloader + drivers (keyboard/mouse/display), ensure VM compatibility (QEMU matrix + Make targets), start the ELF loader and expose the first metric hooks; review the `unsafe` blocks. |
| **Mathias** | Evolve the scheduler toward dynamic priorities, strengthen paging/isolation, evolve the allocator, and set up automated kernel unit tests in CI. |
| **Elias** | Extend the shell (parser + new commands), define the kernel ↔ UI API, improve documentation and accessibility. |
| **Rayan** | Prototype the task manager and the stats display (CPU/RAM/storage) in pairs, lay the groundwork for the optimization AI using the collected metrics. |

---

## 7. Timeline (Roadmap)

### 7.1 Project roadmap — 3 phases

| Phase | Description |
|-------|-------------|
| **Foundations** | System basics (boot, VGA, memory) — *done through the PoCs* |
| **Kernel** | Working, efficient kernel (IRQs, paging, scheduler) — *in progress* |
| **Maturity** | Stabilization and advanced features (user space, syscalls, network) |

### 7.2 Forward-looking horizons (EIP B1-C05-1)

| H1 — Short term (0–6 months) | H2 — Medium term (6–18 months) | H3 — Long term (18+ months) |
|------------------------------|--------------------------------|-----------------------------|
| Dynamic-priority scheduler | Isolated user space (Ring 3) | POSIX-compatible shell |
| Minimal FAT16 file system | POSIX-like syscall table | Port of Unix tools (busybox-like) |
| Multicore support (basic SMP) | Minimal network driver (e1000) | Packaging & educational distribution |
| Automated kernel unit tests | ELF support (loading binaries) | Contribution to the OSDev community |

### 7.3 Immediate milestone

- **Next EIP follow-up: October** → deliverables according to the commitments in section 6.

---

## Appendix — Consolidated elements from dossiers 1 to 5

> Framing elements taken from the dossiers for reference; they support the work split
> without being its core.

### A. MoSCoW prioritization (Dossier 1)

| Priority | Items |
|----------|-------|
| **Must Have** | Bootloader · Minimal kernel · Memory paging · Interrupts · Minimal shell |
| **Should Have** | System logs · Advanced multitasking |
| **Could Have** | Simple file system |
| **Won't Have** | Graphical interface (outside the MVP) · Advanced multi-user |

### B. Costing & resources (Dossier 4)

| Category | Value | Comment |
|----------|-------|---------|
| **CAPEX** | **€0** | 100% open-source tools, no initial hardware spending |
| **OPEX** | **~€10/month** (~€120/year) | Documentation hosting + domain |
| **Estimated human effort** | **~480 h** | Development + documentation + tests |

**Chosen scenario**: *Full Open Source* (entirely free stack, active community),
chosen over a dedicated VPS (~€360/year) and a premium SaaS, both judged oversized or
unsuitable for an educational project.

### C. Risks & methodology (Dossier 5)

| Risk / area | Impact | Mitigation |
|-------------|--------|------------|
| Memory bug | Critical | Intensive testing, Rust ownership, `unsafe` review |
| Technical complexity | High | Continuous documentation, modular architecture |
| Skill growth | Gradual | Incremental approach, pair programming, code review |
| Green IT & CSR | Positive | Minimalist code, few dependencies, resource optimization |
| Continuity | Positive | Git backups, stable VM images, CI/CD pipeline |

**Resilience loop**:
`Development → Git commit → Backup → CI/CD → Continuous validation → Stable VM image → quick recovery`

### D. Compliance & accessibility (Dossiers 2 & EIP)

- **GDPR**: no personal data collected → no impact.
- **Accessibility**: CLI (text) interface → compatible with screen readers (NVDA, Orca), no reliance on color or mouse, white-on-black VGA contrast.
- **Documentation**: hierarchical headings H1→H3, code commented in clear English, ASCII diagrams described in text.
- **Security**: strict isolation between kernel and user space, manual audit of critical areas.

---

## Sources & references

- Base split: `docs/eip/repartitions.txt`
- Internal documents: `docs/dossiers/` (Dossiers 1 to 5)
- Presentations: `docs/presentations/FerrumOS_Presentations_Summary.md`
- PoCs: `POC/ferrumos_PoC`, `POC/ferrum_Poc_adaptative_sheduller`, `POC/ferrum_Poc_graphic`
- Targets: `x86_64-unknown-none` (built-in target) for the root project; each PoC keeps its own `x86_64-ferrumos.json` specification
- External: `wiki.osdev.org`, `os.phil-opp.com`, `rust-lang.org`
