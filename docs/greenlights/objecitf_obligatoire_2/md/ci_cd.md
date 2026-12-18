# Continuous integration and delivery

**Mandatory objective 2 · Continuous validation and delivery**

Configure quality checks, builds and QEMU runs in `.github/workflows/ci.yml`. Associate each result with the revision under test.

## Workflow requirements

| Requirement | Implementation |
| --- | --- |
| Propagate failures | Preserve the exit codes from `rustfmt` and Clippy. Avoid `\|\| echo ...` and `\|\| true` on these checks. Introduce a deliberate fault to verify the behavior. |
| Reproducible builds | Use the same target JSON file and `build-std` options locally and in CI. Verify the command in a clean environment. |
| Verifiable artifact | Publish the generated image at a stable path. Set `if-no-files-found: error`. |
| Separate runtime tests | Run QEMU in a dedicated job. Save the result and logs with the ID of the image under test. |

## Checks and pass criteria

| Check | Proposed implementation | Pass criterion |
| --- | --- | --- |
| Quality and build | Trigger jobs on `pull_request` and `push`. Pin the verified Rust version. | Commands succeed and images are available. |
| Portable library | Run the host tests and build for `x86_64-unknown-none`. | Tests pass and Cargo produces the library for the target. |
| Standalone QEMU harness | Pin the tools, machine and timeout. Run the normal case and the negative control. | Exit codes and logs match the harness contract. |
| Integrated FerrumOS image | Test boot and observable milestones. | The image built from the revision under test emits the expected serial markers before the timeout. |

Give each check a distinct name and run it on every relevant PR before making it mandatory. Add QEMU as a required check once the launcher works on the runner. Always run each required check so its status reflects a real test. Verify the merge rule with a test PR that fails deliberately. [GitHub Actions syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax) · [GitHub check statuses](https://docs.github.com/en/pull-requests/reference/status-checks)

## Commands verified in the PoC

Run these commands from `foundation/` in the extracted PoC directory. The first four come from the README. The last reproduces the campaign script's build check with `Cargo.lock`. First install `rustfmt`, Clippy and the bare-metal target for the Rust version in use.

```sh
cargo fmt --all -- --check
cargo check --workspace --offline
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo build --lib --offline --locked --target x86_64-unknown-none
```

A Linux-hosted job would run the Linux host tests. The full `run_campaign.py` script requires macOS and uses `x86_64-apple-darwin` for the host tests and benchmark. Extract the QEMU steps into a dedicated launcher before using Linux CI. From the PoC root, run `python3 verifier_resultats.py` to verify the existing evidence files from an archived campaign. [The `x86_64-unknown-none` target](https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-none.html)

## QEMU contract and evidence retention

- **Normal run.** For the archived harness, expect QEMU exit code `33`, the marker `arch=x86_64 word_bits=64 long_mode=1`, all eight assertions and the summary `SUMMARY passed=8 failed=0`. If the suite changes, adjust the expected count to match the tests in that version.
- **Negative control.** Expect code `35` and the marker `intentional_failure_for_exit_validation`. The launcher accepts this outcome only when all expected conditions hold. Any other panic, an incomplete log or a timeout fails the job.
- **Artifacts.** Keep serial and stderr logs, a summary of each run, tool versions, configuration and the SHA of the revision actually tested. Upload the files even if the tests fail and preserve the failed status. Make missing evidence visible. [GitHub workflow artifacts](https://docs.github.com/en/actions/tutorials/store-and-share-data) · [Handling missing files in `upload-artifact`](https://github.com/actions/upload-artifact#customization-if-no-files-are-found)

**Pipeline validation.** Keep links to a normal run and a run where a deliberate fault caused a failure, along with their logs. Store Rosetta measurements with the benchmark and test images with the pipeline artifacts.

**Project status.** Set the `PROJECT_URL` variable and `PROJECT_TOKEN` secret for the [project status workflow](../../../../.github/workflows/project-status.yml). Link the task in the PR description with a closing reference such as `Closes #123`. Keep the task `In Progress` before the merge. The workflow moves it to `Done` only after an approved PR merges into `main`.

[GitHub Actions workflow](../../../../.github/workflows/ci.yml) · [Rust quality standards](./normes_rust.md) · [Test strategy](./strategie_de_tests.md)

## Configuring GitHub Actions jobs

Add these snippets to `.github/workflows/ci.yml` and validate the jobs in a PR. Name each check after what it verifies.

### Make lint failures block merging

Define `jobs.lint` with the reference PoC as its working directory. The `build-std` options in this example come from `POC/ferrumos_PoC/build_and_run_ferrumos.bat`. Verify this combination with Rust nightly and pin the version you tested before making the job mandatory.

```yaml
  lint:
    name: Rustfmt and Clippy (reference PoC)
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: POC/ferrumos_PoC
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@nightly
        with:
          components: rust-src, rustfmt, clippy
      - name: Check formatting
        run: cargo fmt -- --check
      - name: Lint the custom target
        run: |
          cargo clippy --locked --target x86_64-ferrumos.json \
            -Zbuild-std=core,alloc,compiler_builtins \
            -Zbuild-std-features=compiler-builtins-mem \
            -Zjson-target-spec -- -D warnings
```

Introduce a formatting error in a test PR and confirm that `lint` fails. Fix the formatting, then trigger a reproducible warning separately to check that Clippy failures propagate. Remove the deliberate changes before merging. Handle any accepted warning as close as possible to the code that triggers it, following the Rust standard. [Clippy in CI](https://doc.rust-lang.org/clippy/continuous_integration/index.html)

### Match the reference image build

Set the working directory explicitly in the `build-reference-poc` job. The `test -s` command fails the step if the image is missing or empty. Use the verified path in the upload step and add `if-no-files-found: error` under `with`.

```yaml
      - name: Build the reference image
        working-directory: POC/ferrumos_PoC
        run: |
          cargo bootimage --target x86_64-ferrumos.json \
            -Zbuild-std=core,alloc,compiler_builtins \
            -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec
          test -s target/x86_64-ferrumos/debug/bootimage-ferrumos.bin
```

### Publish the image built by the graphics PoC

Configure these steps in `build-graphics-poc` after installing Rust. The `POC/ferrum_Poc_graphic/build.rs` script writes `ferrumos_graphic-bios.img` to `OUT_DIR`. Use a separate Cargo target directory to identify the image from this build.

```yaml
      - name: Install the graphics kernel target
        run: rustup target add --toolchain nightly x86_64-unknown-none
      - name: Build and prepare the graphics image
        working-directory: POC/ferrum_Poc_graphic
        shell: bash
        run: |
          export CARGO_TARGET_DIR="$RUNNER_TEMP/ferrumos-graphics-target"
          make build
          mapfile -t images < <(find "$CARGO_TARGET_DIR" -name ferrumos_graphic-bios.img)
          test "${#images[@]}" -eq 1
          test -s "${images[0]}"
          cp "${images[0]}" "$RUNNER_TEMP/ferrumos_graphic-bios.img"
      - uses: actions/upload-artifact@v4
        with:
          name: ferrumos-graphics-bootimage
          path: ${{ runner.temp }}/ferrumos_graphic-bios.img
          if-no-files-found: error
```

Check where the image came from and verify that the upload fails if it is missing. For the scheduler, run `make build` in `POC/ferrum_Poc_adaptative_sheduller/`. [Managing artifacts](https://docs.github.com/en/actions/tutorials/store-and-share-data)

### Add the QEMU check in two steps

Create `scripts/test_qemu_banc.py` from the bare-metal build and QEMU run steps in `run_campaign.py`. Pass the normal and negative-control images as arguments. Call `subprocess.run` with `check=False`, captured console output and a 30-second timeout. Write one log per image, then check the exit code and markers against the contract above. Return a nonzero status on timeout or any unexpected result.

Once the launcher is in place and verified, add a dedicated job to `.github/workflows/ci.yml`. It prepares the evidence directory before the test, runs the check with failures enabled and uploads the traces even if the check fails. Test the integrated image's boot contract in a separate job with its own markers. The standalone harness exit codes are specific to its exit device.

```yaml
      - name: Upload QEMU traces
        if: ${{ !cancelled() }}
        uses: actions/upload-artifact@v4
        with:
          name: ferrumos-qemu-traces
          path: resultats-ci/
          if-no-files-found: error
```

Associate the result and logs with the tested revision. Document each scenario, expected exit code and expected markers. [GitHub Actions conditions](https://docs.github.com/en/actions/reference/workflows-and-actions/expressions#status-check-functions)
