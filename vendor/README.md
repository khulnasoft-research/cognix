# Vendor Directory

The `vendor/` directory contains third-party dependencies that are vendored into the repository.

## vendor/v8
- Hosts a vendored copy of V8.
- This is typically used when a native dependency must be shipped with the repository rather than installed from the platform package manager.

## Why vendor dependencies here
- Vendoring is only appropriate for dependencies that are difficult to install consistently across target platforms.
- It reduces build variability for native toolchains that depend on a specific version of a dependency.

## Maintenance guidance
- Do not modify vendored files unless there is a clear compatibility or security reason.
- If the dependency can be replaced with a standard package, prefer that path instead of keeping it under `vendor/`.
