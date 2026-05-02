# Test Scripts

Scripts for testing cognix functionality.

## Scripts

### test_mcp.sh
Tests MCP (Model Context Protocol) extension functionality.
- Tests FastMCP server integration
- Validates MCP tool discovery and execution

### test_compaction.sh
Tests conversation compaction behavior.
- Manual compaction
- Auto-threshold compaction
- Out-of-context error handling

### test_subrecipes.sh
Tests recipe subrecipes functionality.
- `delegate` tool
- `file_stats` tool
- `code_patterns` tool

### test-subrecipes-examples/
Directory containing example recipes for subrecipe testing.

## Usage

```bash
# All test scripts support skipping build step
SKIP_BUILD=true ./test_mcp.sh
SKIP_BUILD=true ./test_compaction.sh
SKIP_BUILD=true ./test_subrecipes.sh
```
