# sysml-toolkit

## Workflow

An attended session works trunk-based. The trunk is `downstream`, the default
branch of the fork. `main` is an old release branch. Open no pull request.

1. Make the change on a branch in a worktree.
2. Run `cargo fmt --all -- --check`.
3. Run `cargo clippy --release --all-targets -- -D warnings`.
4. Run `cargo test --release --workspace`.
5. Show the change to the user for review. Show rendered diagrams and pages as
   images, before and after. Show other changes as a diff.
6. When the user approves, merge the branch into the trunk with a
   fast-forward. Then push.
