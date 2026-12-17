<!-- Title: [TAG] Short description, using [ADD], [FIX], [DOC] or [MOVE]. One behavior, fix or decision per PR.
Keep every section, table row and checkbox. When a section or row doesn't apply, write "N/A" and a short reason. Leave a checkbox that doesn't apply unchecked.
Guide: https://github.com/ferrumos-dev/ferrumos/blob/main/docs/greenlights/objectif_complementaire_1/deliverables/CONTRIBUTING.md -->

## Change

<!-- What behavior changes, in which component (root kernel, image builder, PoC, ferrum_alloc, bench, docs), and why. -->

Closes #
<!-- No issue? Replace the line above with "No issue:" and the reason. -->

## Checks

<!-- Give the command you ran, the result and the target (host, x86_64-unknown-none, or the PoC manifest and allocator/scenario). For a row that doesn't apply, write "N/A" and why, for example "N/A: no Rust code changed".
What to verify per change: https://github.com/ferrumos-dev/ferrumos/blob/main/docs/greenlights/objectif_complementaire_1/deliverables/CONTRIBUTING.md#check-your-work -->

Tested on revision:

| Change | Command or link | Result and target |
| --- | --- | --- |
| Docs: steps followed, links opened | | |
| Rust: fmt, Clippy, host tests | | |
| Boot/input/display: `scripts/boot.py test` (describe the screen under Manual test) | | |
| PoC/allocator/bench: the component's own checks | | |

## Manual test

<!-- What a reviewer should do by hand for what CI doesn't check: keys to type, what should appear on screen, the OS or directory to follow doc steps from, PoC experiments to run by hand. If there is nothing to do by hand, write "N/A" and why. -->

## Not verified and risks

<!-- Checks you could not run and why, and what the reviewer should look at closely. Write "None" if there are none. -->

## Checklist

<!-- Check what this PR does. Leave an item unchecked when it doesn't apply. -->

- [ ] New or changed `unsafe` has a `// SAFETY:` comment, and public unsafe functions have a `# Safety` section.
- [ ] Kernel contract changed: contract doc, callers and a test updated, design issue linked.
- [ ] New dependency justified: why it's needed and proof it builds for the bare-metal target.
- [ ] Docs and indexes updated.
