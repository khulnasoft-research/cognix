# Root Configuration Files

This document explains the purpose of each configuration file at the repository root.

## Build & Workspace

| File | Purpose |
|------|---------|
| `Cargo.toml` | Rust workspace definition - crate members, workspace dependencies |
| `Cargo.lock` | Locked dependency versions (auto-generated, commit always) |
| `Justfile` | Task runner for common development commands (`just build`, `just test`, etc.) |
| `Cross.toml` | Cross-compilation configuration for `cross` tool |
| `Dockerfile` | Container image for cognix server/cli |
| `flake.nix` | Nix package definition for reproducible builds |
| `flake.lock` | Locked Nix inputs (auto-generated) |

## Rust Toolchain & Linting

| File | Purpose |
|------|---------|
| `rust-toolchain.toml` | Pin Rust toolchain version for the project |
| `clippy.toml` | Clippy linter configuration |
| `deny.toml` | `cargo-deny` config - advisory, license, and vulnerability checks |
| `.cargo/` | Cargo configuration directory (registry, build settings) |

## CI/CD & GitHub

| File | Purpose |
|------|---------|
| `.github/` | GitHub Actions workflows, issue templates, PR templates |
| `.devcontainer/` | Dev container configuration for Codespaces/VS Code |
| `.husky/` | Git hooks (pre-commit formatting checks) |

## Distribution & Release

| File | Purpose |
|------|---------|
| `download_cli.sh` | Shell script for installing cognix CLI |
| `download_cli.ps1` | PowerShell script for installing cognix CLI on Windows |
| `RELEASE.md` | Release process documentation |
| `RELEASE_CHECKLIST.md` | Step-by-step release checklist |
| `BUILDING_DOCKER.md` | Docker build instructions |
| `BUILDING_LINUX.md` | Linux build instructions |
| `CUSTOM_DISTROS.md` | Package maintainer guide for custom distros |

## Project Governance & Contribution

| File | Purpose |
|------|---------|
| `README.md` | Project overview and quick start |
| `AGENTS.md` | Instructions for AI coding agents working on this repo |
| `CONTRIBUTING.md` | Contributor guide and development setup |
| `CONTRIBUTING_RECIPES.md` | Guide for writing and contributing recipes |
| `GOVERNANCE.md` | Project governance model |
| `MAINTAINERS.md` | Current maintainer list |
| `SECURITY.md` | Security policy and vulnerability reporting |
| `LICENSE` | Apache 2.0 license |
| `I18N.md` | Internationalization and translation guide |

## Recipes & Configuration

| File | Purpose |
|------|---------|
| `cognix-self-test.yaml` | Self-test recipe for validating cognix functionality |
| `PROJECT_STRUCTURE_ANALYSIS.md` | Audit of repo structure with improvement plans |

## Editor & Tooling Config

| File | Purpose |
|------|---------|
| `.vscode/` | VS Code workspace settings and extensions |
| `.claude/` | Claude AI assistant configuration |
| `.codex/` | Codex AI assistant configuration |
| `.cursor/` | Cursor editor configuration |
| `.intersect/` | Intersect tool configuration |
| `.agents/` | Agent-specific configuration |
| `.cognixhints` | Cognix-specific hints for tooling |
| `.gitignore` | Git ignore rules |
| `.gitattributes` | Git attribute rules (line endings, etc.) |
| `.dockerignore` | Docker build context ignore rules |

## Deprecated / Archive

These files are kept for reference but may no longer be actively used:
- `run_cross_local.md` - Legacy cross-compilation docs (consider moving to `BUILDING_LINUX.md`)
- `test_acp_client.py` - Ad-hoc ACP client test (consider moving to `scripts/` or `evals/`)
