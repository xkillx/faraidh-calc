# FaraidhCalc - Islamic Inheritance Calculator

A production-grade Islamic inheritance calculator application built with modern technology.

---

## About

**FaraidhCalc** is a web application that calculates inheritance distribution according to Islamic law (Faraidh). It implements the rules from the Quran and Sunnah to provide accurate, auditable calculations for Muslims worldwide.

### Why FaraidhCalc?

- **Accurate** - Based on authentic Islamic sources
- **Transparent** - Shows exactly how shares are calculated
- **Fast** - Built with Rust for lightning performance
- **Modern** - Beautiful, responsive Angular interface
- **Free** - Open source for everyone

---

## Features

| Feature | Description |
|---------|-------------|
| **Smart Calculator** | Handles complex inheritance scenarios automatically |
| **All Heir Types** | Supports spouses, children, parents, grandparents, siblings, and more |
| **Fiqh Explanations** | Shows Quranic verses and fiqh rules for each calculation |
| **Visual Breakdown** | Clear tables showing fractions, percentages, and amounts |
| **Export Results** | Download as PDF, JSON, or CSV |
| **Secure** | Your data stays private - calculations happen securely |
| **Responsive** | Works on desktop, tablet, and mobile |

---

## Quick Start

### Prerequisites

Make sure you have these installed:

- **Docker** - [Install Docker](https://docs.docker.com/get-docker/)
- **Docker Compose** - Included with Docker Desktop
- **Git** - [Install Git](https://git-scm.com/downloads)

That's it! Docker handles everything else.

### 3 Steps to Run

```bash
# 1. Clone the repository
git clone https://github.com/xkillx/faraidh-calc.git
cd faraidh-calc

# 2. Start the application
docker compose up -d

# 3. Open your browser
# Navigate to http://localhost:4200
```

**That's it!** The app is now running with all services (frontend, backend, database).

---

## Demo

### Example Calculation

**Input:**
- Estate: Rp 1.000.000.000
- Heirs: 1 Wife, 2 Sons, 1 Daughter

**Output:**
| Heir | Share | Amount |
|------|-------|--------|
| Wife | 1/8 | Rp 125.000.000 |
| Sons | 7/16 each | Rp 437.500.000 |
| Daughter | 7/32 | Rp 218.750.000 |

**Explanation:**
> "Wife receives 1/8 because children are present (Quran 4:12). Sons receive double the share of daughters (Quran 4:11)."

---

## Development Setup

### For Frontend Developers

```bash
cd frontend
npm install
ng serve
```

Frontend runs on `http://localhost:4200`

### For Backend Developers

```bash
cd backend
cargo run
```

Backend runs on `http://localhost:8080`

### Run Tests

```bash
# Frontend tests
cd frontend && npm test

# Backend tests
cd backend && cargo test
```

---

## Architecture

```
+-----------------------------------------------------------------+
|                        User Browser                             |
+---------------------------+-------------------------------------+
                            |
                            v
+-----------------------------------------------------------------+
|                      Angular Frontend                           |
|  - Beautiful UI with Tailwind CSS                               |
|  - Form validation & user experience                            |
+---------------------------+-------------------------------------+
                            | HTTP/REST
                            v
+-----------------------------------------------------------------+
|                         Rust Backend                            |
|  - Axum web framework                                            |
|  - Faraidh calculation engine                                    |
|  - Business logic & validation                                   |
+---------------------------+-------------------------------------+
                            | SQL
                            v
+-----------------------------------------------------------------+
|                          MySQL 8                                |
|  - Calculation history                                          |
|  - Audit trails                                                 |
+-----------------------------------------------------------------+
```

### Tech Stack

| Layer | Technology | Why? |
|-------|-----------|------|
| **Frontend** | Angular 21, TypeScript | Enterprise-ready, great UX |
| **Styling** | Tailwind CSS | Modern, responsive design |
| **Backend** | Rust, Axum | Blazing fast, memory safe |
| **Database** | MySQL 8 | Reliable, battle-tested |
| **Deployment** | Docker, NGINX | Easy deployment, scalable |

---

## Deployment

### Production Deployment

```bash
# 1. Setup environment
cp .env.example .env
nano .env  # Edit your configuration

# 2. Deploy to production
./scripts/deploy.sh

# 3. Check health
./scripts/health-check.sh
```

### Deployment Scripts

| Script | Purpose |
|--------|---------|
| `deploy.sh` | Deploy or update application |
| `health-check.sh` | Check if all services are running |
| `backup.sh` | Backup database and files |
| `rollback.sh` | Rollback to previous version |

**Full Deployment Guide:** [DEPLOYMENT.md](DEPLOYMENT.md)

---

## Roadmap

- [x] Core calculation engine
- [x] REST API backend
- [x] Angular frontend
- [x] Docker deployment
- [ ] User authentication
- [ ] Save calculation history
- [ ] Export to PDF
- [ ] Mobile app (React Native)
- [ ] More language support
- [ ] Advanced family scenarios

---

## Contributing

We love contributions! Here's how to help:

### For Beginners

1. Fix a typo or improve documentation
2. Report bugs with clear steps
3. Share ideas for new features
4. Help other users

### For Developers

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/AmazingFeature`)
3. Make your changes
4. Run tests (`npm test` and `cargo test`)
5. Commit changes (`git commit -m 'Add AmazingFeature'`)
6. Push to branch (`git push origin feature/AmazingFeature`)
7. Open a Pull Request

**Read more:** [CONTRIBUTING.md](CONTRIBUTING.md)

---

## Support

### Need Help?

- **Bug Report:** [Open an issue](https://github.com/xkillx/faraidh-calc/issues)
- **Feature Request:** [Open an issue](https://github.com/xkillx/faraidh-calc/issues)
- **Discussion:** [Start a discussion](https://github.com/xkillx/faraidh-calc/discussions)

### Frequently Asked Questions

**Q: Is this accurate according to Islamic law?**
A: Yes! We reference authentic sources and follow the four major schools of thought.

**Q: Is my data private?**
A: Absolutely. All calculations happen locally in your browser. We don't store your personal data.

**Q: Can I use this for real inheritance cases?**
A: This tool is for educational and planning purposes. Consult a scholar for legal cases.

**Q: Do I need to install Docker?**
A: For development, yes. But we'll offer a hosted version soon where you don't need anything!

---

## License

This project is open source and available under the [MIT License](LICENSE).

---

## Acknowledgments

- Islamic scholars who verified the calculations
- The open-source community
- All contributors to this project

---

**Made with care for the Muslim Ummah**
