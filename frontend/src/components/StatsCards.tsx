import type { Stats } from '../types';

interface StatsCardsProps {
  stats: Stats | null;
}

function Card({
  label,
  value,
  color,
}: {
  label: string;
  value: number;
  color: string;
}) {
  return (
    <div className="rounded-lg bg-slate-800 p-5 shadow">
      <p className="text-sm text-slate-400">{label}</p>
      <p className={`mt-1 text-3xl font-bold ${color}`}>{value}</p>
    </div>
  );
}

function formatUptime(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  return `${h}h ${m}m ${s}s`;
}

export default function StatsCards({ stats }: StatsCardsProps) {
  if (!stats) {
    return (
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        {Array.from({ length: 4 }).map((_, i) => (
          <div
            key={i}
            className="h-24 animate-pulse rounded-lg bg-slate-800"
          />
        ))}
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <Card
          label="In Progress"
          value={stats.jobs_in_progress}
          color="text-blue-400"
        />
        <Card
          label="Queued"
          value={stats.jobs_queued}
          color="text-amber-400"
        />
        <Card
          label="Completed"
          value={stats.jobs_completed}
          color="text-green-400"
        />
        <Card label="Failed" value={stats.jobs_failed} color="text-red-400" />
      </div>
      <div className="flex flex-wrap gap-6 text-sm text-slate-400">
        <span>
          Total created:{' '}
          <span className="font-medium text-slate-200">
            {stats.total_created}
          </span>
        </span>
        {stats.p50_ms != null && (
          <span>
            p50:{' '}
            <span className="font-medium text-slate-200">
              {stats.p50_ms.toFixed(1)} ms
            </span>
          </span>
        )}
        {stats.p95_ms != null && (
          <span>
            p95:{' '}
            <span className="font-medium text-slate-200">
              {stats.p95_ms.toFixed(1)} ms
            </span>
          </span>
        )}
        <span>
          Uptime:{' '}
          <span className="font-medium text-slate-200">
            {formatUptime(stats.uptime_seconds)}
          </span>
        </span>
      </div>
    </div>
  );
}
