# Working on COSMIC Niri Workspace Applet

Use `just check` for validation and `just install` to build and install a
development copy for the current user. The applet ID and executable name
are part of existing COSMIC panel configurations.

## Branch and review workflow

1. Start each change on a feature branch. Use `codex/` for agent-created branches.
2. Use a Conventional Commit title. Release Please updates the package versions
   in its generated release PR.
3. Run `just check` and `just rpm /tmp/cosmic-niri-rpm`. For changes to the
   session or applet behavior, verify the affected behavior in an isolated
   COSMIC session on Niri and record any validation limits.
4. Open a draft PR against `main` with the change summary and checks. Review
   the diff and mark the PR ready after validation of the current head.
5. Ready owner PRs and Cargo-only Dependabot PRs merge automatically after
   **RPM validation** passes. For a manual merge, use
   `gh pr merge --squash --match-head-commit` with the checked head commit.
6. Run `just sync-main` after merging. Verify the generated release PR,
   release tag, and COPR submission. Check each chroot before reporting
   an RPM as available.

Markdown-only PRs use a lightweight diff check for auto-merge. Skip local build
and test commands for these PRs. Markdown-only pushes to main skip Release
Please and COPR.

## Packaging

- The applet is an optional RPM in the session's COPR. It keeps the
  `niri-workspace-applet` executable and `dev.washkinazy.NiriWorkspaceApplet`
  desktop ID so existing panel configurations can find it.
- Create the dependency archive from `Cargo.lock` and build the RPM offline.
  Keep COPR credentials in the `COPR_CONFIG` Actions secret. The COPR job
  submits a source RPM from a published tag on `main`.
- See [CONTRIBUTING.md](CONTRIBUTING.md) for versioning and retry instructions.

RPM validation builds and tests the binary package for source changes. A
verified version-only Release Please PR builds the source RPM and checks
that release metadata agrees. COPR builds the published binary packages.
