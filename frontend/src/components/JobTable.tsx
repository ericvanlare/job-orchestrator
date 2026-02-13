import { useState } from 'react';
import type { Job } from '../types';
import StatusBadge from './StatusBadge';

interface JobTableProps {
  jobs: Job[];
}

function truncateId(id: string): string {
  return id.length > 8 ? id.slice(0, 8) : id;
}

function formatTime(iso: string): string {
  return new Date(iso).toLocaleTimeString();
}

export default function JobTable({ jobs }: JobTableProps) {
  const [expandedId, setExpandedId] = useState<string | null>(null);

  return (
    <div className="rounded-lg bg-slate-800 shadow">
      <div className="border-b border-slate-700 px-6 py-4">
        <h2 className="text-lg font-semibold text-slate-100">Recent Jobs</h2>
      </div>
      <div className="overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead>
            <tr className="border-b border-slate-700 text-slate-400">
              <th className="px-6 py-3 font-medium">ID</th>
              <th className="px-6 py-3 font-medium">Tool</th>
              <th className="px-6 py-3 font-medium">Status</th>
              <th className="px-6 py-3 font-medium">Duration</th>
              <th className="px-6 py-3 font-medium">Created</th>
            </tr>
          </thead>
          <tbody>
            {jobs.length === 0 && (
              <tr>
                <td
                  colSpan={5}
                  className="px-6 py-8 text-center text-slate-500"
                >
                  No jobs yet
                </td>
              </tr>
            )}
            {jobs.map((job) => (
              <JobRow
                key={job.id}
                job={job}
                expanded={expandedId === job.id}
                onToggle={() =>
                  setExpandedId(expandedId === job.id ? null : job.id)
                }
              />
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function JobRow({
  job,
  expanded,
  onToggle,
}: {
  job: Job;
  expanded: boolean;
  onToggle: () => void;
}) {
  return (
    <>
      <tr
        onClick={onToggle}
        className="cursor-pointer border-b border-slate-700/50 transition-colors hover:bg-slate-700/30"
      >
        <td className="px-6 py-3 font-mono text-slate-300">
          {truncateId(job.id)}
        </td>
        <td className="px-6 py-3 text-slate-300">{job.tool}</td>
        <td className="px-6 py-3">
          <StatusBadge status={job.status} />
        </td>
        <td className="px-6 py-3 font-mono text-slate-400">
          {job.duration_ms != null ? `${job.duration_ms} ms` : '—'}
        </td>
        <td className="px-6 py-3 text-slate-400">
          {formatTime(job.created_at)}
        </td>
      </tr>
      {expanded && (
        <tr className="border-b border-slate-700/50 bg-slate-900/50">
          <td colSpan={5} className="px-6 py-4">
            <div className="space-y-3">
              <div>
                <p className="mb-1 text-xs font-medium uppercase text-slate-500">
                  Full ID
                </p>
                <p className="font-mono text-sm text-slate-300">{job.id}</p>
              </div>
              <div>
                <p className="mb-1 text-xs font-medium uppercase text-slate-500">
                  Payload
                </p>
                <pre className="rounded bg-slate-800 p-3 font-mono text-sm text-slate-300">
                  {JSON.stringify(job.payload, null, 2)}
                </pre>
              </div>
              {job.result !== undefined && (
                <div>
                  <p className="mb-1 text-xs font-medium uppercase text-slate-500">
                    Result
                  </p>
                  <pre className="rounded bg-slate-800 p-3 font-mono text-sm text-green-400">
                    {JSON.stringify(job.result, null, 2)}
                  </pre>
                </div>
              )}
              {job.error && (
                <div>
                  <p className="mb-1 text-xs font-medium uppercase text-slate-500">
                    Error
                  </p>
                  <pre className="rounded bg-slate-800 p-3 font-mono text-sm text-red-400">
                    {job.error}
                  </pre>
                </div>
              )}
            </div>
          </td>
        </tr>
      )}
    </>
  );
}
