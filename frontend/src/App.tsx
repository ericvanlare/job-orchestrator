import { useState, useEffect, useCallback } from 'react';
import type { Job, Stats } from './types';
import { listJobs, getStats } from './api/client';
import StatsCards from './components/StatsCards';
import JobForm from './components/JobForm';
import JobTable from './components/JobTable';

export default function App() {
  const [jobs, setJobs] = useState<Job[]>([]);
  const [stats, setStats] = useState<Stats | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [j, s] = await Promise.all([listJobs(), getStats()]);
      setJobs(j);
      setStats(s);
    } catch {
      // API may not be running yet
    }
  }, []);

  useEffect(() => {
    void refresh();
    const id = setInterval(() => void refresh(), 2000);
    return () => clearInterval(id);
  }, [refresh]);

  return (
    <div className="min-h-screen bg-slate-900 text-slate-100">
      <header className="border-b border-slate-800 px-6 py-4">
        <h1 className="text-xl font-bold tracking-tight">
          Job Orchestrator
        </h1>
      </header>
      <main className="mx-auto max-w-6xl space-y-6 px-6 py-8">
        <StatsCards stats={stats} />
        <JobForm onSubmit={() => void refresh()} />
        <JobTable jobs={jobs} />
      </main>
    </div>
  );
}
