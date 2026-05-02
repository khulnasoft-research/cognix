# Root Configuration Files Reference

This document explains the configuration files at the workspace root and their purposes.

## Build & Dependency Configuration

| File | Purpose |
|------|---------|
| `Cargo.toml` | Rust workspace manifest defining all crates, dependencies, and workspace settings |
| `Cargo.lock` | Lockfile ensuring reproducible Rust builds (auto-generated, commit to repo) |
| `Cross.toml` | Configuration for cross-compilation via `cross` (Docker-based Rust builds) |
| `Dockerfile` | Multi-stage Docker build for containerized deployment |
| `flake.nix` | Nix flake for reproducible development environments |
| `Justfile` | Task runner commands (`just build`, `just test`, `just dev`, etc.) |

## Linting & Code Quality

| File | Purpose |
|------|---------|
| `clippy.toml` | Rust linter configuration (allowed lint categories, MSRV) |
| `rustfmt.toml` | Rust code formatting rules (line width, import style) |
| `deny.toml` | `cargo-deny` config for license auditing, security advisories, and banned dependencies |
| `rust-toolchain.toml` | Pins the Rust toolchain version for the project |

## CI/CD & Development

| File | Purpose |
|------|---------|
| `.github/` | GitHub Actions workflows, issue templates, and CI configuration |
| `.devcontainer/` | Dev container definition for GitHub Codespaces / VS Code |
| `.dockerignore` | Excludes files from Docker build context |
| `.gitignore` | Files and patterns excluded from version control |
| `.gitattributes` | Git attributes for line endings, merge strategies, etc. |

## Project Documentation (Root-level)

| File | Purpose |
|------|---------|
| `README.md` | Project overview, quick start, and links to detailed docs |
| `AGENTS.md` | Instructions for AI coding agents working on this codebase |
| `CONTRIBUTING.md` | Contributor guidelines, PR process, DCO sign-off requirements |
| `CONTRIBUTING_RECIPES.md` | Guidelines for writing and sharing recipe files |
| `GOVERNANCE.md` | Project governance model and maintainer list |
| `MAINTAINERS.md` | Current maintainer contacts |
| `SECURITY.md` | Security policy, vulnerability reporting process |
| `LICENSE` | Apache 2.0 license text |
| `RELEASE.md` | Release process overview |
| `RELEASE_CHECKLIST.md` | Step-by-step release checklist |
| `I18N.md` | Internationalization guidelines for UI code |
| `BUILDING_DOCKER.md` | Docker build instructions |
| `BUILDING_LINUX.md` | Linux-native build instructions |
| `CUSTOM_DISTROS.md` | Custom distribution packaging guide |
| `PROJECT_STRUCTURE_ANALYSIS.md` | Audit of project structure with improvement recommendations |

## Environment & Tooling

| File | Purpose |
|------|---------|
| `bin/` | Hermit-managed binaries (`just`, `pnpm`, `node`, `lefthook`, etc.) |
| `.agents/` | Agent-specific skills and instructions (code-review, create-pr, etc.) |
| `.claude/` | Claude agent configuration and skills |
| `.codex/` | Codex agent configuration |
| `.cursor/` | Cursor editor configuration |
| `.husky/` | Legacy git hooks (replaced by `lefthock`) |
| `.intersect/` | Intersect tooling configuration |
| `.vscode/` | VS Code workspace settings and extensions |
| `.cognixhints` | Cognix-specific hints for development tools |

## Recipe & Data Files

| File | Purpose |
|------|---------|
| `cognix-self-test.yaml` | Self-test recipe for validating Cognix functionality |
| `recipe-scanner/` | Tool for scanning and validating recipe files |

## Notes

- **Essential files**: `Cargo.toml`, `Justfile`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `rust-toolchain.toml`
- **CI files**: `.github/`, `.devcontainer/`, `Dockerfile`, `flake.nix`
- **Documentation**: All `.md` files at root are intentional; see `documentation/` for Docusaurus site
- **Hermit binaries**: `bin/` should not be manually modified; use Hermit to manage

## Deprecated / Archive Candidates

- `.husky/` - Replaced by `lefthook` (managed via `pnpm`); can be removed if no legacy hooks remain
- `.intersect/` - Verify if still in use before removing
