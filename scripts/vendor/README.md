# Vendor / Testing Tools

Third-party testing tools and proxies used for development and testing.

## provider-error-proxy/

HTTP proxy for simulating provider errors during testing.

### Purpose
Simulates various provider error conditions:
- Context length exceeded
- Rate limiting
- Server errors

### Usage
Includes its own `README.md` and `pyproject.toml` (uses `uv`).

```bash
cd provider-error-proxy
uv run proxy.py
```
