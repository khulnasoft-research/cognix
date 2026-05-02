# Services Overview

This directory holds service-related projects and deployment helpers for cognix.

## services/ask-ai-bot
- A Discord bot built with `discraft`.
- Lives under `services/ask-ai-bot` and is published as a Docker image.
- The service is private and intended for internal use with the cognix ecosystem.
- Commands:
  - `bun install` or `npm install` from the service folder
  - `bun run dev` for local development
  - `bun run build` to compile production output

## services/oidc-proxy
- A Cloudflare Worker that validates GitHub Actions OIDC tokens and proxies requests to upstream APIs.
- Keeps long-lived secrets out of GitHub Actions by injecting API keys at runtime.
- See `services/oidc-proxy/README.md` for setup, deployment, and workflow integration details.

## How to use this page
- Use this file as the high-level services index for the repository.
- Both `ask-ai-bot` and `oidc-proxy` are now under `services/`.

## Notes
- `services/ask-ai-bot` is built and published via GitHub Actions workflows in `.github/workflows/publish-ask-ai-bot.yml`.
- `services/oidc-proxy` was moved from the repository root to `services/` in May 2026.
