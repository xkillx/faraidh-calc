#!/bin/bash
# ========================================
# FaraidhCalc Production Deployment Script
# ========================================
# This script automates the deployment process

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.prod.yml"
ENV_FILE="$PROJECT_ROOT/.env"

# Functions
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if .env file exists
check_env_file() {
    if [ ! -f "$ENV_FILE" ]; then
        log_error ".env file not found. Please copy .env.example to .env and configure it."
        exit 1
    fi
    log_info "Environment file found"
}

# Validate required environment variables
validate_env() {
    source "$ENV_FILE"

    required_vars=("DB_PASSWORD" "DB_ROOT_PASSWORD" "JWT_SECRET")

    for var in "${required_vars[@]}"; do
        if [ -z "${!var}" ] || [[ "${!var}" == *"CHANGE_THIS"* ]]; then
            log_error "Required environment variable $var is not set or uses default value."
            log_error "Please update your .env file with secure values."
            exit 1
        fi
    done

    log_info "Environment variables validated"
}

# Stop existing containers
stop_containers() {
    log_info "Stopping existing containers..."
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" down
}

# Pull latest code
pull_code() {
    log_info "Pulling latest code from git..."
    cd "$PROJECT_ROOT"
    git pull origin main
}

# Build Docker images
build_images() {
    log_info "Building Docker images..."
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" build --no-cache
}

# Start containers
start_containers() {
    log_info "Starting containers..."
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" up -d

    log_info "Waiting for services to be healthy..."
    sleep 10
}

# Run database migrations
run_migrations() {
    log_info "Running database migrations..."
    # Add migration command here when implemented
    # docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" exec backend migrate
}

# Health check
health_check() {
    log_info "Running health checks..."

    # Check backend
    if curl -f -s http://localhost:8080/health > /dev/null 2>&1; then
        log_info "Backend is healthy"
    else
        log_error "Backend health check failed"
        return 1
    fi

    # Check frontend
    if curl -f -s http://localhost/health > /dev/null 2>&1; then
        log_info "Frontend is healthy"
    else
        log_error "Frontend health check failed"
        return 1
    fi

    log_info "All services are healthy"
}

# Show logs
show_logs() {
    log_info "Showing recent logs (press Ctrl+C to exit)..."
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" logs --tail=50 -f
}

# Cleanup old images
cleanup() {
    log_info "Cleaning up old Docker images..."
    docker image prune -af
}

# ========================================
# Main Deployment Flow
# ========================================
main() {
    log_info "Starting FaraidhCalc deployment..."
    log_info "===================================="

    # Parse command line arguments
    SKIP_BUILD=false
    SHOW_LOGS=false

    while [[ $# -gt 0 ]]; do
        case $1 in
            --skip-build)
                SKIP_BUILD=true
                shift
                ;;
            --logs)
                SHOW_LOGS=true
                shift
                ;;
            --cleanup)
                cleanup
                exit 0
                ;;
            --help)
                echo "Usage: $0 [OPTIONS]"
                echo "Options:"
                echo "  --skip-build    Skip rebuilding Docker images"
                echo "  --logs          Show logs after deployment"
                echo "  --cleanup       Cleanup old Docker images"
                echo "  --help          Show this help message"
                exit 0
                ;;
            *)
                log_error "Unknown option: $1"
                exit 1
                ;;
        esac
    done

    # Pre-deployment checks
    check_env_file
    validate_env

    # Optional: Pull latest code
    if [ "$SKIP_BUILD" = false ]; then
        pull_code
    fi

    # Stop existing containers
    stop_containers

    # Build images
    if [ "$SKIP_BUILD" = false ]; then
        build_images
    fi

    # Start containers
    start_containers

    # Run migrations
    run_migrations

    # Health check
    if health_check; then
        log_info "===================================="
        log_info "Deployment completed successfully!"
        log_info "Application is available at: https://faraidhcalc.com"

        if [ "$SHOW_LOGS" = true ]; then
            show_logs
        fi
    else
        log_error "Deployment failed health check. Rolling back..."
        stop_containers
        exit 1
    fi
}

# Run main function
main "$@"
