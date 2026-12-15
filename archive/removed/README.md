# Removed component record: GitHub Actions CI runner

**Status:** Removed from the active repository; original workflow preserved here.

**Original path:** `.github/workflows/ci.yml`

**Preserved copy:** `archive/removed/github-actions-ci.yml`

## What it was

A GitHub Actions workflow that requested a GitHub-hosted `ubuntu-latest` virtual machine (runner) whenever configured pushes or pull requests occurred.

## What the runner did

The workflow used that temporary hosted machine to:
1. Check out the repository.
2. Install the stable Rust toolchain with rustfmt and Clippy.
3. Run `cargo fmt --all`.
4. Run `cargo test --all-targets`.
5. Run `cargo clippy --all-targets -- -D warnings`.

The runner was CI infrastructure. It was not Venice Kernel's MEP mission executor and was not required for the Kernel runtime code to exist.

## Why it was removed

The observed GitHub Actions run failed before runner assignment: `runner_id=0`, empty runner name, and no executed steps. That failure did not establish that the Rust source or tests failed. The workflow was removed to stop relying on that automatic CI path.

## Consequences of removal

- Pushes and pull requests no longer trigger these checks through this workflow.
- Formatting, compilation, tests, and Clippy are not automatically verified by this workflow.
- The Kernel source, MEP lifecycle, demos, and tests remain in the repository.
- No replacement runner or CI service was configured as part of this removal.

## Recovery

The original workflow is preserved in `github-actions-ci.yml`. It can be reviewed or adapted if CI is reintroduced. Do not restore it blindly without deciding which runner infrastructure should execute it.

This record is historical. It is not an active GitHub Actions workflow.
