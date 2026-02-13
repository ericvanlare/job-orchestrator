output "namespace" {
  description = "The Kubernetes namespace for the orchestrator"
  value       = kubernetes_namespace_v1.orchestrator.metadata[0].name
}

output "backend_service_name" {
  description = "The name of the backend Kubernetes service"
  value       = kubernetes_service_v1.backend.metadata[0].name
}

output "frontend_service_name" {
  description = "The name of the frontend Kubernetes service"
  value       = kubernetes_service_v1.frontend.metadata[0].name
}
