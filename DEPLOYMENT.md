# FaraidhCalc Deployment Guide

This guide covers deploying FaraidhCalc to production using Docker and Docker Compose.

---

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Initial Setup](#initial-setup)
3. [Environment Configuration](#environment-configuration)
4. [SSL Certificate Setup](#ssl-certificate-setup)
5. [Deployment](#deployment)
6. [Post-Deployment](#post-deployment)
7. [Monitoring](#monitoring)
8. [Backup and Restore](#backup-and-restore)
9. [Troubleshooting](#troubleshooting)
10. [Rollback Procedures](#rollback-procedures)

---

## Prerequisites

### Server Requirements

- **OS**: Ubuntu 22.04 LTS or Debian 12
- **CPU**: 2 cores minimum
- **RAM**: 4GB minimum
- **Storage**: 40GB SSD
- **Network**: Public IP with domain name

### Software Requirements

```bash
# Update system
sudo apt update && sudo apt upgrade -y

# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Install Docker Compose
sudo apt install docker-compose-plugin -y

# Add user to docker group
sudo usermod -aG docker $USER

# Install Certbot for SSL
sudo apt install certbot -y
```

### Domain Configuration

- Point your domain (e.g., faraidhcalc.com) to your server IP
- Create A record for @ and www subdomains

---

## Initial Setup

### 1. Clone Repository

```bash
git clone https://github.com/xkillx/faraidh-calc.git
cd faraidh-calc
```

### 2. Create Environment File

```bash
cp .env.example .env
nano .env
```

Update the following values:

```bash
# Change these to secure values
DB_PASSWORD=your_secure_password
DB_ROOT_PASSWORD=your_secure_root_password
JWT_SECRET=your_jwt_secret_key

# Update domain
APP_URL=https://faraidhcalc.com
API_URL=https://faraidhcalc.com/api
CORS_ALLOWED_ORIGINS=https://faraidhcalc.com,https://www.faraidhcalc.com
```

### 3. Create Required Directories

```bash
mkdir -p backups/{database,files}
mkdir -p infra/nginx/ssl
mkdir -p infra/certbot
```

---

## Environment Configuration

### Production Environment Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `APP_ENV` | Application environment | `production` |
| `APP_DEBUG` | Debug mode | `false` |
| `APP_URL` | Application URL | `https://faraidhcalc.com` |
| `DB_PASSWORD` | Database user password | *secure password* |
| `DB_ROOT_PASSWORD` | Database root password | *secure password* |
| `JWT_SECRET` | JWT signing secret | *random string* |
| `CORS_ALLOWED_ORIGINS` | Allowed CORS origins | *your domains* |

---

## SSL Certificate Setup

### Option 1: Let's Encrypt (Recommended)

```bash
# Run SSL setup script
./scripts/setup-ssl.sh faraidhcalc.com admin@faraidhcalc.com
```

### Option 2: Custom SSL Certificates

```bash
# Copy your certificates
cp your-cert.pem infra/nginx/ssl/fullchain.pem
cp your-key.pem infra/nginx/ssl/privkey.pem
cp your-chain.pem infra/nginx/ssl/chain.pem

# Set permissions
chmod 644 infra/nginx/ssl/*.pem
```

---

## Deployment

### Deploy to Production

```bash
# Full deployment (builds images, restarts services)
./scripts/deploy.sh

# Deploy without rebuilding images
./scripts/deploy.sh --skip-build

# Deploy and show logs
./scripts/deploy.sh --logs
```

### Manual Deployment Steps

```bash
# 1. Stop existing containers
docker-compose -f docker-compose.prod.yml down

# 2. Build images
docker-compose -f docker-compose.prod.yml build

# 3. Start services
docker-compose -f docker-compose.prod.yml up -d

# 4. Check status
docker-compose -f docker-compose.prod.yml ps

# 5. View logs
docker-compose -f docker-compose.prod.yml logs -f
```

---

## Post-Deployment

### Health Checks

```bash
# Run health check script
./scripts/health-check.sh

# Check with logs
./scripts/health-check.sh --logs
```

### Manual Health Check

```bash
# Check containers
docker ps

# Check frontend
curl -I https://faraidhcalc.com

# Check API
curl https://faraidhcalc.com/api/health

# Check backend logs
docker logs faraidh-backend --tail=50 -f
```

### Database Migration

```bash
# Run migrations (if using migration tool)
docker-compose -f docker-compose.prod.yml exec backend migrate

# Access database directly
docker-compose -f docker-compose.prod.yml exec mysql mysql -u faraidh_user -p faraidh
```

---

## Monitoring

### View Logs

```bash
# All services
docker-compose -f docker-compose.prod.yml logs -f

# Specific service
docker logs faraidh-backend --tail=100 -f
docker logs faraidh-nginx --tail=100 -f
docker logs faraidh-mysql --tail=100 -f
```

### Resource Monitoring

```bash
# Container stats
docker stats

# System resources
htop
df -h
free -m
```

### Log Locations

| Service | Log Location |
|---------|-------------|
| NGINX access | `infra/nginx/logs/access.log` |
| NGINX error | `infra/nginx/logs/error.log` |
| Backend | Container stdout/stderr |
| MySQL | `infra/mysql/logs/` |

---

## Backup and Restore

### Automated Backups

```bash
# Run full backup
./scripts/backup.sh

# Backup only database
./scripts/backup.sh database

# Backup only configuration files
./scripts/backup.sh files

# Clean old backups
./scripts/backup.sh clean
```

### Manual Database Backup

```bash
docker-compose -f docker-compose.prod.yml exec mysql \
    mysqldump -u root -p faraidh | gzip > backups/faraidh_manual.sql.gz
```

### Restore from Backup

```bash
# Restore database
./scripts/rollback.sh database backups/database/faraidh_20250101_120000.sql.gz

# Manual restore
gunzip < backups/faraidh_backup.sql.gz | \
    docker-compose -f docker-compose.prod.yml exec -T mysql \
    mysql -u root -p faraidh
```

---

## Troubleshooting

### Container Not Starting

```bash
# Check container logs
docker logs faraidh-backend

# Check container status
docker inspect faraidh-backend

# Restart specific service
docker-compose -f docker-compose.prod.yml restart backend
```

### Database Connection Issues

```bash
# Check MySQL is running
docker ps | grep mysql

# Test database connection
docker-compose -f docker-compose.prod.yml exec backend \
    curl -f http://mysql:3306

# Check MySQL logs
docker logs faraidh-mysql --tail=50
```

### SSL Certificate Issues

```bash
# Verify certificates exist
ls -la infra/nginx/ssl/

# Check certificate expiration
openssl x509 -in infra/nginx/ssl/fullchain.pem -noout -dates

# Renew certificate
./scripts/setup-ssl.sh faraidhcalc.com admin@faraidhcalc.com
```

### High Memory/CPU Usage

```bash
# Check resource usage
docker stats

# Restart services
docker-compose -f docker-compose.prod.yml restart

# Cleanup old images
docker system prune -a
```

### Application Errors

```bash
# Check backend logs
docker logs faraidh-backend --tail=100

# Check environment variables
docker-compose -f docker-compose.prod.yml config

# Access backend shell
docker exec -it faraidh-backend sh
```

---

## Rollback Procedures

### Rollback to Previous Version

```bash
# Automatic version rollback
./scripts/rollback.sh version
```

### Manual Rollback

```bash
# 1. Checkout previous commit
git log --oneline -10
git reset --hard <previous-commit-hash>

# 2. Rebuild and restart
./scripts/deploy.sh --skip-build
```

### Rollback Database

```bash
# List available backups
ls -lh backups/database/

# Restore specific backup
./scripts/rollback.sh database backups/database/faraidh_<timestamp>.sql.gz
```

---

## Maintenance Tasks

### Update Application

```bash
# 1. Pull latest code
git pull origin main

# 2. Deploy
./scripts/deploy.sh
```

### Clean Up

```bash
# Remove old Docker images
docker image prune -a

# Remove unused volumes
docker volume prune

# Cleanup backups
./scripts/backup.sh clean
```

### Security Updates

```bash
# Update system packages
sudo apt update && sudo apt upgrade -y

# Renew SSL certificates
certbot renew

# Restart services
docker-compose -f docker-compose.prod.yml restart
```

---

## Firewall Configuration

```bash
# Configure UFW firewall
sudo ufw default deny incoming
sudo ufw default allow outgoing
sudo ufw allow ssh
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp
sudo ufw enable

# Check status
sudo ufw status
```

---

## Performance Tuning

### MySQL Optimization

Edit `infra/mysql/my.cnf`:

```ini
# Increase for production
innodb_buffer_pool_size = 512M
max_connections = 200
```

### NGINX Optimization

Edit `infra/nginx/nginx.conf`:

```nginx
# Increase worker processes
worker_processes auto;
worker_connections 2048;
```

---

## Security Checklist

- [ ] Change all default passwords
- [ ] Enable SSL/HTTPS
- [ ] Configure firewall
- [ ] Set up automatic backups
- [ ] Enable fail2ban for SSH
- [ ] Disable root login
- [ ] Use SSH key authentication
- [ ] Set up monitoring alerts
- [ ] Review security headers
- [ ] Implement rate limiting

---

## Support

For issues and questions:

- GitHub Issues: https://github.com/xkillx/faraidh-calc/issues
- Logs: Check container logs first

---

## Quick Reference

| Command | Description |
|---------|-------------|
| `./scripts/deploy.sh` | Deploy to production |
| `./scripts/health-check.sh` | Check service health |
| `./scripts/backup.sh` | Create backups |
| `./scripts/rollback.sh version` | Rollback application |
| `docker-compose -f docker-compose.prod.yml logs -f` | View all logs |
| `docker stats` | View resource usage |

---

Last updated: 2025-02-21
