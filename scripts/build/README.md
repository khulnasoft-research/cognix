# Build Scripts

Scripts for building and packaging cognix.

## Scripts

### build-windows.ps1
PowerShell script to build Cognix Desktop for Windows.
- Checks prerequisites (Node.js, Rust, etc.)
- Builds the Rust backend
- Creates the Windows installer

### pre-release.sh
Pre-release checks and macOS packaging script.
- Downloads build artifacts
- Signs the .app bundle
- Prepares for release
- **Note**: macOS only

## Usage

```bash
# Windows build (from scripts/build/ directory)
./build-windows.ps1

# Pre-release (macOS)
./pre-release.sh
```
