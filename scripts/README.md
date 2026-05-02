# Cognix Scripts

This directory contains utility scripts for the cognix repository, organized by category.

## Directory Structure

```
scripts/
├── build/          # Build and packaging scripts
├── test/           # Testing scripts
├── benchmark/      # Performance benchmarking
├── maintenance/    # Maintenance and CI helpers
└── vendor/         # Third-party testing tools
```

## Build Scripts (`build/`)

Scripts for building and packaging cognix.

- `build-windows.ps1` - PowerShell script to build Cognix Desktop for Windows
- `pre-release.sh` - Pre-release checks and macOS packaging

See [`build/README.md`](build/README.md) for details.

## Test Scripts (`test/`)

Scripts for testing cognix functionality.

- `test_mcp.sh` - Tests MCP extension functionality
- `test_compaction.sh` - Tests conversation compaction
- `test_subrecipes.sh` - Tests recipe subrecipes
- `test-subrecipes-examples/` - Example recipes for testing

All test scripts support `SKIP_BUILD=true` to skip the build step.

See [`test/README.md`](test/README.md) for details.

## Benchmark Scripts (`benchmark/`)

Scripts for running performance benchmarks.

- `run-benchmarks.sh` - Runs benchmarks across provider:model pairs
- `parse-benchmark-results.sh` - Analyzes benchmark results
- `bench-postprocess-scripts/` - Python scripts for processing results

See [`benchmark/README.md`](benchmark/README.md) for details.

## Maintenance Scripts (`maintenance/`)

Repository maintenance and CI helper scripts.

- `check-openapi-schema.sh` - Validate OpenAPI schema
- `clean-gh-pages.sh` - Clean GitHub Pages artifacts
- `cognix-db-helper.sh` - Database migration and backup
- `diagnostics-viewer.py` - Interactive diagnostics viewer (experimental)

See [`maintenance/README.md`](maintenance/README.md) for details.

## Vendor / Testing Tools (`vendor/`)

Third-party testing tools and proxies.

- `provider-error-proxy/` - HTTP proxy for simulating provider errors

See [`vendor/README.md`](vendor/README.md) for details.

## Notes

Most scripts are designed for repository maintenance, benchmarking, or test validation. When adding new scripts, place them in the appropriate subdirectory and update the corresponding README.md.