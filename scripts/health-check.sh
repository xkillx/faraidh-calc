#!/bin/bash
# ========================================
# FaraidhCalc Health Check Script
# ========================================
# This script checks the health of all services

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

PASS="${GREEN}✓${NC}"
FAIL="${RED}✗${NC}"
WARN="${YELLOW}⚠${NC}"
INFO="${BLUE}ℹ${NC}"

# Configuration
COMPOSE_FILE="./docker-compose.prod.yml"
BASE_URL="${APP_URL:-http://localhost}"

# Functions
check_service() {
    local name=$1
    local url=$2
    local expected=${3:-200}

    echo -n "Checking $name... "

    if curl -f -s -o /dev/null -w "%{http_code}" "$url" | grep -q "$expected"; then
        echo -e "$PASS"
        return 0
    else
        echo -e "$FAIL"
        return 1
    fi
}

check_container() {
    local name=$1
    echo -n "Checking container $name... "

    if docker ps --format '{{.Names}}' | grep -q "^${name}$"; then
        echo -e "$PASS"
        return 0
    else
        echo -e "$FAIL"
        return 1
    fi
}

check_disk_space() {
    echo -n "Checking disk space... "

    local usage=$(df -h / | awk 'NR==2 {print $5}' | sed 's/%//')

    if [ "$usage" -lt 80 ]; then
        echo -e "$PASS (${usage}%)"
        return 0
    elif [ "$usage" -lt 90 ]; then
        echo -e "$WARN (${usage}%)"
        return 0
    else
        echo -e "$FAIL (${usage}%)"
        return 1
    fi
}

check_memory() {
    echo -n "Checking memory... "

    local total=$(free -m | awk 'NR==2 {print $2}')
    local used=$(free -m | awk 'NR==2 {print $3}')
    local percent=$((used * 100 / total))

    if [ "$percent" -lt 80 ]; then
        echo -e "$PASS (${percent}%)"
        return 0
    elif [ "$percent" -lt 90 ]; then
        echo -e "$WARN (${percent}%)"
        return 0
    else
        echo -e "$FAIL (${percent}%)"
        return 1
    fi
}

# ========================================
# Main Health Check
# ========================================
main() {
    echo -e "${BLUE}=====================================${NC}"
    echo -e "${BLUE}  FaraidhCalc Health Check${NC}"
    echo -e "${BLUE}=====================================${NC}"
    echo ""

    # Check containers
    echo -e "${BLUE}Containers:${NC}"
    check_container "faraidh-nginx"
    check_container "faraidh-backend"
    check_container "faraidh-frontend"
    check_container "faraidh-mysql"
    echo ""

    # Check services
    echo -e "${BLUE}Services:${NC}"
    check_service "Frontend" "$BASE_URL/" 200
    check_service "Frontend Health" "$BASE_URL/health" 200
    check_service "API Health" "$BASE_URL/api/health" 200
    echo ""

    # Check system resources
    echo -e "${BLUE}System Resources:${NC}"
    check_disk_space
    check_memory
    echo ""

    # Check Docker resources
    echo -e "${BLUE}Docker Resources:${NC}"
    docker stats --no-stream --format "table {{.Name}}\t{{.CPUPerc}}\t{{.MemUsage}}" || true
    echo ""

    # Recent logs
    if [ "$1" == "--logs" ]; then
        echo -e "${BLUE}Recent Errors (last 10):${NC}"
        docker-compose -f "$COMPOSE_FILE" logs --tail=10 --since=1h | grep -i error || echo "No errors found"
        echo ""
    fi

    echo -e "${GREEN}=====================================${NC}"
    echo -e "${GREEN}Health check completed${NC}"
    echo -e "${GREEN}=====================================${NC}"
}

main "$@"
