# Pull request title: Improve onboarding and CI: Quickstart, CONTRIBUTING, CI workflow, Dependabot, and toolchain

This PR adds several changes to improve developer onboarding and project hygiene:

- Replace the local-path dependency example in README with a crates.io-style / git-based example and add a concise Quickstart that new users can copy-paste.
- Add a GitHub Actions workflow that runs `cargo fmt -- --check`, `cargo clippy`, and `cargo test` on pushes and PRs.
- Add CONTRIBUTING.md with guidance for contributors.
- Add lightweight issue and PR templates to standardize reports and submissions.
- Add Dependabot configuration to keep Cargo dependencies up to date.
- Add a rust-toolchain file to pin the toolchain for reproducible builds.

These changes aim to make it easier for new users to get started and for contributors to submit reliable changes.
