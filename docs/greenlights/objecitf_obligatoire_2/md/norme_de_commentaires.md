# FerrumOS code commenting standard

Mandatory objective 2 · Code quality and maintainability · December 2, 2026

**Write all FerrumOS code comments in English.** This guide uses short English sentences that contributors can adapt to their own code.

A reader new to Rust should understand what the file does, how its steps fit together and what must stay true when the code changes. **Comment each logical section that needs an explanation.** Straightforward assignments and return statements usually speak for themselves.

## Which comment to use

| Format | Where to put it | What to explain |
| --- | --- | --- |
| `//!` | At the top of a file that defines a Rust module | The module's role, its place in the kernel and any rules shared by its functions. |
| `///` | Immediately before a public item or an internal function with an important contract | What the caller gets, units, side effects, limits and relevant failure cases. Rustdoc reads this documentation. |
| `//` | Above a step or group of statements | Why the code uses a particular order, condition, lock or special case. |
| `// SAFETY:` | Immediately before the `unsafe` block or `unsafe` implementation | What makes the operation valid here and how the code guarantees it. |
| Test comment | Above a scenario whose purpose needs clarification | The behavior the test protects and what would count as a regression. |

`#[cfg(...)]` selects code based on the target or configuration. Explain its role when the distinction affects how someone reads the file, for example when an operation exists only in the kernel running without a host OS. In Python and assembly files, use the language's own comment syntax and follow the same English-language rule.

## Reading a file from top to bottom

1. **Start with the module's role.** In one or two sentences, explain what it produces or owns. For example, say whether a memory module measures heap usage or allocates blocks.
2. **Describe the interface.** Start with a simple verb such as `Returns`, `Reads`, `Validates` or `Releases`. Explain units and special values. `Option` means a value may be absent. `Result` distinguishes success from an error the caller must handle. Add `# Errors`, `# Panics` or `# Safety` when the contract calls for it.
3. **Explain difficult steps.** If order matters, say why. If the code checks a value before a calculation, explain which error that prevents. If two values must come from the same observation, describe what might change between reads.
4. **Describe the consequences.** When failure behavior matters, explain what the caller can do and the state the system is in after the failure. For locks and interrupts, identify who accesses shared state and when.
5. **Read it as a newcomer would.** Spell out necessary abbreviations on first use. For example, an `interrupt request (IRQ)` is a signal that a device sends to the processor.

## A complete example for a small module

This example shows how to describe the file's purpose, the function's contract and the reason for an internal step.

```rust
//! Checks memory usage samples and reports free space in bytes.
//!
//! The caller supplies capacity and usage from the same observation.

/// Returns the number of free bytes in a memory sample.
///
/// Returns `None` if `used_bytes` exceeds `capacity_bytes`.
/// `Some(0)` means the sample reports zero free bytes.
pub fn free_bytes(capacity_bytes: u64, used_bytes: u64) -> Option<u64> {
    // Reject inconsistent data before it can underflow the subtraction.
    if used_bytes > capacity_bytes {
        return None;
    }

    Some(capacity_bytes - used_bytes)
}
```

A reader can understand the inputs, the validity check and the result without knowing the allocator's internals. Here, *underflow* means that subtraction would yield a negative result, but `u64` represents only nonnegative integers.

## Low-level code

The `# Safety` heading documents what **the caller** must guarantee before calling an `unsafe` function. A `// SAFETY:` comment explains why **the operation inside the block** is valid. For memory access, identify relevant conditions such as alignment, address validity and access duration. For a hardware register or interrupt, specify the context and who owns the resource.

```rust
/// Reads one initialized 32-bit value from a raw pointer.
///
/// # Safety
///
/// `address` must be aligned for `u32` and valid for reading one
/// initialized `u32`. The caller must prevent concurrent writes during
/// the read.
pub unsafe fn read_sample(address: *const u32) -> u32 {
    // SAFETY: The caller guarantees alignment, a valid initialized value,
    // and no concurrent writes for this read.
    unsafe { address.read() }
}
```

During review, look for **a reason you can verify**. `// SAFETY: This is safe.` leaves both the required condition and its guarantee unspecified. If a block contains several operations, justify the conditions each one needs.

## Short kernel examples

| Topic | Example comment |
| --- | --- |
| Boot | `// Install the interrupt handler before enabling interrupts so the CPU has a valid entry point.` |
| Memory | `// Count whole pages only. A partial page can overlap a reserved area.` |
| Timer and statistics | `// Read the tick count once so uptime and the displayed count use the same observation.` |
| Scheduling | `// Keep tasks with the same priority in arrival order so their selection is predictable.` |
| Tests | `// Zero is a valid measurement. An absent sample must be reported separately.` |

Compare these two versions to decide whether a comment adds useful information.

```rust
// Add one to the counter.
let next = ticks.saturating_add(1);

// Keep the counter at its maximum instead of wrapping back to zero.
let next = ticks.saturating_add(1);
```

The second version explains why the code uses `saturating_add`. In the actual file, keep that comment above a single copy of the statement.

## Review checklist

- [ ] All code comments, including test comments, use plain English and describe current behavior.
- [ ] Names and comments make the file's role and interface contracts clear.
- [ ] Comments specify units, edge cases and operation order whenever they affect the result.
- [ ] Every `unsafe` block or implementation has a local justification. Exposed `unsafe` functions document the caller's obligations.
- [ ] A reader can explain the reason for each key step and identify the test that protects the behavior.

The root kernel enables the `missing_docs`, `unsafe_op_in_unsafe_fn` and `clippy::undocumented_unsafe_blocks` lints. CI runs Clippy and Rustdoc. These checks catch some omissions. During review, also verify that the explanation is accurate and that the code satisfies the stated conditions.

For a lengthy decision or test protocol, put the details in the technical documentation and link to it from the comment. Update the comment in the same change as the code.

## References

- [FerrumOS Rust standards and code quality](https://github.com/ferrumos-dev/ferrumos/blob/e24e1fb2368ed505f2735c4b5777ec32f19d9547/docs/greenlights/objecitf_obligatoire_2/md/normes_rust.md)
- [FerrumOS kernel lints](https://github.com/ferrumos-dev/ferrumos/blob/e24e1fb2368ed505f2735c4b5777ec32f19d9547/Cargo.toml#L39-L44)
- [Rustdoc writing guidelines](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)
- [Unsafe code and safe interfaces](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [Clippy lint for SAFETY comments](https://rust-lang.github.io/rust-clippy/master/index.html#undocumented_unsafe_blocks)
