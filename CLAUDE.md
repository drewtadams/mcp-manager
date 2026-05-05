# MCP Manager

A developer tool for managing MCP (Model Context Protocol) servers across AI clients — connect/disconnect on demand, monitor process health, visualize context token cost, and sync configs across clients.

## Project Vision

MCP servers are becoming essential to AI-assisted development workflows, but the tooling to manage them is primitive. Config lives in scattered JSON files, there's no visibility into how many tokens each server consumes in the context window, and there's no way to see which stdio processes are running or restart a hung server without killing the client.

This tool fills that gap: a unified GUI that works across Claude Desktop, Claude Code, Cursor, and Windsurf.

## Core Problem Areas

1. **No process visibility** — no great way to see which local stdio MCP processes are running, their memory footprint, or whether they're healthy
2. **Config fragmentation** — each AI client stores MCP config in a different location/format, no unified view or sync
3. **Context cost blindness** — developers don't know how many tokens each connected MCP consumes via tool schema definitions before a session starts
4. **Manual toggling** — enabling/disabling a server requires editing JSON and restarting the client

## Key Features (in priority order)

### MVP
- [ ] Detect and display running stdio MCP processes (PID, memory, uptime)
- [ ] Read MCP configs from all supported client locations
- [ ] Enable/disable individual servers per client without manual JSON editing
- [ ] Restart/kill a running server process

### V2
- [ ] Token cost estimator — show how many tokens each server's tool definitions consume (based on tool count and schema size)
- [ ] Unified config editor — edit one canonical config, sync to all clients
- [ ] Server health status (responding vs. hung vs. crashed)

### V3 (Enterprise / Team)
- [ ] Org-level MCP registry — centrally approved server list that engineers pull from
- [ ] Audit log of which servers are enabled per developer
- [ ] Policy enforcement (block unapproved servers)

## MCP Config Locations

| Client | Config Path |
|---|---|
| Claude Desktop (Mac) | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Claude Desktop (Windows) | `%APPDATA%\Claude\claude_desktop_config.json` |
| Claude Code | `~/.claude/settings.json` (and project-level `.claude/settings.json`) |
| Cursor | `~/.cursor/mcp.json` |
| Windsurf | `~/.codeium/windsurf/mcp_config.json` |

## Tech Stack (Proposed)

- **Framework**: Tauri (Rust backend + React/TypeScript frontend)
  - Rationale: needs filesystem access, process management, and cross-platform desktop GUI; Tauri is lighter than Electron and ships a smaller binary
- **Frontend**: React + TypeScript + Tailwind
- **State**: Zustand or Jotai (lightweight, no Redux overhead)
- **Process management**: Rust side via `std::process` + sysinfo crate
- **Config parsing**: JSON5-tolerant (some clients allow comments)

Alternative if Tauri adds too much complexity: **local web server** (Express/Fastify) with a browser UI, launched from a CLI. Simpler but less "app-like."

## Architecture Notes

- The Rust process layer handles: enumerating MCP processes (match by command path or process name), reading/writing config files, sending SIGTERM/SIGKILL
- The React frontend is a config editor + process dashboard — no business logic
- Token cost estimation: count tool definitions in each server's schema × ~250 tokens per tool (rough average); no actual LLM call needed, just static analysis of the schema JSON
- Cross-client sync needs a "source of truth" concept — likely a canonical `~/.mcp-manager/servers.json` that gets projected into each client's format

## Competitive Landscape

- **Claude Code CLI** has `mcp` subcommands but they're per-project, not cross-client
- **No tool** currently does cross-client config management or token cost visibility
- **Timing risk**: AI clients are actively building MCP UX; this tool's durable value is cross-client coverage and token visibility — features clients won't build for competitors' configs

## Scope Boundaries

- US-only is not relevant here (no weather data)
- No cloud sync of configs in v1 — local-only, privacy-preserving
- No MCP server marketplace or discovery in v1 — just manage what you already have
- Do not build a custom MCP server runner — use whatever the client would use (node, python, etc.)

## Development

```bash
# TBD — project not initialized yet
# Likely: cargo tauri init / npm create tauri-app
```
