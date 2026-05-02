# Project Structure Analysis & Improvement Plan

**Project**: cognix (AI Agent Framework)  
**Current Version**: 1.33.0  
**Last Updated**: May 2, 2026

---

## 1. Current Structure Overview

### High-Level Organization
```
cognix/
├── crates/              # Rust workspace (core logic)
├── ui/                  # JavaScript/TypeScript interfaces
├── documentation/       # Docusaurus docs + blog
├── services/            # Microservices & utilities (ask-ai-bot, oidc-proxy)
├── scripts/             # Utility scripts (organized by category)
├── evals/               # Evaluation & benchmarking
├── examples/            # Usage examples
├── vendor/              # Third-party vendored code (v8)
└── [config files]       # Root-level configurations
```

### Core Crates (Rust)
| Crate | Purpose | Status |
|-------|---------|--------|
| `cognix` | Core agent logic, providers, tools | ✅ Primary |
| `cognix-cli` | Command-line interface | ✅ Primary |
| `cognix-server` | Backend REST API (cognixd) | ✅ Primary |
| `cognix-mcp` | Model Context Protocol extensions | ✅ Primary |
| `cognix-acp-macros` | ACP procedural macros | ✅ Primary |
| `cognix-test` | Test utilities | ⚙️ Support |
| `cognix-test-support` | Test helpers | ⚙️ Support |
| `cognix-sdk` | SDK layer | ⚙️ New/Developing |

### UI Layers (Node.js/TypeScript)
| Directory | Purpose | Status |
|-----------|---------|--------|
| `ui/cognix2/` | **Active** Tauri 2 + React 19 desktop app | ✅ Primary |
| `ui/desktop/` | Legacy Electron desktop app (macOS/Linux/Win) | ⚠️ Legacy |
| `ui/text/` | Terminal UI (Ink-based React) | ✅ Primary |
| `ui/sdk/` | JavaScript SDK layer (`@aaif/cognix-sdk`) | ⚙️ Support |
| `ui/cognix-binary/` | Binary packaging utilities | ⚙️ Support |

---

## 2. Issues & Pain Points

### 🔴 Critical Issues

1. **Unclear UI Strategy (RESOLVED)**
   - ~~`ui/cognix2/` purpose is ambiguous~~ ✅ Clarified: Active Tauri 2 + React 19 app
   - Multiple UI frameworks (desktop, text, cognix2)
   - `ui/README.md` explains when to use each

2. **Root-Level Config Sprawl**
   - 30+ configuration files at workspace root
   - Hard to distinguish essential from outdated
   - `docs/ROOT_CONFIG_FILES.md` created to document all configs

3. **Services Organization (RESOLVED)**
   - ~~`services/` and `oidc-proxy/` mix related code~~ ✅ Moved `oidc-proxy/` to `services/` (May 2026)
   - `ask-ai-bot/` purpose documented in `services/README.md`
   - Services documentation complete

### 🟡 Moderate Issues

4. **Scripts Folder Disorganization**
   - Mix of build, test, benchmark, and utility scripts
   - No clear naming conventions or organization
   - Hard to discover available tools

5. **Examples Structure**
   - `examples/` only has 2 entries (mcp-wiki, frontend_tools.py)
   - No clear organization for language/use-case
   - Missing documentation on how to run them

6. **Documentation Structure**
   - `documentation/` has `AGENTS.md` copy (also at root)
   - Mix of docs, automation, and raw content
   - `automation/` folder purpose unclear

7. **Vendor Folder**
   - Standard practice in Rust projects is to avoid vendoring
   - `vendor/v8/` suggests complex native dependency
   - Should document why this is necessary

### 🟢 Minor Issues

8. **Top-Level File Count**
   - 30+ files at root (Cargo.toml, LICENSE, various .md files)
   - Harder to navigate than intentional structure

9. **Recipe Files**
   - `cognix-self-test.yaml` at root
   - `recipe-scanner/` as separate directory
   - No central recipes directory

---

## 3. Strengths to Preserve

✅ **Excellent**:
- Clear Rust workspace structure with focused crates
- Well-separated concerns (CLI, Server, MCP)
- Monorepo organization with pnpm workspaces
- Test organization (tests/ folders, integration tests)
- Build system clarity (Justfile, Cargo-based)

✅ **Good**:
- Docusaurus-based documentation
- Clear CI/CD configuration
- Git workflow documentation
- Contributor guides

---

## 4. Improvement Plan

### Phase 1: Clarification & Documentation (No Breaking Changes)

#### 1.1 Document UI Strategy
**Action**: Create `ui/README.md` explaining:
- Purpose of each UI layer (desktop, text, sdk)
- Clarify `cognix2` status (active/experimental/deprecated)
- When to use each interface
- Architecture diagram showing layers

**File**: Create `ui/README.md`

#### 1.2 Document Services
**Action**: Create `services/README.md` explaining:
- Purpose of each service
- How services relate to main cognix project
- Integration points
- Development/deployment guidelines

**Files to address**:
- `services/ask-ai-bot/` - Needs documentation
- `oidc-proxy/` - Should move under services or document separately

#### 1.3 Document Build & Scripts
**Action**: Update `scripts/README.md` with:
- Script categorization (build, test, benchmark, maintenance)
- When to use each script
- Script dependencies and prerequisites
- Maintenance status of each

**Categories**:
- **Build**: `build-*.ps1`, `*cross*`
- **Testing**: `test-*.sh`, `test_*.sh`
- **Benchmarking**: `run-benchmarks.sh`, `parse-benchmark-results.sh`
- **Maintenance**: `check-openapi-schema.sh`, `clean-gh-pages.sh`, etc.

#### 1.4 Clarify Configuration Files
**Action**: Create `docs/ROOT_CONFIG_FILES.md` documenting:
- Essential config files (must stay at root)
- Build-time configs (Cargo.toml, Justfile)
- CI/CD configs (.github/, docker configs)
- Development configs (clippy.toml, deny.toml, rust-toolchain.toml)
- Distribution configs (flake.nix, Dockerfile)

**Mark deprecated/archaic files** (e.g., scripts that relate only to old branch/block distribution)

#### 1.5 Document Examples
**Action**: Create `examples/README.md` with:
- List of available examples
- Purpose and requirements for each
- How to run each example
- Expected outputs

---

### Phase 2: Gentle Reorganization (Additive)

#### 2.1 Create Config Directories (Keep Root Symlinks)
```
config/
├── build/
│   ├── Cargo.toml (symlink to root)
│   ├── Justfile (symlink to root)
│   ├── Cross.toml
│   ├── Dockerfile
│   ├── flake.nix
│   └── README.md (explains each)
├── lint/
│   ├── clippy.toml
│   ├── deny.toml
│   ├── rustfmt.toml
│   └── .github/workflows/ci.yml (symlink/reference)
└── README.md (overview)
```
*Benefit*: Organize without breaking paths; gradual migration

#### 2.2 Organize Scripts by Category (COMPLETED)
```
scripts/
├── build/          # Build-related scripts
│   ├── build-windows.ps1
│   ├── pre-release.sh
│   └── README.md
├── test/           # Testing scripts
│   ├── test_mcp.sh
│   ├── test_compaction.sh
│   ├── test_subrecipes.sh
│   ├── test-subrecipes-examples/
│   └── README.md
├── benchmark/      # Performance evaluation
│   ├── run-benchmarks.sh
│   ├── parse-benchmark-results.sh
│   ├── bench-postprocess-scripts/
│   └── README.md
├── maintenance/    # Maintenance & CI helpers
│   ├── check-openapi-schema.sh
│   ├── clean-gh-pages.sh
│   ├── cognix-db-helper.sh
│   ├── diagnostics-viewer.py
│   └── README.md
├── vendor/         # Third-party script tools
│   └── provider-error-proxy/
└── README.md       # Master index
```
*Completed: May 2026*

#### 2.3 Consolidate Services (COMPLETED)
```
services/
├── ask-ai-bot/         # Discord bot (existing)
├── oidc-proxy/         # Moved from root (May 2026)
└── README.md           # Explains each service
```

#### 2.4 Clarify Evals Structure
```
evals/
├── open-model-gym/     # Existing benchmarking
├── README.md           # Purpose & usage
└── examples/           # Example eval configurations
```

#### 2.5 Document Vendor Strategy
```
vendor/
├── v8/                 # Existing
└── README.md           # Explain: why vendoring, maintenance burden, alternatives considered
```

---

### Phase 3: Consider Long-Term (For Future)

#### 3.1 Reconsider `ui/cognix2/`
- Determine: Active project, experimental, or deprecated?
- If active: document purpose and status
- If experimental: move to `experimental/` or label clearly
- If deprecated: archive or remove

#### 3.2 Unified Recipe Repository
```
recipes/
├── official/           # Core recipes (cognix-self-test.yaml, etc.)
├── examples/           # Example recipes for users
├── scanner/            # Recipe-scanner tool
└── README.md           # Recipe format, best practices
```
*Note*: May require updates to recipe-scanner logic

#### 3.3 Top-Level Config Management
Consider (long-term, non-breaking):
- `mkdocs.yml` or similar for doc config (separate from docusaurus.config.ts)
- `.cargo/config.toml` for Cargo config instead of clippy.toml at root
- `.github/` already contains workflows (good practice; keep)

---

## 5. File Organization Summary

### Immediate Quick Wins (Add Documentation)
1. ~~`ui/README.md`~~ ✅ Created - clarifies architecture, cognix2 is active Tauri app
2. ~~`services/README.md`~~ ✅ Created - documents ask-ai-bot and oidc-proxy
3. ~~`scripts/README.md`~~ ✅ Updated - categorizes scripts with usage info
4. `docs/ROOT_CONFIG_FILES.md` ✅ Created (2026-05-02) - explains root-level configs
5. ~~`examples/README.md`~~ ✅ Created - indexes examples with run instructions
6. ~~`vendor/README.md`~~ ✅ Created - explains v8 vendoring rationale

### Medium-Term Improvements (Add Structure)
1. Create `scripts/build/`, `scripts/test/`, etc. if filesystem supports
2. Create central `services/` documentation
3. Move `oidc-proxy/` → `services/oidc-proxy/` (consider redirects)
4. Add `evals/README.md` with clear purpose

### Infrastructure Improvements
1. Add CI check: verify new scripts go in appropriate `scripts/` subfolder
2. Add contributor guide: where to add what type of file
3. Add/update `.github/` documentation explaining config file purposes

---

## 6. Stakeholder Impact Assessment

### Low Risk Changes
✅ Adding documentation (Phase 1)
✅ Creating subdirectories in `scripts/` → `services/` (Phase 2.1 & 2.2)
✅ Adding README files

### Medium Risk Changes
⚠️ ~~Moving `oidc-proxy/` to `services/`~~ ✅ Completed (May 2026, updated CI references)
⚠️ Reorganizing recipe files (may affect tooling)

### High Risk Changes
🔴 Restructuring `ui/` folders (affects builds, imports, deployments)
🔴 Changing Cargo workspace root layout (affects all builds)
🔴 Changing `.github/` or CI configuration

---

## 7. Implementation Priorities

### Priority 1 (This Week)
- [x] Create `ui/README.md` → clarifies architecture (exists, updated to reflect cognix2 as active)
- [x] Create `services/README.md` → unblocks service development (exists)
- [x] Create `scripts/README.md` (update) → improves discoverability (exists, comprehensive)

### Priority 2 (This Month)
- [x] Reorganize `scripts/` into subdirectories (completed 2026-05-02)
- [x] Create `docs/ROOT_CONFIG_FILES.md` (completed 2026-05-02)
- [x] Add `examples/README.md` (exists)

### Priority 3 (Future – Discuss with Team)
- [x] Clarify `ui/cognix2/` status (confirmed: active Tauri 2 + React 19 app, see `ui/cognix2/AGENTS.md`)
- [x] Move `oidc-proxy/` to `services/` (completed 2026-05-02, updated CI references)
- [ ] Plan unified recipes directory (requires tooling updates)

---

## 8. Rollout Strategy

1. **Announce Changes**: Update CONTRIBUTING.md with new structure
2. **Add Documentation**: Phase 1 files (low effort, high value)
3. **Template PRs**: Create examples of where to place new code
4. **Update CI**: Add warnings for files placed in wrong location
5. **Gradual Migration**: Don't force massive refactors; guide future additions
6. **Collect Feedback**: Survey team on effectiveness after 2-4 weeks

---

## Appendix: Crate Dependency Map

```
cognix-cli
├── cognix (core)
│   ├── cognix-acp-macros
│   ├── providers
│   ├── skills
│   └── tools
└── cognix-server

cognix-server
└── cognix (core)

cognix-mcp
└── cognix (core)

ui/desktop
├── ui/sdk (JavaScript/Electron bridge)
└── cognix-server (REST API)

ui/text
└── cognix-server (REST API)

Tests
├── cognix-test-support (helpers)
└── cognix-test (utilities)
```

---

## Appendix: Open Questions

1. **What is `ui/cognix2/`?** ✅ **Answered**: Active Tauri 2 + React 19 desktop app - the next-generation UI replacing Electron. See `ui/cognix2/AGENTS.md` for details.
2. **Why vendor `v8`?** Partially documented in `vendor/README.md`. Needs expansion: V8 is required for JavaScript runtime in desktop app; system V8 often incompatible.
3. **`services/ask-ai-bot/`** - Documented in `services/README.md`. Private Discord bot for internal use; built with `discraft` and published as Docker image.
4. **Recipe management** - `recipe-scanner/` at root; `cognix-self-test.yaml` at root. Consider unified `recipes/` directory (Phase 3).
5. **Configuration files** - Documented in `docs/ROOT_CONFIG_FILES.md` (created 2026-05-02). Gradual `config/` migration is Phase 3 consideration.

---

## Implementation Status (as of 2026-05-02)

### Completed (Phase 1 - Documentation)
- ✅ `ui/README.md` - exists, updated to clarify cognix2 is active Tauri app
- ✅ `services/README.md` - exists with ask-ai-bot and oidc-proxy docs
- ✅ `scripts/README.md` - exists with comprehensive categorization
- ✅ `docs/ROOT_CONFIG_FILES.md` - created
- ✅ `examples/README.md` - exists
- ✅ `vendor/README.md` - exists

### Remaining Work
**Phase 2 (Medium Risk - Requires Discussion)**
- Scripts reorganization into subdirectories (low risk, additive)
- Move `oidc-proxy/` to `services/` (medium risk - affects CI)
- `evals/README.md` already exists

**Phase 3 (Long-term)**
- Unified `recipes/` directory
- `config/` directory for root config files
- `ui/cognix2/` status already clarified

*This document serves as a comprehensive audit of the current structure with actionable improvement paths. No changes require breaking compatibility.*
