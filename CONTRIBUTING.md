# Contributing to COSMIC Niri Workspace Applet

Create a feature branch and use a Conventional Commit title. Validate the
change with `just check` and `just rpm /tmp/cosmic-niri-rpm`, then open a draft
PR against `main`. Mark it ready after reviewing the checks for the current
head. Ready owner PRs and Cargo-only Dependabot PRs merge automatically once RPM validation passes.

Release Please opens a separate PR that updates the changelog and package
versions. GitHub auto-merges that PR after validation. When GitHub publishes
the tag, the release workflow submits it to the shared COPR project.
The release and merge jobs use the `RELEASE_PLEASE_TOKEN` Actions secret.

After merging, run `just sync-main`.

## Fedora builds

Merging the generated release PR publishes a version tag and GitHub release.
The COPR job vendors the locked Rust dependencies and submits a self-contained
source RPM. COPR builds it offline for Fedora 44, Fedora 45, and Rawhide on
x86_64 in the same project as the session package.
[Shared COPR builds](https://copr.fedorainfracloud.org/coprs/washkinazy/cosmic-niri-session/builds/)

The workflow reads its COPR connection configuration from the
`COPR_CONFIG` Actions secret. To retry a failed submission, dispatch
**Build COPR release** on `main` with the published tag. Check for an
existing queued or successful build first.
