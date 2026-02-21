# FaraidhCalc — Islamic Inheritance Engine

A production-grade Islamic inheritance calculator application built with **Angular + Rust + MySQL**.

## Project Overview

FaraidhCalc is a legal computation engine that calculates inheritance distribution according to Islamic law (Faraidh). The application provides accurate, auditable calculations based on Qur'anic guidelines and fiqh rules.

## Tech Stack

| Layer       | Technology                  |
| ----------- | --------------------------- |
| Frontend    | Angular + TypeScript        |
| Styling     | Tailwind CSS                |
| Backend     | Rust + Axum                 |
| Database    | MySQL 8                     |
| ORM         | SQLx                        |
| Infra       | Docker + NGINX              |

## Project Structure

```
faraidh-calc/
├── frontend/     # Angular application
├── backend/      # Rust API server
├── infra/        # Infrastructure configuration
├── docs/         # Documentation (PRD, plans, stack)
└── docker-compose.yml
```

## Development Setup

### Prerequisites

- Node.js v18+
- Angular CLI
- Rust toolchain (cargo)
- Docker & Docker Compose
- MySQL client (optional)

### Frontend Setup

```bash
cd frontend
npm install
ng serve
```

Access at: `http://localhost:4200`

### Backend Setup

```bash
cd backend
cargo run
```

### Database Setup

```bash
docker compose up -d mysql
```

## API Endpoints (Planned)

- `POST /api/calculate` - Calculate inheritance distribution
- `GET /api/calculation/:id` - Get calculation by ID
- `GET /api/report/:id` - Generate PDF report

## Features

- Accurate faraidh calculations based on Islamic law
- Support for all heir types (ashabul furudh, asabah)
- Hijab (blocking) rules
- Aul (overflow) and Radd (deficiency) handling
- Audit trail for all calculations
- Export to PDF

## License

MIT License

## Deployment

### Quick Start (Production)

```bash
# 1. Configure environment
cp .env.example .env
nano .env  # Update with your values

# 2. Setup SSL (optional - for production)
./scripts/setup-ssl.sh faraidhcalc.com admin@faraidhcalc.com

# 3. Deploy
./scripts/deploy.sh

# 4. Check health
./scripts/health-check.sh
```

### Deployment Scripts

| Script | Purpose |
|--------|---------|
| `./scripts/deploy.sh` | Deploy to production |
| `./scripts/health-check.sh` | Check service health |
| `./scripts/backup.sh` | Create backups |
| `./scripts/rollback.sh` | Rollback to previous version |
| `./scripts/setup-ssl.sh` | Setup SSL certificates |

For detailed deployment instructions, see [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

## Docker Services

```bash
# Start all services
docker-compose -f docker-compose.prod.yml up -d

# View logs
docker-compose -f docker-compose.prod.yml logs -f

# Stop services
docker-compose -f docker-compose.prod.yml down
```

## Development

### Running Tests

```bash
# Frontend tests
cd frontend
npm test

# Backend tests
cd backend
cargo test
```

### Code Quality

```bash
# Frontend linting
cd frontend
npm run lint

# Backend clippy
cd backend
cargo clippy
```

## Contributing

This project follows the 7-day implementation plan. See `docs/plan.md` for details.

## Documentation

- [PRD](docs/prd.md) - Product Requirements Document
- [Tech Stack](docs/stack.md) - Technology stack details
- [Design Guidelines](docs/design.md) - UI/UX design system
- [Day Plans](docs/) - Implementation plans for each day
- [Deployment Guide](docs/DEPLOYMENT.md) - Production deployment guide
