import type { Job, JobSpec, Stats } from '../types';

const BASE_URL = import.meta.env.VITE_API_BASE_URL || '/api';

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE_URL}${path}`, {
    headers: { 'Content-Type': 'application/json' },
    ...options,
  });
  if (!res.ok) {
    const body = await res.text();
    throw new Error(`${res.status}: ${body}`);
  }
  return res.json() as Promise<T>;
}

export function createJob(spec: JobSpec): Promise<Job> {
  return request<Job>('/jobs', {
    method: 'POST',
    body: JSON.stringify(spec),
  });
}

export function listJobs(limit = 50): Promise<Job[]> {
  return request<Job[]>(`/jobs?limit=${limit}`);
}

export function getJob(id: string): Promise<Job> {
  return request<Job>(`/jobs/${id}`);
}

export function getStats(): Promise<Stats> {
  return request<Stats>('/stats');
}
