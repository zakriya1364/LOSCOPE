# Contributing to LOSCOPE

Thank you for wanting to contribute to LOSCOPE! This project helps Android and custom ROM developers analyze logcat output more effectively.

## Branch Conventions

- **main** — Production-ready code only. Protected branch; do not push directly.
- **dev** — Integration branch for feature development. All PRs target `dev`.
- **feature/\*** — New feature branches. Create from `dev`.
- **bugfix/\*** — Bug fix branches. Create from `dev` or `main` for small fixes.
- **release/\*** — Release preparation branches. Created from `dev` for a planned release.

## Commit Conventions

Conventional Commits are encouraged (but not strictly required):

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

Types:
- `feat` — New feature
- `fix` — Bug fix
- `docs` — Documentation changes
- `style` — Formatting, missing semi-colons, etc. (no code change)
- `refactor` — Code refactoring
- `test` — Adding missing tests
- `chore` — Maintenance tasks

Example: `feat(parser): add threadtime format support`

## Pull Request Requirements

1. **Branch** — Push to a feature/bugfix branch, open a PR targeting `dev`.
2. **Scope** — Keep PRs focused. One feature or bug fix per PR.
3. **Tests** — Every new feature or bug fix must include meaningful tests.
4. **CI** — CI must pass on the PR branch before merging. Fix any clippy warnings or test failures.
5. **Documentation** — Update README, docs, or comments as needed for any visible behavior change.
6. **No secrets** — Never commit API keys, tokens, or credentials.
7. **Atomic commits** — Each commit should be self-contained and describe a single change.

## Testing Requirements

- Every implemented feature must have meaningful tests.
- Use synthetic test fixtures — never use private user logs as test data.
- Test valid entries, different priorities, invalid timestamps, malformed entries, empty files, multiline messages, stack trace grouping, error counting, filtering, JSON serialization, and privacy redaction.
- Do not weaken tests merely to make CI pass.
- Run `cargo test` locally before opening a PR.

## Code Quality Expectations

- Run `cargo fmt --all -- --check` before committing.
- Run `cargo check --locked` before committing.
- Run `cargo clippy --all-targets --all-features -- -D warnings` and fix all warnings.
- Follow the existing module structure in `src/`.
- Keep parsing, analysis, reporting, and CLI responsibilities separate.
- Add `#[cfg(test)]` modules where appropriate; do not add tests to a single monolithic test file.

## License

By contributing to LOSCOPE, you agree that your contributions will be licensed under the Apache-2.0 license.

## Code of Conduct

This project is community-driven. Please be respectful and constructive in all interactions.
