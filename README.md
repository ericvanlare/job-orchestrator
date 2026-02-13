# Deterministic Job Orchestrator

A deterministic job execution engine with DAG-based scheduling, real-time monitoring, and a web dashboard.

## Architecture

```
                    ┌─────────────────────────────────────┐
                    │          Kind Cluster                │
                    │                                     │
  localhost:80      │  ┌───────────────────────────────┐  │
 ──────────────────►│  │      Ingress (nginx)          │  │
                    │  └──────┬────────────────┬───────┘  │
                    │         │                │          │
                    │    /api/*           /*              │
                    │         │                │          │
                    │  ┌──────▼──────┐  ┌──────▼──────┐  │
                    │  │   Backend   │  │  Frontend   │  │
                    │  │  (Rust)     │  │  (React)    │  │
                    │  │  :8080 x2   │  │  :80 x1     │  │
                    │  └─────────────┘  └─────────────┘  │
                    │                                     │
                    │  ┌─────────────────────────────┐    │
                    │  │  Prometheus + Grafana (opt)  │    │
                    │  │  :30300                      │    │
                    │  └─────────────────────────────┘    │
                    └─────────────────────────────────────┘
```

## Prerequisites

- [Docker Desktop](https://www.docker.com/products/docker-desktop/)
- [kind](https://kind.sigs.k8s.io/)
- [kubectl](https://kubernetes.io/docs/tasks/tools/)
- [Terraform](https://developer.hashicorp.com/terraform/install) (>= 1.5)
- [Helm](https://helm.sh/) (optional, for observability stack)

## Quick Start

```bash
./run.sh
```

With Prometheus and Grafana:

```bash
WITH_OBSERVABILITY=1 ./run.sh
```

## API Endpoints

| Endpoint             | Method | Description                  |
|----------------------|--------|------------------------------|
| `/api/healthz`       | GET    | Health check                 |
| `/api/stats`         | GET    | Scheduler statistics         |
| `/api/metrics`       | GET    | Prometheus metrics           |

## Tech Stack

| Component  | Technology       |
|------------|------------------|
| Backend    | Rust             |
| Frontend   | React            |
| Infra      | Kind, Terraform  |
| Ingress    | nginx            |
| Monitoring | Prometheus, Grafana |

## Project Structure

```
job-orchestrator/
├── run.sh                                  # One-command deploy
├── backend/                                # Rust API server
├── frontend/                               # React dashboard
└── deploy/
    ├── kind/
    │   └── kind-config.yaml                # Kind cluster config
    ├── terraform/
    │   ├── versions.tf                     # Provider versions
    │   ├── main.tf                         # K8s resources
    │   ├── variables.tf                    # Input variables
    │   └── outputs.tf                      # Output values
    └── helm/
        └── kube-prometheus-stack-values.yaml
```

## Tear Down

```bash
kind delete cluster --name orchestrator
```
