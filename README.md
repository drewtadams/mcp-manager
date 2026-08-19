# MCP Manager

A desktop app for managing MCP (Model Context Protocol) servers across AI clients. Built with Tauri (Rust + React).

## Project status: archived

**Not maintained.** Last active May 2026.

**Why it stopped.** The premise was that no tool did cross-client MCP config management
or token cost visibility. That stopped being true: Docker MCP Toolkit, `mcpm`, Smithery,
and the in-client registries in Cursor, VS Code, and Claude Desktop all cover that lane
now, with distribution this never had. At the same time MCP is shifting toward remote
HTTP/SSE servers, which this tool detects but cannot probe — so its distinctive value
(real, measured token cost per stdio server) shrinks as the ecosystem moves.

**What still works.** Everything in the Features list, for stdio servers, on Windows.
macOS and Linux paths are implemented but were never tested.

**Known issues, if you fork it.** None of these are fixed:

1. `src-tauri/src/config.rs` reads Claude Code servers from `~/.mcp.json` or
   `~/.claude/settings.json`. Claude Code's user-scope MCP servers actually live in
   `~/.claude.json`; `~/.mcp.json` is project-scoped. The Claude Code tab shows an
   incomplete list.
2. Config writes (`set_server_enabled`, `copy_server`, `sync_client_to_client` in
   `src-tauri/src/config.rs`) are read → parse → `to_string_pretty` → overwrite. No
   backup, no atomic rename; comments and key order are destroyed. Don't point them at a
   large live config.
3. No tests anywhere in `src-tauri/src/`.
4. URL / remote MCP servers are detected but not probed.

**The salvageable part.** `src-tauri/src/mcp_probe.rs` is a working MCP
`initialize` / `tools/list` handshake that measures real per-tool token cost rather than
estimating it. That's the piece worth lifting into something else.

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
