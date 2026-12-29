# Working on COSMIC Niri Workspace Applet

Build the applet with `just build` and check it with `just check`. Use
`just install-user` for a source install. The applet ID and executable name
are part of existing COSMIC panel configurations.

## Branch and review workflow

1. Start on a feature branch. Use `codex/` for agent-created branches.
2. Run `just prepare-pr 'PR title'` before validation and include the
   synchronized Cargo and RPM versions. A `feat:` or `feat(scope):` title
   advances the minor version. Ordinary titles advance the patch. Use
   `just version-major` for an explicitly requested major release.
3. Run `just check` and `just rpm /tmp/cosmic-niri-workspace-rpm`. Review
   the diff. Exercise UI or IPC changes in an isolated COSMIC panel on Niri
   and record validation limits.
4. Push the branch and open a draft PR targeting `main`. Include the change
   and validation in the description. Keep review handoffs in chat.
5. Mark the PR ready after review. Merge via GitHub once **RPM validation**
   and any required reviews pass for the current head. Use
   `gh pr merge --match-head-commit` when merging with the CLI. If `main`
   advances, update the branch, prepare the version again, and rerun checks.
6. Run `just sync-main` after merging. Verify the release tag and COPR
   submission. Check each chroot before reporting the RPM as available.

## Packaging

- The applet is an optional RPM in the session's COPR. It keeps the
  `niri-workspace-applet` executable and `dev.washkinazy.NiriWorkspaceApplet`
  desktop ID so existing panel configurations can find it.
- Create the dependency archive from `Cargo.lock` and build the RPM offline.
  Keep COPR credentials in the `COPR_CONFIG` Actions secret. The COPR job
  submits a source RPM from a published tag on `main`.
- See [CONTRIBUTING.md](CONTRIBUTING.md) for versioning and retry instructions.
