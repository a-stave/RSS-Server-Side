# Contributing to RSS-Server-Side

> This project is part of a student capstone and is not accepting public contributions. It will be open-sourced at the conclusion of the capstone in March 2027. Until then, this document exists to guide student contributions and give them practice writing important documentation.

For installation and setup instructions, refer to the project [README](https://github.com/a-stave/RSS-Server-Side/blob/main/README.md).

<br/>

## Contributions

Contributions to _RSS-Server-Side_ should follow the [GitHub flow](https://docs.github.com/en/get-started/using-github/github-flow):

1. Create a branch
2. Make changes
3. Create a pull request
4. Address review comments
5. Merge your pull request
6. Delete your branch

Feature branches should be created from existing [Issues](https://github.com/a-stave/RSS-Server-Side/issues) so that they inherit Issue metadata like milestones, deadlines, labels, etc. If a relevant Issue does not exist, create one or reach out to the team to ensure it wasn't overlooked, underspecified, or otherwise duplicates work already in-progress.

<br/>

## Before starting a change

- Always start a task from the most up-to-date `main` branch (or feature branch if related to your contribution)
- Always develop in a feature branch (naming conventions below)
- Where feasible, make sure you write unit tests within your source module, and integration tests in the `tests/` directory. If your code breaks any existing tests you may patch them yourselves, or disable it and create an Issue or alert the team Discord.
- Pull requests require at least **two** approving reviews and green tests before merging to `main`. Approvals may come from members of your team or the project lead. You can assign reviewers directly from the pull request UI to alert them of a pending PR.

| Type          | Example              |
| ------------- | -------------------- |
| Feature       | `feat/caching`       |
| Test          | `test/log-to-CLI`    |
| Bug fix       | `fix/name-collision` |
| Documentation | `docs/readme`        |

<br/>

## Submitting a PR

Before submitting your pull request, make sure that:

1. `cargo fmt --check` passes without issue
2. `cargo clippy` passes
3. `cargo test` passes

You may also want to rebase to the current `main` branch before submitting your pull request. If a merge conflict occurs you may be asked to rebase your changes and resubmit, or the project lead may do so themselves.

<br/>

## Communication

Team members are encouraged to communicate in the project Discord.
