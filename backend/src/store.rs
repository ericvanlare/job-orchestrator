use chrono::Utc;
use prometheus::{Counter, Encoder, Gauge, Histogram, HistogramOpts, Registry, TextEncoder, opts};
use serde::Serialize;
use std::sync::Mutex;
use uuid::Uuid;

use crate::domain::job::{Job, JobSpec, JobStatus};

const MAX_JOBS: usize = 1000;
const MAX_DURATIONS: usize = 10000;

#[derive(Debug, Default)]
struct StoreMetrics {
    created_total: u64,
    completed_total: u64,
    failed_total: u64,
    durations_ms: Vec<u64>,
}

pub struct Store {
    jobs: Mutex<Vec<Job>>,
    metrics: Mutex<StoreMetrics>,
    start_time: chrono::DateTime<Utc>,
    pub prom_registry: Registry,
    pub prom_jobs_created: Counter,
    pub prom_jobs_completed: Counter,
    pub prom_jobs_failed: Counter,
    pub prom_jobs_in_flight: Gauge,
    pub prom_job_duration: Histogram,
}

impl Store {
    pub fn new() -> Self {
        let registry = Registry::new();

        let jobs_created = Counter::with_opts(opts!("jobs_created_total", "Total jobs created")).unwrap();
        let jobs_completed =
            Counter::with_opts(opts!("jobs_completed_total", "Total jobs completed successfully")).unwrap();
        let jobs_failed = Counter::with_opts(opts!("jobs_failed_total", "Total jobs failed")).unwrap();
        let jobs_in_flight = Gauge::with_opts(opts!("jobs_in_flight", "Currently running jobs")).unwrap();
        let job_duration = Histogram::with_opts(
            HistogramOpts::new("job_duration_seconds", "Job execution duration in seconds")
                .buckets(vec![0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0]),
        )
        .unwrap();

        registry.register(Box::new(jobs_created.clone())).unwrap();
        registry.register(Box::new(jobs_completed.clone())).unwrap();
        registry.register(Box::new(jobs_failed.clone())).unwrap();
        registry.register(Box::new(jobs_in_flight.clone())).unwrap();
        registry.register(Box::new(job_duration.clone())).unwrap();

        Self {
            jobs: Mutex::new(Vec::new()),
            metrics: Mutex::new(StoreMetrics::default()),
            start_time: Utc::now(),
            prom_registry: registry,
            prom_jobs_created: jobs_created,
            prom_jobs_completed: jobs_completed,
            prom_jobs_failed: jobs_failed,
            prom_jobs_in_flight: jobs_in_flight,
            prom_job_duration: job_duration,
        }
    }

    pub fn create_job(&self, spec: JobSpec) -> Job {
        let job = Job {
            id: Uuid::new_v4(),
            tool: spec.tool,
            status: JobStatus::Queued,
            payload: spec.payload.unwrap_or(serde_json::Value::Null),
            result: None,
            error: None,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            duration_ms: None,
        };

        let mut jobs = self.jobs.lock().unwrap();
        if jobs.len() >= MAX_JOBS {
            jobs.remove(0);
        }
        jobs.push(job.clone());

        let mut metrics = self.metrics.lock().unwrap();
        metrics.created_total += 1;

        self.prom_jobs_created.inc();

        job
    }

    pub fn get_job(&self, id: Uuid) -> Option<Job> {
        let jobs = self.jobs.lock().unwrap();
        jobs.iter().find(|j| j.id == id).cloned()
    }

    pub fn list_jobs(&self, limit: usize) -> Vec<Job> {
        let jobs = self.jobs.lock().unwrap();
        jobs.iter().rev().take(limit).cloned().collect()
    }

    pub fn update_job_status(
        &self,
        id: Uuid,
        status: JobStatus,
        result: Option<serde_json::Value>,
        error: Option<String>,
    ) {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
            let now = Utc::now();

            match status {
                JobStatus::Running => {
                    job.started_at = Some(now);
                    self.prom_jobs_in_flight.inc();
                }
                JobStatus::Completed | JobStatus::Failed => {
                    job.completed_at = Some(now);
                    if let Some(started) = job.started_at {
                        let duration = (now - started).num_milliseconds().max(0) as u64;
                        job.duration_ms = Some(duration);

                        let mut metrics = self.metrics.lock().unwrap();
                        if metrics.durations_ms.len() >= MAX_DURATIONS {
                            metrics.durations_ms.remove(0);
                        }
                        metrics.durations_ms.push(duration);

                        self.prom_job_duration.observe(duration as f64 / 1000.0);
                    }
                    self.prom_jobs_in_flight.dec();

                    let mut metrics = self.metrics.lock().unwrap();
                    match status {
                        JobStatus::Completed => {
                            metrics.completed_total += 1;
                            self.prom_jobs_completed.inc();
                        }
                        JobStatus::Failed => {
                            metrics.failed_total += 1;
                            self.prom_jobs_failed.inc();
                        }
                        _ => {}
                    }
                }
                _ => {}
            }

            job.status = status;
            job.result = result;
            job.error = error;
        }
    }

    pub fn get_stats(&self) -> Stats {
        let jobs = self.jobs.lock().unwrap();
        let metrics = self.metrics.lock().unwrap();

        let jobs_queued = jobs.iter().filter(|j| j.status == JobStatus::Queued).count() as u64;
        let jobs_in_progress = jobs.iter().filter(|j| j.status == JobStatus::Running).count() as u64;

        let (p50, p95) = compute_percentiles(&metrics.durations_ms);

        let uptime = (Utc::now() - self.start_time).num_seconds().max(0) as u64;

        Stats {
            jobs_in_progress,
            jobs_queued,
            jobs_completed: metrics.completed_total,
            jobs_failed: metrics.failed_total,
            total_created: metrics.created_total,
            p50_ms: p50,
            p95_ms: p95,
            uptime_seconds: uptime,
        }
    }

    pub fn encode_metrics(&self) -> String {
        let encoder = TextEncoder::new();
        let metric_families = self.prom_registry.gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    }
}

fn compute_percentiles(durations: &[u64]) -> (u64, u64) {
    if durations.is_empty() {
        return (0, 0);
    }
    let mut sorted = durations.to_vec();
    sorted.sort();
    let p50_idx = (sorted.len() as f64 * 0.50).ceil() as usize - 1;
    let p95_idx = (sorted.len() as f64 * 0.95).ceil() as usize - 1;
    (
        sorted[p50_idx.min(sorted.len() - 1)],
        sorted[p95_idx.min(sorted.len() - 1)],
    )
}

#[derive(Debug, Serialize)]
pub struct Stats {
    pub jobs_in_progress: u64,
    pub jobs_queued: u64,
    pub jobs_completed: u64,
    pub jobs_failed: u64,
    pub total_created: u64,
    pub p50_ms: u64,
    pub p95_ms: u64,
    pub uptime_seconds: u64,
}
