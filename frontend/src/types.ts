export type JobStatus = 'queued' | 'running' | 'completed' | 'failed';

export type ToolType = 'hash' | 'sort' | 'sleep' | 'validate_graph';

export interface Job {
  id: string;
  tool: ToolType;
  status: JobStatus;
  payload: unknown;
  result?: unknown;
  error?: string;
  created_at: string;
  started_at?: string;
  completed_at?: string;
  duration_ms?: number;
}

export interface Stats {
  jobs_in_progress: number;
  jobs_queued: number;
  jobs_completed: number;
  jobs_failed: number;
  total_created: number;
  p50_ms: number | null;
  p95_ms: number | null;
  uptime_seconds: number;
}

export interface JobSpec {
  tool: ToolType;
  payload?: unknown;
}
