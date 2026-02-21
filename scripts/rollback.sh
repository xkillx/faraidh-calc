#!/bin/bash
# ========================================
# FaraidhCalc Rollback Script
# ========================================
# This script rolls back to the previous deployment

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.prod.yml"
ENV_FILE="$PROJECT_ROOT/.env"
BACKUP_DIR="$PROJECT_ROOT/backups"

# Create backup directory
mkdir -p "$BACKUP_DIR"

# Backup current database
backup_database() {
    log_info "Backing up database..."
    TIMESTAMP=$(date +%Y%m%d_%H%M%S)
    BACKUP_FILE="$BACKUP_DIR/db_backup_$TIMESTAMP.sql"

    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" exec -T mysql \
        mysqldump -u root -p"${DB_ROOT_PASSWORD}" faraidh > "$BACKUP_FILE"

    log_info "Database backup saved to: $BACKUP_FILE"
}

# Rollback to previous version
rollback_version() {
    log_warn "Rolling back to previous version..."

    # Check if there's a previous git commit
    cd "$PROJECT_ROOT"

    # Get current commit
    CURRENT_COMMIT=$(git rev-parse HEAD)
    log_info "Current commit: $CURRENT_COMMIT"

    # Rollback to previous commit
    log_warn "Resetting to previous commit..."
    git reset --hard HEAD~1

    # Rebuild and restart
    log_info "Rebuilding and restarting services..."
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" down
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" build --no-cache
    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" up -d

    log_info "Waiting for services to start..."
    sleep 15

    log_info "Rollback completed"
}

# Restore database from backup
restore_database() {
    log_info "Available database backups:"
    ls -lh "$BACKUP_DIR"/*.sql 2>/dev/null || log_warn "No backups found"

    if [ -z "$1" ]; then
        read -p "Enter backup file name: " BACKUP_FILE
    else
        BACKUP_FILE="$1"
    fi

    if [ -f "$BACKUP_FILE" ]; then
        log_info "Restoring database from $BACKUP_FILE..."
        docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" exec -T mysql \
            mysql -u root -p"${DB_ROOT_PASSWORD}" faraidh < "$BACKUP_FILE"
        log_info "Database restored"
    else
        log_error "Backup file not found: $BACKUP_FILE"
        exit 1
    fi
}

# Main
main() {
    log_info "Starting rollback process..."

    case "${1:-version}" in
        database)
            restore_database "$2"
            ;;
        version)
            backup_database
            rollback_version
            ;;
        *)
            log_error "Unknown rollback type: $1"
            echo "Usage: $0 [version|database] [backup_file]"
            exit 1
            ;;
    esac

    log_info "Rollback completed"
}

main "$@"
