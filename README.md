# MCP Manager

A desktop app for managing MCP (Model Context Protocol) servers across AI clients. Built with Tauri (Rust + React).

## Features

- **Process visibility** — see which stdio MCP server processes are running, with PID, memory, and uptime
- **Unified config** — read MCP configs from Claude Desktop, Claude Code, Cursor, Windsurf, Zed, and Continue.dev in one view
- **Enable / disable servers** — toggle servers per client without manually editing JSON
- **Token cost estimation** — see how many context tokens each server's tool schema consumes before starting a session
- **Kill / restart** — kill a hung server or restart it without touching the client
- **Cross-client sync** — copy a server config from one client to another in one click
- **Custom clients** — add any client whose config follows the `mcpServers` or `contextServers` JSON schema

## Supported Clients

| Client | Config location |
|---|---|
| Claude Desktop (Windows) | `%APPDATA%\Claude\claude_desktop_config.json` |
| Claude Desktop (macOS) | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Claude Code | `~/.mcp.json` (preferred) or `~/.claude/settings.json` |
| Cursor | `~/.cursor/mcp.json` |
| Windsurf | `~/.codeium/windsurf/mcp_config.json` |
| Zed | `~/.config/zed/settings.json` (read-only) |
| Continue.dev | `~/.continue/config.json` |

## Tech Stack

- **Backend**: Rust + Tauri 2
- **Frontend**: React 19 + TypeScript + Tailwind CSS 4
- **State**: Zustand

## Development

### Prerequisites

- [Rust](https://rustup.rs/)
- Node.js 18+
- [Tauri v2 system dependencies](https://tauri.app/start/prerequisites/)

### Run

```bash
npm install
npm run dev
```

### Build

```bash
npm run build
```

## License

[Apache 2.0](LICENSE)
