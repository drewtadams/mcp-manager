export function formatError(e: unknown): string {
  if (typeof e === "string") return e;
  if (e && typeof e === "object") {
    const entries = Object.entries(e as Record<string, unknown>);
    if (entries.length === 1) {
      const [variant, value] = entries[0];
      if (typeof value === "string") return `${variant}: ${value}`;
      return `${variant}: ${JSON.stringify(value)}`;
    }
    return JSON.stringify(e);
  }
  return String(e);
}
