export type SchemaKind = "mcpServers" | "contextServers";

export interface Client {
  id: string;
  label: string;
  configPath: string;
  schema: SchemaKind;
  isBuiltin: boolean;
}

export interface McpProcess {
  pid: number;
  name: string;
  cmd: string[];
  exe: string;
  memoryKb: number;
  startTime: number;
  uptimeSecs: number;
}

export interface McpServerConfig {
  name: string;
  command: string;
  args: string[];
  env: Record<string, string>;
  enabled: boolean;
}

export interface ClientConfig {
  client: Client;
  path: string;
  exists: boolean;
  servers: McpServerConfig[];
  error: string | null;
}

export type LoadState = "idle" | "loading" | "error";

export interface ToolDef {
  name: string;
  description?: string;
  tokenEstimate: number;
}

export interface ProbeResult {
  tools: ToolDef[];
  totalTokens: number;
}
