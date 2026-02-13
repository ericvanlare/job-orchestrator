resource "kubernetes_namespace_v1" "orchestrator" {
  metadata {
    name = var.namespace
  }
}

resource "kubernetes_deployment_v1" "backend" {
  metadata {
    name      = "orchestrator-backend"
    namespace = kubernetes_namespace_v1.orchestrator.metadata[0].name
    labels = {
      app       = "orchestrator"
      component = "backend"
    }
  }

  spec {
    replicas = var.backend_replicas

    selector {
      match_labels = {
        app       = "orchestrator"
        component = "backend"
      }
    }

    template {
      metadata {
        labels = {
          app       = "orchestrator"
          component = "backend"
        }
      }

      spec {
        container {
          name              = "backend"
          image             = var.backend_image
          image_pull_policy = "Never"

          port {
            container_port = 8080
          }

          env {
            name  = "MAX_CONCURRENCY"
            value = tostring(var.max_concurrency)
          }

          resources {
            limits = {
              cpu    = "500m"
              memory = "256Mi"
            }
            requests = {
              cpu    = "100m"
              memory = "128Mi"
            }
          }

          liveness_probe {
            http_get {
              path = "/api/healthz"
              port = 8080
            }
            period_seconds = 10
          }

          readiness_probe {
            http_get {
              path = "/api/healthz"
              port = 8080
            }
            period_seconds = 5
          }
        }
      }
    }
  }
}

resource "kubernetes_service_v1" "backend" {
  metadata {
    name      = "orchestrator-backend"
    namespace = kubernetes_namespace_v1.orchestrator.metadata[0].name
    labels = {
      app       = "orchestrator"
      component = "backend"
    }
  }

  spec {
    type = "ClusterIP"

    selector = {
      app       = "orchestrator"
      component = "backend"
    }

    port {
      port        = 8080
      target_port = 8080
    }
  }
}

resource "kubernetes_deployment_v1" "frontend" {
  metadata {
    name      = "orchestrator-frontend"
    namespace = kubernetes_namespace_v1.orchestrator.metadata[0].name
    labels = {
      app       = "orchestrator"
      component = "frontend"
    }
  }

  spec {
    replicas = var.frontend_replicas

    selector {
      match_labels = {
        app       = "orchestrator"
        component = "frontend"
      }
    }

    template {
      metadata {
        labels = {
          app       = "orchestrator"
          component = "frontend"
        }
      }

      spec {
        container {
          name              = "frontend"
          image             = var.frontend_image
          image_pull_policy = "Never"

          port {
            container_port = 80
          }

          resources {
            limits = {
              cpu    = "200m"
              memory = "128Mi"
            }
            requests = {
              cpu    = "50m"
              memory = "64Mi"
            }
          }
        }
      }
    }
  }
}

resource "kubernetes_service_v1" "frontend" {
  metadata {
    name      = "orchestrator-frontend"
    namespace = kubernetes_namespace_v1.orchestrator.metadata[0].name
    labels = {
      app       = "orchestrator"
      component = "frontend"
    }
  }

  spec {
    type = "ClusterIP"

    selector = {
      app       = "orchestrator"
      component = "frontend"
    }

    port {
      port        = 80
      target_port = 80
    }
  }
}

resource "kubernetes_ingress_v1" "main" {
  metadata {
    name      = "orchestrator-ingress"
    namespace = kubernetes_namespace_v1.orchestrator.metadata[0].name
    labels = {
      app = "orchestrator"
    }
  }

  spec {
    ingress_class_name = "nginx"

    rule {
      host = "localhost"

      http {
        path {
          path      = "/api"
          path_type = "Prefix"

          backend {
            service {
              name = kubernetes_service_v1.backend.metadata[0].name

              port {
                number = 8080
              }
            }
          }
        }

        path {
          path      = "/"
          path_type = "Prefix"

          backend {
            service {
              name = kubernetes_service_v1.frontend.metadata[0].name

              port {
                number = 80
              }
            }
          }
        }
      }
    }
  }
}
