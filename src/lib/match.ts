import type { McpProcess, McpServerConfig } from "../types";

export function findMatchingProcess(
  server: McpServerConfig,
  processes: McpProcess[]
): McpProcess | undefined {
  const fullCmd = [server.command, ...server.args];

  // Walk the args in reverse to find the most specific identifier:
  // prefer file paths, then scoped packages (@scope/name), then bare names.
  // Skip flags (starting with -) and very short tokens.
  const identifier = [...fullCmd].reverse().find(
    (arg) =>
      !arg.startsWith("-") &&
      (arg.includes("/") ||
        arg.includes("\\") ||
        arg.startsWith("@") ||
        arg.length > 4)
  ) ?? server.command;

  if (!identifier) return undefined;

  const needle = identifier.toLowerCase();
  return processes.find((proc) =>
    proc.cmd.join(" ").toLowerCase().includes(needle)
  );
}
