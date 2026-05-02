---
draft: false
title: "Previewing cognix v1.0 Beta"
description: "cognix v1.0 Beta is here! Learn about the latest features and improvements."
date: 2024-12-06
authors:
  - adewale
---

![cognix v1.0 Beta](cognix-v1.0-beta.png)
We are excited to share a preview of the new updates coming to cognix with cognix v1.0 Beta!

This major update comes with a bunch of new features and improvements that make cognix more powerful and user-friendly. Here are some of the key highlights.

<!-- truncate -->


## Exciting Features of cognix 1.0 Beta

### 1. Transition to Rust

The core of cognix has been rewritten in Rust. Why does this matter? Rust allows for a more portable and stable experience. This change means that cognix can run smoothly on different systems without the need for Python to be installed, making it easier for anyone to start using it.

### 2. Contextual Memory

cognix will remember previous interactions to better understand ongoing projects. This means you won’t have to keep repeating yourself. Imagine having a conversation with someone who remembers every detail—this is the kind of support cognix aims to offer.

### 3. Improved Plugin System

In cognix v1.0, the cognix toolkit system is being replaced with Extensions. Extensions are modular daemons that cognix can interact with dynamically. As a result, cognix will be able to support more complex plugins and integrations. This will make it easier to extend cognix with new features and functionality.

### 4. Headless mode

You can now run cognix in headless mode - this is useful for running cognix on servers or in environments where a graphical interface is not available.

```sh
cargo run --bin cognix -- run -i instructions.md
```

### 5. cognix now has a GUI

cognix now has an electron-based GUI macOS application that provides and alternative to the CLI to interact with cognix and manage your projects.

![cognix GUI](cognix-gui.png)

### 6. cognix alignment with open protocols

cognix v1.0 Beta now uses a custom protocol, that is designed in parallel with [Anthropic’s Model Context Protocol](https://www.anthropic.com/news/model-context-protocol) (MCP) to communicate with Systems. This makes it possible for developers to create their own systems (e.g Jira, ) that Cognix can integrate with. 

Excited for many more feature updates and improvements? Stay tuned for more updates on Cognix! Check out the [cognix repo](https://github.com/aaif-cognix/cognix) and join our [Discord community](https://discord.gg/cognix-oss).


<head>
  <meta property="og:title" content="Previewing Cognix v1.0 Beta" />
  <meta property="og:type" content="article" />
  <meta property="og:url" content="https://cognix-docs.ai/blog/2024/12/06/previewing-cognix-v10-beta" />
  <meta property="og:description" content="AI Agent uses screenshots to assist in styling." />
  <meta property="og:image" content="https://cognix-docs.ai/assets/images/cognix-v1.0-beta-5d469fa73edea37cfccfe8a8ca0b47e2.png" />
  <meta name="twitter:card" content="summary_large_image" />
  <meta property="twitter:domain" content="cognix-docs.ai" />
  <meta name="twitter:title" content="Screenshot-Driven Development" />
  <meta name="twitter:description" content="AI Agent uses screenshots to assist in styling." />
  <meta name="twitter:image" content="https://cognix-docs.ai/assets/images/cognix-v1.0-beta-5d469fa73edea37cfccfe8a8ca0b47e2.png" />
</head>