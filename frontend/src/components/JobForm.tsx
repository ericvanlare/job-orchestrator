import { useState } from 'react';
import type { ToolType, JobSpec } from '../types';
import { createJob } from '../api/client';

const TOOLS: ToolType[] = ['hash', 'sort', 'sleep', 'validate_graph'];

const DEFAULT_PAYLOADS: Record<ToolType, unknown> = {
  hash: { input: 'hello world' },
  sort: { numbers: [42, 17, 8, 91, 3, 55, 29] },
  sleep: { duration_ms: 500 },
  validate_graph: {
    nodes: ['a', 'b', 'c', 'd'],
    edges: [
      ['a', 'b'],
      ['b', 'c'],
      ['c', 'd'],
    ],
  },
};

interface JobFormProps {
  onSubmit: () => void;
}

export default function JobForm({ onSubmit }: JobFormProps) {
  const [tool, setTool] = useState<ToolType>('hash');
  const [payload, setPayload] = useState(
    JSON.stringify(DEFAULT_PAYLOADS.hash, null, 2),
  );
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function selectTool(t: ToolType) {
    setTool(t);
    setPayload(JSON.stringify(DEFAULT_PAYLOADS[t], null, 2));
    setError(null);
  }

  async function submit() {
    setSubmitting(true);
    setError(null);
    try {
      const parsed: unknown = JSON.parse(payload);
      const spec: JobSpec = { tool, payload: parsed };
      await createJob(spec);
      onSubmit();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error');
    } finally {
      setSubmitting(false);
    }
  }

  async function burst() {
    setSubmitting(true);
    setError(null);
    try {
      const parsed: unknown = JSON.parse(payload);
      const spec: JobSpec = { tool, payload: parsed };
      await Promise.all(Array.from({ length: 10 }, () => createJob(spec)));
      onSubmit();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error');
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="rounded-lg bg-slate-800 p-6 shadow">
      <h2 className="mb-4 text-lg font-semibold text-slate-100">
        Submit Job
      </h2>
      <div className="mb-4 flex gap-1 rounded-lg bg-slate-900 p-1">
        {TOOLS.map((t) => (
          <button
            key={t}
            onClick={() => selectTool(t)}
            className={`flex-1 rounded-md px-3 py-2 text-sm font-medium transition-colors ${
              tool === t
                ? 'bg-slate-700 text-white'
                : 'text-slate-400 hover:text-slate-200'
            }`}
          >
            {t}
          </button>
        ))}
      </div>
      <textarea
        value={payload}
        onChange={(e) => setPayload(e.target.value)}
        rows={6}
        className="mb-4 w-full rounded-lg border border-slate-700 bg-slate-900 p-3 font-mono text-sm text-slate-200 focus:border-blue-500 focus:outline-none focus:ring-1 focus:ring-blue-500"
      />
      {error && (
        <p className="mb-3 text-sm text-red-400">{error}</p>
      )}
      <div className="flex gap-3">
        <button
          onClick={submit}
          disabled={submitting}
          className="rounded-lg bg-blue-600 px-5 py-2.5 text-sm font-medium text-white transition-colors hover:bg-blue-700 disabled:opacity-50"
        >
          {submitting ? 'Submitting...' : 'Submit Job'}
        </button>
        <button
          onClick={burst}
          disabled={submitting}
          className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium text-slate-300 transition-colors hover:bg-slate-700 disabled:opacity-50"
        >
          Burst (10x)
        </button>
      </div>
    </div>
  );
}
