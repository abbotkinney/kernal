# Preserved material outside the runtime

This directory keeps useful historical, removed, or out-of-scope artifacts without presenting them as active runtime components.

## Removed components

- `removed/github-actions-ci.yml`: preserved copy of the former Rust CI workflow. It used a GitHub-hosted `ubuntu-latest` runner to run `cargo fmt --all`, `cargo test --all-targets`, and `cargo clippy --all-targets -- -D warnings`. The active workflow was removed from `.github/workflows/ci.yml` to stop automatic GitHub Actions checks after the observed run failed before runner assignment (`runner_id=0`, no steps). This archive copy is historical documentation only; it is not an active workflow and does not start a runner.

## Preserved design and simulation material

- `out-of-scope/CHIRP_DICTIONARY_INTEGRATION.md`: prior cross-project CHIRP plan, preserved verbatim; not part of this Kernel delivery.
- `simulations/kernel-fast-forward.html`: interactive fictional lifecycle simulation; it does not alter a live Kernel.

Archived files are retained for provenance and possible recovery. Their presence does not mean they are active runtime components.
