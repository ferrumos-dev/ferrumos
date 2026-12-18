# Glossary · kernel heap (mandatory objective 1)

This glossary explains the technical words used in documents 01 to 10. It is meant for a reader who knows neither Rust nor the internals of an operating system. Each definition says what the word means **for FerrumOS**, without trying to be exhaustive.

[Back to the folder](README.md)

## The system

| Term | In plain words |
| --- | --- |
| Kernel | The core of the operating system, which manages memory, the processor and the hardware for all the other programs. An error in the kernel stops the whole machine. |
| Monolithic kernel | A kernel in which all the services (memory, drivers, scheduler) share the same space. It is fast, but a corruption affects the whole system. |
| PoC | *Proof of Concept*, a prototype that shows an idea works. The kernel measured here is the one from the scheduling PoC. |
| Scheduler | The part of the kernel that decides which task uses the processor, and for how long. |
| Context switch | The moment the processor actually moves from one task to another. The PoC cannot do this yet, which limits the concurrency tests. |
| Contention | Several pieces of work waiting for the same lock at the same time. |
| Shell | The system's command-line interface. |
| Driver | The code that operates a device (keyboard, screen, serial port). |
| Interrupt | A signal from the hardware (timer, keyboard) that interrupts the running program to run a short piece of code, the interrupt handler. |
| Lock (spinlock) | A mechanism that prevents two pieces of work from modifying the same data at the same time. A spinlock waits in a loop for the lock to be released, which blocks everything if it is never released. |
| Page, frame, mapping | Memory is divided into 4 KiB pages. A frame is a page of physical memory. Mapping means associating an address used by the program with a real frame. |
| Panic | A deliberate stop of the kernel when it meets a situation it cannot handle. |

## Memory and allocators

| Term | In plain words |
| --- | --- |
| Heap | The memory reserve where the kernel takes space when it needs it, then gives it back. In FerrumOS it is 100 KiB. |
| Allocation, free | Taking a piece of the heap (allocation), then giving it back (free). |
| Allocator | The code that decides which piece of the heap to give to each request, and that takes back the returned pieces. It is what this folder replaces. |
| Block | A piece of memory handed out by the allocator. A *live* block is one that has been taken and not yet given back. |
| B, KiB | Byte, and kibibyte (1 KiB = 1,024 bytes). The French documents write these as o and Kio. |
| Pointer allocator (bump) | The original allocator. It moves a cursor forward at each request and only goes back to the start once **everything** has been given back. It is very fast but never reuses memory returned piece by piece. |
| Linked list (candidate A) | An allocator that keeps the list of free areas, sorted by address. It is the chosen solution. |
| Hole | A free area of the heap, in the linked list. |
| First fit | Selection rule: serve a request with the first free area that is large enough. |
| Coalescing | When a returned block touches a free area, the two are merged into a single larger area. This is what prevents the heap from crumbling into pieces. |
| Fixed-size blocks, size class (candidates B and B′) | An allocator that sorts requests into standard sizes (16, 32, 64… 2,048 B), like boxes of different sizes. Each size is a class. |
| Reclaim (B′) | An addition made to B: when memory runs out, the empty boxes of all classes are given back and merged, then the request is retried. |
| TLSF, buddy, slab | Three other allocator families studied in the state of the art. TLSF aims for constant time, buddy splits memory into powers of two, slab keeps reserves per object type. |
| Alignment | Some data must start at an address that is a multiple of 8, 16 or 64. The allocator must respect this without wasting space. |
| Metadata, header | The information the allocator keeps to organize itself. A header placed in front of each block costs space. Candidates A and B store their information inside the free memory, so it costs nothing. |
| Fragmentation, ‰ | Free memory is scattered in small pieces: there may be enough space in total, but not in one piece. It is measured per mille (‰). 0 ‰ means all the free memory is in a single piece. |
| Granularity | The smallest amount handed out. With a granularity of 16 B, a request for 8 bytes receives 16. |
| Exhaustion | The heap can no longer serve a request. |
| Double free | Giving the same block back twice, a programming error. The linked list detects it and refuses it. |

## Measurements and tests

| Term | In plain words |
| --- | --- |
| QEMU | Software that simulates a complete computer. The kernel boots and is tested in it as on a real machine. |
| Host benchmark, kernel benchmark | Two ways of measuring with the same scenarios. The host benchmark runs the allocators as an ordinary program on the PC, which gives precise timings. The kernel benchmark runs them in the real kernel, under QEMU. |
| Bootable image | A file containing a kernel ready to boot. Each experiment has its own, so that it starts from a fresh heap. |
| Test harness | The code that runs the tests in the kernel, prints their results and tells QEMU whether everything passed. |
| Seed | The starting number of a pseudo-random sequence. The same seed gives exactly the same sequence of requests again, which makes the measurements replayable. |
| Deterministic value | A measurement that always gives the same result (number of iterations, errors, bytes). These are judged first, because timings vary. |
| ns, µs, cycles | Nanosecond (billionth of a second), microsecond (millionth). Cycles count the clock ticks of the simulated processor; under QEMU they vary by 15 to 20%. |
| p50, p99 | Median, and the value below which 99% of the measurements fall. The p99 describes the slow cases, not the average. |
| Worst case | The slowest operation observed. For a kernel, it often matters more than the average. |
| O(1), O(n), O(n²) | How the cost grows with the size of the problem: constant, proportional, or proportional to the square (a problem twice as big costs four times as much). |
| Baseline | The recorded reference values. A measurement that falls outside them makes the automatic check fail. |
| Regression | An unintended step backward: something that worked no longer works. |
| `RECORD` | The result line each experiment writes, which the scripts read to compare the measurements. |

## Rust and development tools

| Term | In plain words |
| --- | --- |
| Rust | FerrumOS's programming language, designed to avoid memory errors. |
| `no_std` | Rust code written without the standard library, because there is no operating system underneath. This is the case for the kernel and the allocator. |
| Crate | A Rust library. `ferrum_alloc` is ours. `linked_list_allocator`, `talc` and `rlsf` are public crates we studied. |
| `unsafe` | Part of the code where Rust cannot check memory safety by itself. Each block carries a `SAFETY` comment explaining why it is correct. |
| `GlobalAlloc`, `Layout` | The interface Rust requires from every allocator, and the description of a request (size and alignment). |
| `Box`, `Vec`, `String` | The Rust structures that take memory from the heap: a value, a list, a text. |
| Cargo feature | A build option. It lets you choose the kernel's allocator, including the old one to replay the "before". |
| Nightly, toolchain | The toolchain is the set of tools that compile the code. Nightly is the experimental version of Rust the kernel needs; it is pinned to a date so that everyone gets the same result. |
| Release | Optimized build, the one used to measure timings. |
| CI | Continuous integration: on every change, GitHub automatically builds, tests and measures the project. |
| Commit, PR, merge, issue | A commit records a change. A PR (*pull request*) proposes to integrate it and allows it to be reviewed. The merge integrates it into the main branch. An issue is a tracking ticket. |
| ADR | *Architecture Decision Record*: an entry in the register of technical decisions. |

## Research watch

| Term | In plain words |
| --- | --- |
| Research watch | The organized tracking of what is published on our subject: new releases, articles, discussions. |
| Digest | The weekly summary of the news automatically spotted in the tracked sources. |
| RSS | A feed format that lets you automatically receive a site's new articles. |
| Webhook | An address that lets a program post a message automatically, here in the team's Discord channel. |

## Landmarks specific to this folder

| Landmark | Meaning |
| --- | --- |
| C1 to C7 | The seven success criteria set in note 01 before any measurement of the solutions. |
| exp1 to exp6 | The six memory experiments. exp1: a sequence of 10,000 varied requests. exp2: is returned memory reused? exp3: fill, give everything back, start again. exp4: page cycles. exp5: under interrupts. exp6: profile change, small blocks then large ones. |
| `long_run` | Host benchmark scenario: 100,000 requests without ever giving everything back, to imitate a kernel that runs for a long time. |
| A, B, B′, X | The compared candidates: A linked list, B fixed-size blocks, B′ fixed blocks with reclaim, X TLSF for exploration. |
