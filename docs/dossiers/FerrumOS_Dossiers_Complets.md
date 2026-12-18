# FerrumOS — Detailed Dossiers (Compilation)

> Compilation of the 5 detailed dossiers of the **FerrumOS** project, an operating system developed entirely in Rust with a pedagogical and experimental approach.
>
> The source PDFs in this folder are in French; this page is an English rendering of their content.

## Table of contents

1. [Dossier 1 — Client Needs & Scope](#dossier-1--client-needs--scope)
2. [Dossier 2 — Technology Context & Compliance](#dossier-2--technology-context--compliance)
3. [Dossier 3 — Specifications & Architecture](#dossier-3--specifications--architecture)
4. [Dossier 4 — Costing & Technical Sizing](#dossier-4--costing--technical-sizing)
5. [Dossier 5 — Impacts, Risks & Responsibility](#dossier-5--impacts-risks--responsibility)

---

## Dossier 1 — Client Needs & Scope

### 1. Vision and strategic goals

FerrumOS is an operating system developed entirely in Rust with a pedagogical and experimental approach.

The goal is to master the fundamental layers of a modern OS: boot, memory management, interrupts, scheduling and kernel architecture.

The project aims for deep understanding rather than competing with existing systems.

### 2. Stakeholder analysis

- The main users are systems computing students and low-level developers.
- Teachers and evaluators are an indirect stakeholder.
- Expectations focus on readability, justification of the technical choices and methodological rigor.

### 3. Detailed personas

- **Persona 1**: A systems student who wants to understand the internal mechanisms of an OS.
- **Persona 2**: An experienced developer who wants to experiment with kernel modules and scheduling algorithms.

Their needs include clear documentation, modularity and a testable environment.

### 4. Product backlog and prioritization

The **MoSCoW** method was used to prioritize the features.

- **Must Have**: Bootloader, minimal kernel, memory paging, interrupts, minimal shell.
- **Should Have**: Logs, advanced multitasking.
- **Could Have**: Simple file system.
- **Won't Have**: Graphical interface, advanced multi-user.

### 5. MVP definition

The MVP is a system able to boot in a virtual machine, initialize memory, handle interrupts and run a minimal shell.

Validation relies on stability in the QEMU environment and on the absence of critical memory errors.

### Explanatory diagram — MVP scope

```
[QEMU / VM]
      |
      v
[Bootloader]
      |
      v
[Minimal kernel]
  |     |      |
  |     |      +--> Interrupts
  |     +---------> Memory management (paging)
  +---------------> Minimal shell (CLI)

MVP goal: stable boot + memory + interrupts + shell
```

### Table — Role and priority of the blocks

| Block | Role in the MVP | Priority |
| --- | --- | --- |
| Bootloader | Starts the boot process | Must Have |
| Minimal kernel | Execution base of the system | Must Have |
| Memory paging | Memory management and isolation | Must Have |
| Interrupts | Handling hardware / system events | Must Have |
| Minimal shell | CLI user interaction | Must Have |
| Logs | Observability and debugging | Should Have |
| Advanced multitasking | Advanced concurrent execution | Should Have |
| Simple file system | Basic persistence | Could Have |
| Graphical interface | Outside the MVP scope | Won't Have |

### MVP validation checklist

- **Criterion 1**: Reproducible boot in QEMU
- **Criterion 2**: No critical memory error
- **Criterion 3**: Minimal shell runs after boot

---

## Dossier 2 — Technology Context & Compliance

### 1. Benchmark and state of the art

A conceptual comparative analysis with modern Unix systems was carried out.

FerrumOS deliberately adopts a simplified architecture to make it easier to understand.

The study shows the value of a controlled, modular kernel for learning.

### 2. Technology choice: Rust

- Rust was chosen for its native memory safety and its ownership model.
- Limiting `unsafe` blocks drastically reduces the risk of memory corruption.
- The language provides low-level control suited to kernel development.

### 3. Security audit

- Strict isolation between kernel and user space.
- Manual audit of critical areas.
- Robustness tests and load scenarios.

### 4. Legal compliance and accessibility

- No personal data collected: no GDPR impact.
- Documentation structured according to digital accessibility principles.
- Keyboard navigation and contrast validated.

### 5. Skills matrix

- **Rust**: intermediate level, growing into kernel work.
- **Systems architecture**: continuous progress.
- **CI/CD and version control**: mastered.

### Explanatory diagram — Role of Rust in FerrumOS

```
[Kernel development]
        |
        +--> Low-level control
        +--> Performance
        +--> Memory safety (ownership)
        +--> Fewer memory corruptions
                 |
                 +--> Limited unsafe blocks
```

### Explanatory diagram — Separation of spaces

```
[User space]
     | (system calls / interface)
     v
----------------------------
[Protection boundary]
----------------------------
     |
     v
[Kernel space]
 - memory
 - interrupts
 - scheduler
 - drivers
```

### Table — Compliance and security areas

| Area | Stated measure | Expected effect |
| --- | --- | --- |
| Security | Kernel / user isolation | Lower risk of propagation |
| Quality | Manual audit of critical areas | Sensitive points checked |
| Robustness | Load tests | Unstable behavior detected |
| Compliance | No personal data | No GDPR impact |
| Accessibility | Keyboard navigation + contrast | More inclusive documentation |

---

## Dossier 3 — Specifications & Architecture

### 1. General architecture (C4 model)

- Layered architecture: **Boot → Kernel → Drivers → Services → Programs**.
- The kernel is the decision-making core (CPU, memory, interrupts).
- Services progressively extend the features.

### 2. Memory management

- Implementation of x86_64 paging.
- Strict isolation of memory spaces.
- Custom, controlled allocator.

### 3. Scheduling

- **Round Robin** algorithm for the MVP.
- Possible evolution toward priorities and multiprocessor support.

### 4. Design and user journey

- Minimalist CLI shell.
- Journey: **Boot → Kernel → Shell → Commands**.
- Deliberately plain approach for educational clarity.

### Explanatory diagram — Layered architecture

```
+---------------------------+
|         Programs          |
+---------------------------+
|         Services          |
+---------------------------+
|          Drivers          |
+---------------------------+
|          Kernel           |
| CPU | Memory | IRQ | RR   |
+---------------------------+
|        Bootloader         |
+---------------------------+
```

### Explanatory diagram — Memory management (paging, simplified view)

```
Process / Kernel
        |
        v
[Virtual address]
        |
        v
[x86_64 page tables]
        |
        v
[Physical address]

MVP constraints:
- strict isolation
- controlled allocator
- controlled memory access
```

### Explanatory diagram — Round Robin scheduling (MVP)

```
Task queue: [T1] -> [T2] -> [T3] -> [T1] -> ...

Principle:
1) CPU time given to T1
2) Quantum expires
3) Switch to the next task
4) Continuous rotation
```

### Table — States and planned evolutions

| Component | MVP state | Planned evolution |
| --- | --- | --- |
| x86_64 paging | Implementation target | Future optimizations |
| Memory isolation | Strong requirement | Continuous strengthening |
| Scheduling | Round Robin | Priorities + multiprocessor |
| Interface | Minimalist CLI shell | Richer CLI features |

---

## Dossier 4 — Costing & Technical Sizing

### 1. Technical resources

- Development with QEMU.
- Git version control and continuous integration.
- Documentation hosting and remote repository.

### 2. CAPEX / OPEX analysis

- **CAPEX**: €0 (open-source tools).
- **OPEX**: about €26/month (hosting, domain).
- **Server version projection**: +€20/month.

### 3. Viability and scalability

- Modular architecture that supports evolution.
- Projected costs kept under control at scale.
- Possible migration to bare-metal support.

### Explanatory diagram — Technical environment

```
[Dev machine]
   |
   +--> QEMU (VM tests)
   +--> Git (versioning)
   +--> CI/CD (validation)
   +--> Remote repository + documentation
```

### Table — CAPEX / OPEX

| Category | Source value | Explanatory comment |
| --- | --- | --- |
| CAPEX | €0 | Open-source tools, no initial hardware spending |
| Current OPEX | ~€26/month | Hosting + domain |
| Server projection | +€20/month | Extra capacity / services |

### Explanatory diagram — Cost projection

```
Current monthly OPEX            : ########################## 26
Projection + server version     : ############################################## 46
```

**Reading:**
- Current base = €26/month
- With a server version = €46/month (estimate)

### Scalability

- Modularity reduces the cost of change.
- Bare-metal migration is presented as a possible technical evolution.

---

## Dossier 5 — Impacts, Risks & Responsibility

### 1. Risk matrix

- **Memory bug**: critical impact, mitigated through intensive testing.
- **Technical complexity**: continuous documentation.
- **Skill growth**: gradual.

### 2. Green IT & CSR

- Minimalist code.
- Resource optimization.
- No unnecessary dependencies.

### 3. Resilience & continuity

- Regular Git backups.
- Stable VM images.
- CI/CD pipeline for continuous validation.

### Table — Risks and impacts

| Risk / area | Impact | Measure / observation |
| --- | --- | --- |
| Memory bug | Critical | Mitigated through intensive testing |
| Technical complexity | High (implicit) | Continuous documentation |
| Skill growth | Gradual | Incremental, manageable approach |
| Green IT & CSR | Positive | Minimalist code, optimization, few dependencies |
| Continuity | Positive | Git backups, VM images, CI/CD |

### Explanatory diagram — Resilience / continuity loop

```
[Development]
      |
      v
[Git commit] -> [Backup]
      |
      v
[CI/CD pipeline]
      |
      v
[Continuous validation]
      |
      v
[Stable VM image]
      |
      +--> quick recovery / continuation
```

### Explanatory diagram — Green IT logic

```
Fewer dependencies
        +
Minimalist code
        +
Resource optimization
        =
Better-controlled software footprint
```
