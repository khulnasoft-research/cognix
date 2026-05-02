# Maintenance Scripts

Scripts for repository maintenance, CI helpers, and diagnostic tools.

## Scripts

### check-openapi-schema.sh
Validate generated OpenAPI schema files (`ui/desktop/openapi.json`).

### clean-gh-pages.sh
Clean up generated GitHub Pages artifacts using `git-filter-repo`.

### cognix-db-helper.sh
Database migration and backup helper.
- `status` - Show database status
- `migrate` - Run migrations
- `history` - Show migration history
- `backup` - Create database backup

### diagnostics-viewer.py
Interactive TUI for browsing Cognix diagnostics bundles (uses Textual).
- **Note**: Experimental, "vibe coded" tool

## Usage

```bash
# Check OpenAPI schema
./check-openapi-schema.sh

# Database operations
./cognix-db-helper.sh status
./cognix-db-helper.sh migrate
./cognix-db-helper.sh backup

# View diagnostics (requires Python + Textual)
python3 diagnostics-viewer.py
```
