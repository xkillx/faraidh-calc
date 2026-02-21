# FaraidhCalc Deployment Scripts

This directory contains automation scripts for deploying and managing FaraidhCalc in production.

## Scripts

### deploy.sh
Main deployment script for production deployments.

**Usage:**
```bash
./scripts/deploy.sh [OPTIONS]
```

**Options:**
- `--skip-build` - Skip rebuilding Docker images
- `--logs` - Show logs after deployment
- `--cleanup` - Cleanup old Docker images
- `--help` - Show help message

**Example:**
```bash
# Full deployment
./scripts/deploy.sh

# Quick deployment without rebuild
./scripts/deploy.sh --skip-build

# Deploy and follow logs
./scripts/deploy.sh --logs
```

---

### rollback.sh
Rollback to previous deployment or restore database.

**Usage:**
```bash
./scripts/rollback.sh [type] [backup_file]
```

**Types:**
- `version` - Rollback to previous git version
- `database` - Restore database from backup

**Example:**
```bash
# Rollback to previous version
./scripts/rollback.sh version

# Restore database from backup
./scripts/rollback.sh database ../backups/database/faraidh_20250121.sql.gz
```

---

### backup.sh
Create backups of database and configuration files.

**Usage:**
```bash
./scripts/backup.sh [type]
```

**Types:**
- `all` - Backup everything (default)
- `database` - Backup only database
- `files` - Backup only configuration files
- `clean` - Clean up old backups

**Example:**
```bash
# Full backup
./scripts/backup.sh

# Database only
./scripts/backup.sh database

# Clean old backups
./scripts/backup.sh clean
```

---

### setup-ssl.sh
Obtain and configure SSL certificates using Let's Encrypt.

**Usage:**
```bash
./scripts/setup-ssl.sh [domain] [email]
```

**Example:**
```bash
./scripts/setup-ssl.sh faraidhcalc.com admin@faraidhcalc.com
```

---

### health-check.sh
Check health status of all services.

**Usage:**
```bash
./scripts/health-check.sh [OPTIONS]
```

**Options:**
- `--logs` - Show recent error logs

**Example:**
```bash
# Health check
./scripts/health-check.sh

# Health check with logs
./scripts/health-check.sh --logs
```

---

## Permissions

All scripts are executable by default. If you need to make them executable:

```bash
chmod +x scripts/*.sh
```

## Cron Jobs

Recommended cron jobs for automated tasks:

```bash
# Daily backup at 2 AM
0 2 * * * /path/to/faraidh-calc/scripts/backup.sh

# Weekly health check (Monday at 9 AM)
0 9 * * 1 /path/to/faraidh-calc/scripts/health-check.sh

# SSL certificate renewal (handled by certbot)
0 0 * * * certbot renew --quiet
```

To add these jobs:

```bash
crontab -e
```

## Troubleshooting

### Script Permission Denied

```bash
chmod +x scripts/*.sh
```

### Docker Compose Not Found

```bash
# Install Docker Compose plugin
sudo apt install docker-compose-plugin -y
```

### Environment Variables Not Set

```bash
# Create .env file from example
cp .env.example .env
nano .env
```
