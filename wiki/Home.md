# SigmaOS-accessibility

SigmaOS accessibility tools and screen reader support

## Overview

`SigmaOS-accessibility` — SigmaOS accessibility tools and screen reader support. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-accessibility` provides accessibility tools used by Debian-track desktop flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-accessibility`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] accessibility integrates with Debian `orca`/`at-spi2-core` accessibility stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `orca`/`at-spi2-core` stable releases and backport safe accessibility semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every accessibility command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run accessibility tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible accessibility-fixture output for deterministic desktop/a11y testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
