<!-- Title: [TAG] Short description, using [ADD], [FIX], [DOC] or [MOVE]. One behavior, fix or decision per PR.
Guide: https://github.com/ferrumos-dev/ferrumos/blob/main/docs/greenlights/objectif_complementaire_1/deliverables/CONTRIBUTING.md -->

## Change

<!-- What behavior changes, in which component (root kernel, image builder, PoC, ferrum_alloc, bench, docs), and why. -->

Closes #

## Checks

<!-- Keep the rows that apply and delete the others. Target = host, x86_64-unknown-none, or the PoC manifest and allocator/scenario.
What to verify per change: https://github.com/ferrumos-dev/ferrumos/blob/main/docs/greenlights/objectif_complementaire_1/deliverables/CONTRIBUTING.md#check-your-work -->

Tested on revision:

| Change | Command or link | Result and target |
| --- | --- | --- |
| Docs: steps followed, links opened | | |
| Rust: fmt, Clippy, host tests | | |
| Boot/input/display: `scripts/boot.py test` (describe the screen under Manual test) | | |
| PoC/allocator/bench: the component's own checks | | |

## Manual test (optional)

<!-- Only for what CI doesn't check: keys to type, what should appear on screen, the OS or directory to follow doc steps from, PoC experiments to run by hand. Delete this section if CI covers everything. -->

## Not verified and risks

<!-- Checks you could not run and why, and what the reviewer should look at closely. Write "None" if there are none. -->

## If relevant

- [ ] New or changed `unsafe` has a `// SAFETY:` comment, and public unsafe functions have a `# Safety` section.
- [ ] Kernel contract changed: contract doc, callers and a test updated, design issue linked.
- [ ] New dependency justified: why it's needed and proof it builds for the bare-metal target.
- [ ] Docs and indexes updated.
