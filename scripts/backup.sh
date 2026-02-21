#!/bin/bash
# ========================================
# FaraidhCalc Backup Script
# ========================================
# This script creates backups of database and files

set -e

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_section() {
    echo -e "${BLUE}=== $1 ===${NC}"
}

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.prod.yml"
ENV_FILE="$PROJECT_ROOT/.env"
BACKUP_DIR="$PROJECT_ROOT/backups"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

# Load environment
source "$ENV_FILE"

# Create backup directory
mkdir -p "$BACKUP_DIR/database"
mkdir -p "$BACKUP_DIR/files"

log_section "FaraidhCalc Backup"
log_info "Timestamp: $TIMESTAMP"
log_info "Backup directory: $BACKUP_DIR"

# Backup database
backup_database() {
    log_section "Backing up MySQL database"

    BACKUP_FILE="$BACKUP_DIR/database/faraidh_$TIMESTAMP.sql.gz"

    docker-compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" exec -T mysql \
        mysqldump \
        -u root \
        -p"${DB_ROOT_PASSWORD}" \
        --single-transaction \
        --quick \
        --lock-tables=false \
        faraidh | gzip > "$BACKUP_FILE"

    log_info "Database backup: $BACKUP_FILE"
    ls -lh "$BACKUP_FILE"
}

# Backup files
backup_files() {
    log_section "Backing up configuration files"

    TAR_FILE="$BACKUP_DIR/files/config_$TIMESTAMP.tar.gz"

    tar -czf "$TAR_FILE" \
        -C "$PROJECT_ROOT" \
        .env \
        docker-compose.prod.yml \
        infra/ 2>/dev/null || true

    log_info "Files backup: $TAR_FILE"
    ls -lh "$TAR_FILE"
}

# Cleanup old backups
cleanup_old_backups() {
    log_section "Cleaning up old backups"

    # Keep only last 7 days of database backups
    find "$BACKUP_DIR/database" -name "faraidh_*.sql.gz" -mtime +7 -delete 2>/dev/null || true

    # Keep only last 30 days of file backups
    find "$BACKUP_DIR/files" -name "config_*.tar.gz" -mtime +30 -delete 2>/dev/null || true

    log_info "Old backups cleaned up"
}

# Show backup summary
show_summary() {
    log_section "Backup Summary"
    echo "Database backups:"
    ls -lh "$BACKUP_DIR/database/" 2>/dev/null | tail -5
    echo ""
    echo "File backups:"
    ls -lh "$BACKUP_DIR/files/" 2>/dev/null | tail -5
}

# ========================================
# Main
# ========================================
main() {
    case "${1:-all}" in
        database)
            backup_database
            ;;
        files)
            backup_files
            ;;
        all)
            backup_database
            backup_files
            cleanup_old_backups
            show_summary
            ;;
        clean)
            cleanup_old_backups
            ;;
        *)
            echo "Usage: $0 [all|database|files|clean]"
            exit 1
            ;;
    esac

    log_info "Backup completed"
}

main "$@"
