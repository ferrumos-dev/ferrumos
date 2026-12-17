# FerrumOS — Presentations Summary

> Combined content from:
> - **FerrumOS_EIP_Bloc1.pdf** — EIP Block 1 RNCP • 2025–2026 defense
> - **Présentation - FerrumOS.pdf** — General Project Presentation
>
> The original slides are in French; this summary is an English rendering of their content.

---

## 1. General Presentation (Présentation - FerrumOS)

### Authors
- Rayan Benhabiles
- Mathias Desgranges
- Benjamin Ale

---

### What is an OS?
The essential software layer between the hardware and the applications. An operating system (OS) is a software layer that manages the hardware, processes and resources, making interaction between the user and the computer easier.

### Why start from scratch?
The value of an innovative and free approach.

- **Understand the internals**: By developing an operating system from scratch, we can analyze in depth the internal interactions between hardware and software.
- **Avoid inherited constraints**: Building an OS from the ground up avoids the limitations of existing systems, encouraging innovation and flexibility in development.

### Why Rust?
Memory safety through ownership and borrowing in the code. Rust offers safe memory management through ownership and borrowing, avoiding errors that are common in other programming languages.

#### Rust's rapid growth in the industry
- **20%** annual growth
- Rust is seeing growing adoption thanks to its safety and reliability, attracting more and more developers every year.

### Project goals
A collaborative approach for efficient development.

- **Collective learning**: The main goal is to foster collective learning, so that team members share their knowledge and continuously improve their skills.
- **Modular architecture**: We aim to build a modular architecture that makes integrating and updating components easier, reducing the complexity of development and maintenance.
- **Rigorous documentation**: Rigorous documentation is essential for the clarity and understanding of the project, ensuring that every team member can follow its evolution and the decisions made.

### Overall architecture

| Level | Role |
|-------|------|
| **Programs** | User applications |
| **Services** (drivers/network) | Progressive addition of features (files, network). Tested in a VM and documented. |
| **FerrumOS kernel** | Arbitrates CPU, memory and events. |
| **Boot** | Hardware initialization |

### MoSCoW prioritization

| Priority | Items |
|----------|-------|
| **Must Have** | Bootloader and kernel — crucial for FerrumOS to start and run. |
| **Should Have** | System logs — track events and errors, for better management and debugging. |

### Memory management

- **x86_64 paging**: Efficient memory management, ensuring isolation between processes and optimizing the use of system resources.
- **Custom allocator**: Designed for FerrumOS's specific needs, improving memory management performance while minimizing memory errors.

### Scheduling

- **Round Robin**: A simple scheduling method that manages processes efficiently by giving each of them an equal processing time.
- **Adaptive scheduler**: Dynamically adjusts task priority based on their behavior, optimizing resource usage and reducing latency.

### Roadmap — 3 phases

| Phase | Description |
|-------|-------------|
| **Foundations** | Building the basics of the FerrumOS system. |
| **Kernel** | Creating a working, efficient kernel. |
| **Maturity** | Stabilization and addition of advanced features. |

### Sources
- wiki.osdev.org
- os.phil-opp.com
- rust-lang.org
- survey.stackoverflow.co

---

## 2. EIP — Block 1 RNCP • 2025–2026 defense

### PoC presentation

**FerrumOS** — An educational operating system written in Rust.

| Component | Description |
|-----------|-------------|
| x86_64 bootloader | System boot |
| Memory paging | Paged memory management |
| Interactive CLI shell | Command-line interface |
| OS kernel | Educational kernel |
| Interrupt handling | IDT and handlers |
| Bump allocator | Simplified memory allocation |

---

### Block 1 — RNCP — Structure of the presentation

#### A1 — Identifying the client's need
- B1-C01.1 Client needs analysis
- B1-C01.2 Needs analysis – accessibility
- B1-C02-1 Audit report
- B1-C02-2 Audit methodology

#### A2 — Technical translation of the need
- B1-C03-1 Specification documentation
- B1-C03-2 Specifications – accessibility
- B1-C03-3 Accessibility documents
- B1-C04-1 Financial analysis
- B1-C04-2 Financial analysis – benchmarks
- B1-C05-1 Forward-looking study
- B1-C05-2 Forward-looking study, plain-language version

---

### A1 — IDENTIFYING THE CLIENT'S NEED

#### B1-C01.1 — Client needs analysis
Identify the needs by observing and talking with the stakeholders.

##### Identified stakeholders
- Systems students
- Experienced low-level developers
- Teachers & evaluators (pedagogy, rigor)

##### MoSCoW prioritization

| Level | Items |
|-------|-------|
| **Must Have** | Bootloader · Kernel · Paging · IDT · Shell |
| **Should Have** | System logs · Advanced multitasking |
| **Could Have** | Simple file system |
| **Won't Have** | Graphical interface · Multi-user |

##### 🎯 Validated MVP
- Stable, reproducible boot under QEMU
- Memory initialization without critical errors
- Working hardware interrupts
- CLI shell with the help / version / mem commands

---

#### B1-C01.2 — Needs analysis — Accessibility
Taking into account the standards for people with disabilities.

##### Digital accessibility in an OS project
Specific context: FerrumOS is an educational OS — its interface is exclusively a CLI (text shell). Accessibility is therefore assessed on the tools, the documentation and the readability of the code, not on a graphical interface.

##### Inclusive CLI interface
- Plain text: compatible with screen readers
- No reliance on the mouse or on colors
- Readable VGA output with high-contrast fonts

##### Accessible documentation
- Code commented in clear English
- Structured README with hierarchical headings
- ASCII diagrams included in the dossiers

##### Rust and software accessibility
- Memory safety reduces unexpected crashes
- Predictable behavior = better UX
- Minimal dependencies = smaller risk surface

---

#### B1-C02-1 — Technical audit report
Technical, functional and security audit of the project environment.

##### Audited technical environment

| Tool | Role | Justified choice |
|------|------|------------------|
| Rust nightly | Kernel compilation | Access to experimental no_std features |
| QEMU x86_64 | Execution & validation | Isolation, reproducibility, easier debugging |
| GDB | Kernel debugging | Live inspection of registers, memory, IDT |
| Git + CI/CD | Versioning & integration | Per-component traceability, automatic validation |
| cargo-bootimage | Bootable image | Builds a bootable ISO from the Rust source |

##### Identified security constraints
- Unsafe blocks limited to critical areas (IRQs, context switching, physical memory access)
- Systematic review of unsafe code — strict Rust ownership policy — tests under QEMU

---

#### B1-C02-2 — Audit methodology
Means of investigation, feedback collection, benchmark.

| Step | Description |
|------|-------------|
| **01 — State-of-the-art benchmark** | Comparative analysis: Linux, Unix, experimental microkernels. Identification of the key principles: modularity, separation of responsibilities, robustness. |
| **02 — Technical investigation** | Reading the reference guides (OSDev Wiki, phil-opp blog). Analysis of the dependencies and constraints of bare-metal development in Rust. |
| **03 — Feedback collection** | Discussions with target users (students, teachers). Iterations on the documentation and code readability based on the feedback. |
| **04 — Synthesis & opportunities** | Identified opportunity: a readable kernel that can be instrumented for educational purposes, with no competitive ambition. |

---

### A2 — TECHNICAL TRANSLATION OF THE FUNCTIONAL NEED
Specifications, costing and forward-looking vision — 7 observables: B1-C03 · B1-C04 · B1-C05

#### B1-C03-1 — Specification documentation
Technical and functional specifications covering the identified constraints.

##### Layered architecture — C4 model

```
Programs
    ↑
Services
    ↑
Drivers
    ↑
Kernel (CPU · Memory · IRQ · Scheduler)
    ↑
Bootloader
```

##### Memory management — x86_64 paging
- 4-level page tables
- Isolation between kernel space and future processes
- Custom, controlled Bump allocator

##### Scheduling — Round Robin
- CPU quantum per task
- Preemption through the timer interrupt
- Basis for evolving toward dynamic priorities

---

#### B1-C03-2 — Specifications — Accessibility
Taking digital accessibility issues into account in the specifications.

Accessibility built in from the specifications. Architectural choice: text-only CLI interface → native accessibility, with no extra effort.

##### CLI & screen readers
- Text shell = output readable by NVDA, Orca
- No reliance on color to work
- VGA contrast: white on black by default

##### Structured documentation
- Hierarchical H1/H2/H3 headings
- No information carried by color alone
- ASCII diagrams readable outside a visual context

##### Code & kernel API
- Explicit function names
- Comments in clear English
- No variables named after colors

---

#### B1-C03-3 — Accessible documents
The dossier documents follow the accessibility recommendations.

##### Document compliance — good practices applied

| Status | Criterion |
|--------|-----------|
| ✓ | Hierarchical H1 → H3 headings in all dossiers (PDF, Markdown, README) |
| ✓ | Main language declared — documents in French, code commented in English |
| ✓ | Alternative text for diagrams (ASCII descriptions included in the dossiers) |
| ✓ | Sufficient contrast in the PDF documents: black on white |
| ✓ | Readable font: Calibri / sans-serif, 11pt minimum |
| ✓ | Semantic structure: named paragraphs, consistent bullet lists |
| △ | WCAG 2.1 level AA — partial compliance goal (educational project, web UI out of scope) |

---

#### B1-C04-1 — Financial analysis
CAPEX / OPEX — optimizing production and operating costs.

##### Business model — Open source & controlled costs

| Metric | Value |
|--------|-------|
| Total CAPEX | **€0** (open-source tools) |
| OPEX / month | **~€10** (hosting + domain) |
| Estimated annual OPEX | **~€120** (full-web scenario) |
| Estimated human effort | **480 h** (dev + docs + tests) |

##### Resources & costs

| Resource | Type | Cost |
|----------|------|------|
| Rust nightly + Cargo | Open source | €0 |
| QEMU | Open source | €0 |
| GDB | Open source | €0 |
| Git + GitHub | Open source (free tier) | €0 |
| Docs hosting | Shared VPS | ~€6/month |
| Dedicated domain | Registrar | ~€12/year |

---

#### B1-C04-2 — Financial analysis — Benchmarks
Costing scenarios based on benchmarks of existing solutions.

##### 3 scenarios compared — Choice justified by the benchmark

| | S1 — Full Open Source | S2 — Dedicated cloud VPS | S3 — Premium SaaS |
|--|----------------------|--------------------------|-------------------|
| **CAPEX** | €0 | €0 | ~€500 |
| **OPEX** | ~€72/year | ~€360/year | ~€1200/year |
| **Advantages** | + Entirely free stack<br>+ Active community | + Full isolation<br>+ Managed CI/CD | + Professional support |
| **Limits** | − Limited support<br>− Manual maintenance | − Unjustified extra cost<br>− Added complexity | − Unsuited to an educational project<br>− Prohibitive cost |
| **Decision** | ✓ **CHOSEN** | | |

---

#### B1-C05-1 — Forward-looking study
Evolution and migration paths based on the technical audit.

##### Evolution roadmap — 3 horizons

| H1 — Short term (0-6 months) | H2 — Medium term (6-18 months) | H3 — Long term (18+ months) |
|------------------------------|--------------------------------|-----------------------------|
| Scheduler with dynamic priorities | Isolated user space (Ring 3) | POSIX-compatible shell |
| Minimal FAT16 file system | POSIX-like syscall table | Port of Unix tools (busybox-like) |
| Multicore support (basic SMP) | Minimal network driver (e1000) | Packaging and educational distribution |
| Automated kernel unit tests | ELF support to load binaries | Contribution to the OSDev community |

---

#### B1-C05-2 — Forward-looking study — Plain-language version
Present the evolution in a concise, accessible way.

##### FerrumOS: from foundation to ecosystem

**Analogy**: FerrumOS today is the foundation of a house. We poured the concrete, built the load-bearing walls, put up the roof frame. The house does not look like a house yet — but without this foundation, nothing that comes next can stand.

| Stage | Description |
|-------|-------------|
| **Today** | A kernel that boots, manages memory, responds to interrupts and exposes a shell. The minimum viable product — but fully under control. |
| **In 1 year** | An isolated user space, processes running side by side, a real binary loader. FerrumOS becomes something you can experiment with. |
| **In 3 years** | A complete educational OS, packaged, documented, usable in class — an open-source reference for the systems community. |

---

## Conclusion — What FerrumOS demonstrates

1. An educational project can be run with the rigor of a professional project: audit, specs, costing, risks.
2. Memory safety is not a constraint: in Rust, it is an architectural advantage built in from the design stage.
3. With €0 of CAPEX, you can build a complete engineering chain — CI/CD, tests, documentation, versioning.
4. The forward-looking roadmap anchors the project in a 3-year vision, consistent with the constraints identified during the audit.

### Available PoC — `ferrumos_PoC/`

| File | Role |
|------|------|
| `src/main.rs` | Kernel entry point |
| `src/memory.rs` | Memory management (paging, allocation) |
| `src/interrupts.rs` | Interrupt handling (IDT) |
| `src/shell.rs` | Interactive CLI shell |
| `src/allocator.rs` | Custom Bump allocator |

---

> **Thank you for your attention — Questions welcome**
