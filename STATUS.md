# SigmaOS-accessibility — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-accessibility` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** SigmaOS accessibility tools and screen reader support
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-accessibility` · Version `0.1.0` · Kind `accessibility` · Category `Utilities`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 3 source file(s), 971 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `anyhow`, `serde`, `serde_json`
- **CI Workflows:** `ci.yml`, `repository-hygiene.yml`, `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-accessibility.git` · Last Commit: `6007540 (2026-12-08) docs: add AI-AGENT-STATUS.md (generated working/connection status + agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** screen-reader, magnification-daemon, assistive-input
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Desktop, Wayland Compositor, UI, Audio & Accessibility)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Hyprland & Sway / wlroots (Wayland compositor & IPC); PipeWire & WirePlumber (low-latency audio/video graph); Waybar, GTK4 & Orca/AT-SPI2 (modular shell & accessibility).

- Keep compositor/UI event loops non-blocking; offload heavy I/O or IPC work to background workers.
- Respect XDG Base Directory specs, Wayland protocols, and portal sandboxing instead of hardcoded home paths.
- Ensure first-class keyboard navigation, high-contrast theming, and AT-SPI2 accessibility labels across UI surfaces.
- For audio/media paths, avoid locks and heap allocations on real-time callback threads.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Desktop, Wayland Compositor, UI, Audio & Accessibility)

1. Achieve full Wayland protocol / XDG Desktop Portal compliance with non-blocking IPC and hot-reloadable configuration (Hyprland/Waybar pattern).
2. Ensure complete keyboard-first navigation, high-contrast themes, and AT-SPI2 screen-reader coverage.
3. Add headless Wayland/PipeWire integration tests for window/audio routing and latency bounds.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-accessibility` provides accessibility tools used by Debian-track desktop flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-accessibility`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] accessibility integrates with Debian `orca`/`at-spi2-core` accessibility stack on trixie.

### 4.4 Maintenance & R&D (Debian-like stability)

- Track Debian `orca`/`at-spi2-core` stable releases and backport safe accessibility semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every accessibility command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run accessibility tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible accessibility-fixture output for deterministic desktop/a11y testing.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Compiles and passes AAA unit tests
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
