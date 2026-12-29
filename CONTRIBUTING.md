# Contributing to COSMIC Niri Workspace Applet

Create a feature branch, choose a PR title, and prepare the package version.

```sh
just prepare-pr 'fix: describe the change'
just check
just rpm /tmp/cosmic-niri-workspace-rpm
```

The version is calculated from `origin/main`. Titles beginning with
`feat:` or `feat(scope):` advance the minor version. Other ordinary titles
advance the patch. For an explicitly requested major release, run
`just version-major` and use the title it prints.

Open a draft PR against `main`. Describe the change and checks you ran.
Merge through GitHub once required validation and reviews pass. If `main`
advances first, update your branch and prepare the version again.
After merging, run `just sync-main`.

## Fedora builds

A validated merge to `main` publishes a version tag and GitHub release.
The COPR job vendors the locked Rust dependencies and submits a self-contained
source RPM. COPR builds it offline for Fedora 44, Fedora 45, and Rawhide on
x86_64 in the same project as the session package.
[Shared COPR builds](https://copr.fedorainfracloud.org/coprs/washkinazy/cosmic-niri-session/builds/)

The workflow reads its COPR connection configuration from the
`COPR_CONFIG` Actions secret. To retry a failed submission, dispatch
**Build COPR release** on `main` with the published tag. Check for an
existing queued or successful build first.
