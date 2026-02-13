#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

CLUSTER_NAME="orchestrator"
NAMESPACE="orchestrator"
BACKEND_IMAGE="orchestrator-backend:local"
FRONTEND_IMAGE="orchestrator-frontend:local"
WITH_OBSERVABILITY="${WITH_OBSERVABILITY:-0}"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log() { echo -e "${BLUE}==>${NC} $1"; }
success() { echo -e "${GREEN}==>${NC} $1"; }
warn() { echo -e "${YELLOW}==>${NC} $1"; }
error() { echo -e "${RED}==>${NC} $1" >&2; }

check_deps() {
    local missing=()
    for cmd in docker kind kubectl terraform; do
        if ! command -v "$cmd" &>/dev/null; then
            missing+=("$cmd")
        fi
    done
    if [[ ${#missing[@]} -gt 0 ]]; then
        error "Missing dependencies: ${missing[*]}"
        exit 1
    fi

    if ! docker info &>/dev/null; then
        error "Docker is not running. Please start Docker Desktop."
        exit 1
    fi
}

create_cluster() {
    if kind get clusters 2>/dev/null | grep -q "^${CLUSTER_NAME}$"; then
        log "Kind cluster '${CLUSTER_NAME}' already exists"
    else
        log "Creating kind cluster '${CLUSTER_NAME}'..."
        kind create cluster --name "${CLUSTER_NAME}" --config deploy/kind/kind-config.yaml
    fi
    kubectl config use-context "kind-${CLUSTER_NAME}" >/dev/null
}

install_ingress() {
    if kubectl -n ingress-nginx get deploy ingress-nginx-controller &>/dev/null; then
        log "Ingress-nginx already installed"
    else
        log "Installing ingress-nginx..."
        kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/main/deploy/static/provider/kind/deploy.yaml
        log "Waiting for ingress controller to be ready..."
        kubectl -n ingress-nginx wait --for=condition=ready pod -l app.kubernetes.io/component=controller --timeout=120s
    fi
}

build_images() {
    log "Building backend image..."
    docker build --platform linux/arm64 -t "${BACKEND_IMAGE}" backend

    log "Building frontend image..."
    docker build --platform linux/arm64 -t "${FRONTEND_IMAGE}" frontend
}

load_images() {
    log "Loading images into kind cluster..."
    kind load docker-image --name "${CLUSTER_NAME}" "${BACKEND_IMAGE}"
    kind load docker-image --name "${CLUSTER_NAME}" "${FRONTEND_IMAGE}"
}

deploy_terraform() {
    log "Initializing Terraform..."
    terraform -chdir=deploy/terraform init -upgrade -input=false

    log "Applying Terraform..."
    terraform -chdir=deploy/terraform apply -auto-approve -input=false \
        -var "namespace=${NAMESPACE}" \
        -var "backend_image=${BACKEND_IMAGE}" \
        -var "frontend_image=${FRONTEND_IMAGE}"
}

install_observability() {
    if ! command -v helm &>/dev/null; then
        warn "Helm not found, skipping observability stack"
        return
    fi
    log "Installing kube-prometheus-stack..."
    helm repo add prometheus-community https://prometheus-community.github.io/helm-charts 2>/dev/null || true
    helm repo update
    helm upgrade --install kube-prometheus-stack prometheus-community/kube-prometheus-stack \
        -n monitoring --create-namespace \
        -f deploy/helm/kube-prometheus-stack-values.yaml \
        --wait --timeout 5m
}

wait_for_rollout() {
    log "Waiting for deployments to be ready..."
    kubectl -n "${NAMESPACE}" rollout status deploy/orchestrator-backend --timeout=120s
    kubectl -n "${NAMESPACE}" rollout status deploy/orchestrator-frontend --timeout=120s
}

print_info() {
    echo ""
    success "Deployment complete!"
    echo ""
    echo "  Dashboard:  http://localhost/"
    echo "  API Health: http://localhost/api/healthz"
    echo "  API Stats:  http://localhost/api/stats"
    echo "  Metrics:    http://localhost/api/metrics"
    echo ""
    if [[ "${WITH_OBSERVABILITY}" == "1" ]]; then
        echo "  Grafana:    http://localhost:30300 (admin/admin)"
        echo ""
    fi
    echo "  To tear down: kind delete cluster --name ${CLUSTER_NAME}"
    echo ""
}

main() {
    log "Job Orchestrator - Local Deployment"
    echo ""
    check_deps
    create_cluster
    install_ingress
    build_images
    load_images
    deploy_terraform
    if [[ "${WITH_OBSERVABILITY}" == "1" ]]; then
        install_observability
    fi
    wait_for_rollout
    print_info
}

main "$@"
