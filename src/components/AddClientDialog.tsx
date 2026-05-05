import { useState } from "react";
import type { SchemaKind } from "../types";
import { Commands } from "../lib/commands";
import { useAppStore } from "../store";

interface Props {
  onClose: () => void;
}

export function AddClientDialog({ onClose }: Props) {
  const [label, setLabel] = useState("");
  const [configPath, setConfigPath] = useState("");
  const [schema, setSchema] = useState<SchemaKind>("mcpServers");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const { refreshConfigs, setActiveClient } = useAppStore();

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!label.trim() || !configPath.trim()) {
      setError("Name and path are required.");
      return;
    }
    setSaving(true);
    setError(null);
    try {
      const client = await Commands.addClient(label.trim(), configPath.trim(), schema);
      await refreshConfigs();
      setActiveClient(client.id);
      onClose();
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60">
      <div className="bg-zinc-900 border border-zinc-700 rounded-lg shadow-xl p-5 w-96 max-w-full">
        <h2 className="text-sm font-semibold text-zinc-100 mb-4">Add Custom Client</h2>
        <form onSubmit={handleSubmit} className="flex flex-col gap-3">
          <label className="flex flex-col gap-1 text-xs text-zinc-400">
            Name
            <input
              value={label}
              onChange={(e) => setLabel(e.target.value)}
              className="px-2 py-1.5 text-sm bg-zinc-800 border border-zinc-700 rounded text-zinc-100 focus:outline-none focus:border-blue-500"
              placeholder="My AI Tool"
            />
          </label>
          <label className="flex flex-col gap-1 text-xs text-zinc-400">
            Config file path
            <input
              value={configPath}
              onChange={(e) => setConfigPath(e.target.value)}
              className="px-2 py-1.5 text-sm bg-zinc-800 border border-zinc-700 rounded text-zinc-100 font-mono focus:outline-none focus:border-blue-500"
              placeholder="C:\Users\you\.myai\mcp_config.json"
            />
          </label>
          <label className="flex flex-col gap-1 text-xs text-zinc-400">
            Schema
            <select
              value={schema}
              onChange={(e) => setSchema(e.target.value as SchemaKind)}
              className="px-2 py-1.5 text-sm bg-zinc-800 border border-zinc-700 rounded text-zinc-100 focus:outline-none focus:border-blue-500"
            >
              <option value="mcpServers">Standard (mcpServers)</option>
              <option value="contextServers">Zed (context_servers)</option>
            </select>
          </label>
          {error && <p className="text-xs text-red-400">{error}</p>}
          <div className="flex justify-end gap-2 mt-1">
            <button
              type="button"
              onClick={onClose}
              className="px-3 py-1.5 text-sm rounded bg-zinc-800 hover:bg-zinc-700 text-zinc-300 transition-colors"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={saving}
              className="px-3 py-1.5 text-sm rounded bg-blue-600 hover:bg-blue-500 text-white disabled:opacity-50 transition-colors"
            >
              {saving ? "Adding…" : "Add Client"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
