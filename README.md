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

## Contributing

This project follows the 7-day implementation plan. See `docs/plan.md` for details.
