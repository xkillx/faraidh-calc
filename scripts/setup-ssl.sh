#!/bin/bash
# ========================================
# SSL Certificate Setup Script (Let's Encrypt)
# ========================================
# This script obtains and configures SSL certificates using Let's Encrypt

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
DOMAIN="${1:-faraidhcalc.com}"
EMAIL="${2:-admin@faraidhcalc.com}"
SSL_DIR="./infra/nginx/ssl"
CERTBOT_DIR="./infra/certbot"

# Create directories
mkdir -p "$SSL_DIR"
mkdir -p "$CERTBOT_DIR"

log_info "Setting up SSL for domain: $DOMAIN"

# Check if certbot is installed
if ! command -v certbot &> /dev/null; then
    log_info "Installing certbot..."

    if command -v apt-get &> /dev/null; then
        sudo apt-get update
        sudo apt-get install -y certbot
    elif command -v yum &> /dev/null; then
        sudo yum install -y certbot
    elif command -v brew &> /dev/null; then
        brew install certbot
    else
        log_error "Cannot install certbot. Please install manually."
        exit 1
    fi
fi

# Obtain certificate
log_info "Obtaining SSL certificate from Let's Encrypt..."

sudo certbot certonly --standalone \
    -d "$DOMAIN" \
    -d "www.$DOMAIN" \
    --email "$EMAIL" \
    --agree-tos \
    --non-interactive \
    --keep-until-expiring

# Copy certificates to SSL directory
log_info "Copying certificates to $SSL_DIR..."

sudo cp /etc/letsencrypt/live/$DOMAIN/fullchain.pem "$SSL_DIR/"
sudo cp /etc/letsencrypt/live/$DOMAIN/privkey.pem "$SSL_DIR/"
sudo cp /etc/letsencrypt/live/$DOMAIN/chain.pem "$SSL_DIR/"

# Set permissions
sudo chown -R $USER:$USER "$SSL_DIR"
chmod 644 "$SSL_DIR"/*.pem

log_info "SSL certificates installed successfully"

# Setup auto-renewal
log_info "Setting up automatic certificate renewal..."

# Create renewal script
cat > ./scripts/renew-ssl.sh << 'EOF'
#!/bin/bash
# SSL Certificate Renewal Script

certbot renew --quiet --deploy-hook "
    cp /etc/letsencrypt/live/faraidhcalc.com/fullchain.pem ./infra/nginx/ssl/
    cp /etc/letsencrypt/live/faraidhcalc.com/privkey.pem ./infra/nginx/ssl/
    cp /etc/letsencrypt/live/faraidhcalc.com/chain.pem ./infra/nginx/ssl/
    docker-compose -f docker-compose.prod.yml exec nginx nginx -s reload 2>/dev/null || true
"
EOF

chmod +x ./scripts/renew-ssl.sh

# Add to crontab
log_info "Adding renewal to crontab..."

(crontab -l 2>/dev/null | grep -q "renew-ssl" || \
    (crontab -l 2>/dev/null; echo "0 0 * * * $(pwd)/scripts/renew-ssl.sh") | crontab -)

log_info "SSL setup completed!"
log_info "Certificates will auto-renew via cron job"
log_info "Certificates location: $SSL_DIR"
