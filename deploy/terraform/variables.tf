variable "namespace" {
  description = "Kubernetes namespace for the orchestrator"
  type        = string
  default     = "orchestrator"
}

variable "backend_image" {
  description = "Docker image for the backend service"
  type        = string
  default     = "orchestrator-backend:local"
}

variable "frontend_image" {
  description = "Docker image for the frontend service"
  type        = string
  default     = "orchestrator-frontend:local"
}

variable "backend_replicas" {
  description = "Number of backend replicas"
  type        = number
  default     = 2
}

variable "frontend_replicas" {
  description = "Number of frontend replicas"
  type        = number
  default     = 1
}

variable "max_concurrency" {
  description = "Maximum concurrent jobs for the backend"
  type        = number
  default     = 8
}
