# Examples

This directory contains example integrations and sample projects that demonstrate how to use cognix.

## frontend_tools.py
- A Python example that configures a frontend extension for a local cognix server.
- It creates a simple calculator tool and sends it to the running cognix backend at `http://127.0.0.1:3001` by default.
- Designed for local experiments and integration testing.

## mcp-wiki
- An example MCP server that reads Wikipedia articles and exposes the `read_wikipedia_article` tool.
- Use the MCP Inspector to connect to the server and exercise the tool.
- Setup steps are documented in `examples/mcp-wiki/README.md`.

## Adding new examples
- Add new example code under `examples/`.
- Include a short README or usage instructions for each new entry.
- Keep examples small and self-contained so they are easy for contributors to run.
