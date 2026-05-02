# UI Overview

This directory contains the user-facing front-end projects for cognix.

## ui/desktop
- Electron-based desktop app for macOS, Linux, and Windows.
- Uses the app shell and desktop integration layers in `ui/desktop`.
- Best for users who need a packaged GUI experience.

## ui/text
- Terminal UI built with Ink and React.
- Provides a text-first interface for CLI-oriented workflows.
- Ideal for developers who want a lightweight terminal experience.

## ui/sdk
- JavaScript SDK and integration layer used by web and desktop clients.
- Contains shared client utilities, typed SDK wrappers, and platform adapters.
- Best used for embedding cognix behavior inside other UI layers.

## ui/cognix2
- A separate Tauri/Electron application with its own packaging and CI.
- Includes a Rust-backed `src-tauri` app and modern frontend app code.
- Has dedicated workflows for bundling and release, so treat it as a standalone UI product.

## ui/cognix-binary
- Packaging utilities and helper code for binary distribution.
- Used for building bundled artifacts and distribution tooling.

## Why this layout
- `ui/desktop` and `ui/text` are the main current interfaces.
- `ui/sdk` is the shared library layer for integrations.
- `ui/cognix2` is a next-generation app with its own build/release lifecycle.
- `ui/cognix-binary` supports packaging and bundling beyond the app UI.

## When to use each
- Use `ui/desktop` when you need a full Electron desktop product.
- Use `ui/text` when you want a terminal-based interface.
- Use `ui/sdk` when building integrations or custom UI clients.
- Use `ui/cognix2` when working on the new Tauri-based app or its release pipeline.
