# Automating kernel tests in QEMU

> **Additional objective 2** (October 17, 2026 follow-up)
>
> Automate tests in QEMU and retain the results to make runs easier to compare
> and catch regressions.
>
> Elias Lebrun (CI/CD) owns this work. It builds on Rayan Benhabiles' test
> harness on branch `test/memory` in `POC/ferrum_Poc_adaptative_sheduller`.

---

## 1. How it works

For each kernel change, CI boots every test image in QEMU, records measurements,
compares them against reference values (the **baseline**) and the previous run,
and **fails the run on a regression**.

```
 push / PR
    │
    ▼
 cargo test --no-fail-fast        7 QEMU images for capacity tests and experiments 1 to 6
    │  (serial output)
    ▼
 results.py collect  ──►  results.json   status of each image and RECORD lines
    │
    ▼
 results.py compare  ──►  report.md      baseline and previous run → ✅ / ❌
    │
    ├─► summary on the GitHub Actions run page
    ├─► downloadable artifact (90 days)
    └─► on main, commit to the test-results branch (permanent history)
```

## 2. Running the tests

### Locally

Install Python 3 and set up the environment described in
`POC/ferrum_Poc_adaptative_sheduller/test_environment.md`
(Rust `nightly-2026-01-15`, `bootimage` 0.10.3 and QEMU).

```sh
cd POC/ferrum_Poc_adaptative_sheduller
make test
```

You can also run the script from the repository root.

```sh
bash scripts/kernel_tests/run.sh
```

The script writes results to `kernel-test-results/`, which Git ignores.

| File | Contents |
|---|---|
| `kernel-tests.log` | Full `cargo test` output, including the build and each image's serial output |
| `results.json` | Structured results with each image's status, `RECORD` measurements and tool versions |
| `report.md` | Human-readable comparison against the baseline |

To compare against an earlier run, use `bash scripts/kernel_tests/run.sh --previous ancien/results.json`.

The script exits with `0` if everything passes, `1` if a test fails or a regression occurs, and `2` if a tool is missing.

### In CI

The workflow in `.github/workflows/kernel-tests.yml` runs on every push or pull request
that changes the scheduler PoC, the test scripts or the workflow itself. You can also
start it manually with *Run workflow*.

| Job | Purpose |
|---|---|
| `results-tool` | Runs the `results.py` self-tests in a few seconds without QEMU |
| `qemu-tests` | Installs QEMU and the pinned toolchain, runs `run.sh` and publishes the report in the run summary and the `kernel-test-results-<commit>` artifact |
| `store-results` | Appends the run to the `test-results` branch on `main` only |

## 3. How the baseline detects regressions

`POC/ferrum_Poc_adaptative_sheduller/tests/baseline.json` sets a rule
(`min`, `max` or `equals`) for each measurement. Experiment 2 uses these rules.

```json
"exp2_long_lived_vs_churn": {
  "iterations": { "min": 99 },
  "errors":     { "max": 0 },
  "used_after": { "max": 101632 }
}
```

The run fails if any of the following happens.

- A test image fails, crashes or never finishes (`[failed]`, timeout or triple fault).
- An expected image (`expected_suites`) does not run.
- A measurement violates its rule, for example if experiment 2 drops below 99 iterations.
- The output no longer includes a measurement listed in the baseline.

**Why keep a baseline?** The experiments already check `errors == 0` and detect
lost frames. However, experiment 2 currently *passes* after completing just 99 of
10,000 iterations. It records the count without imposing a threshold. A drop to
10 iterations would go unnoticed without the baseline.

**Only deterministic values have rules.** These include iterations, errors and memory
usage. QEMU emulates cycles without hardware acceleration, so cycle counts can vary
by up to 20% between identical runs. The report shows the counts and their changes.
They never cause a run to fail.

### Updating the baseline

When a change intentionally improves a result, as in the allocator optimization
cycle for objective D, raise the baseline **in the same pull request**. For example,
set `"iterations": { "min": 10000 }` for experiment 2. Future runs must meet this
new minimum. The PR report shows the difference between the two runs as evidence
of the improvement.

### Adding a measurement

1. Use `testing::Record { .. }.report()` in the kernel to emit a line in this format.
   `RECORD name=<name> iterations=… errors=… used_before=… used_after=… cycles=…`
2. Add its rule to `baseline.json`. Otherwise the report flags it as having no rule.
3. Add any new test image (`tests/experiment_N.rs`) to `expected_suites`.

## 4. Retaining results

| Location | Retention | Contents |
|---|---|---|
| GitHub Actions run artifact | 90 days | `kernel-tests.log`, `results.json`, `report.md` |
| `test-results` branch | Permanent | `runs/<date>_<commit>/` for each push to `main`, `history.csv`, `latest.json` |

`history.csv` contains one row per measurement per run
(`date, commit, branch, status, record, iterations, errors, used_before, used_after, cycles`).
Open it in a spreadsheet to plot a measurement over time.

`latest.json` holds the latest run on `main`. Every CI run, including PR runs,
compares its results against this file and reports the differences.

The `test-results` branch contains results only. CI is the only writer.

## 5. Known limitations

- **CI and reference environments differ.** GitHub runners use Ubuntu's version of
  QEMU instead of 11.1.0. This affects cycle counts. Deterministic values stay the
  same. Each `results.json` records the actual versions.
- **Tests cover only the scheduler PoC.** It is the only PoC with a harness.
  Once the PoCs merge at milestone M1, point `POC_DIR` at the shared codebase.
- **No real concurrency yet.** The multitasking part of experiment 5 cannot run
  until the scheduler performs context switches.
- **The organization must grant `GITHUB_TOKEN` write access** for `store-results`
  to push to `test-results` (*Settings → Actions → Workflow permissions*).
  Without that permission, CI retains only the artifacts.

## 6. Files

| File | Purpose |
|---|---|
| `scripts/kernel_tests/run.sh` | Common entry point for local and CI runs |
| `scripts/kernel_tests/results.py` | `collect` (log → JSON), `compare` (baseline → report), `history` (JSON → CSV) |
| `scripts/kernel_tests/test_results.py` | Parser and comparison self-tests |
| `scripts/kernel_tests/store_history.sh` | Commits CI results to `test-results` |
| `POC/ferrum_Poc_adaptative_sheduller/tests/baseline.json` | Reference values |
| `.github/workflows/kernel-tests.yml` | CI workflow |
