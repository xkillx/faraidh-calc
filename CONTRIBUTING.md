# Contributing to FaraidhCalc

Thank you for your interest in contributing to FaraidhCalc! This document provides guidelines and instructions for contributing to the project.

---

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [How to Contribute](#how-to-contribute)
3. [Development Setup](#development-setup)
4. [Coding Standards](#coding-standards)
5. [Submitting Changes](#submitting-changes)
6. [Reporting Issues](#reporting-issues)

---

## Code of Conduct

Be respectful, inclusive, and collaborative. We welcome contributors from all backgrounds and experience levels.

---

## How to Contribute

### Ways to Contribute

- **Report bugs** - Help us find and fix issues
- **Suggest features** - Share your ideas for improvement
- **Write code** - Fix bugs or implement new features
- **Improve documentation** - Make the project clearer for others
- **Review pull requests** - Help review and test contributions
- **Help users** - Answer questions in issues and discussions

---

## Development Setup

### Prerequisites

- Docker and Docker Compose
- Node.js 18+ (for frontend development)
- Rust toolchain (for backend development)
- Git

### Clone and Setup

```bash
# Clone your fork
git clone https://github.com/xkillx/faraidh-calc.git
cd faraidh-calc

# Add upstream remote
git remote add upstream https://github.com/xkillx/faraidh-calc.git

# Start development environment
docker compose up -d
```

### Frontend Development

```bash
cd frontend
npm install
ng serve
```

### Backend Development

```bash
cd backend
cargo run
```

### Run Tests

```bash
# Frontend tests
cd frontend && npm test

# Backend tests
cd backend && cargo test
```

---

## Coding Standards

### General Guidelines

- Write clear, self-documenting code
- Follow existing code style and patterns
- Add comments for complex logic
- Keep functions small and focused
- Write meaningful commit messages

### Frontend (Angular/TypeScript)

- Use Angular best practices
- Follow the official [Angular style guide](https://angular.io/guide/styleguide)
- Use TypeScript strict mode
- Component names should be PascalCase
- Service names should end with `.service`
- Use RxJS operators correctly (avoid memory leaks)

### Backend (Rust)

- Follow Rust naming conventions
- Use `cargo clippy` for linting
- Use `cargo fmt` for formatting
- Prefer idiomatic Rust patterns
- Handle errors properly with `Result` types
- Write unit tests for new functions

### Git Commit Messages

Follow conventional commits format:

```
type(scope): description

[optional body]

[optional footer]
```

**Types:**
- `feat` - New feature
- `fix` - Bug fix
- `docs` - Documentation changes
- `style` - Code style changes (formatting)
- `refactor` - Code refactoring
- `test` - Adding or updating tests
- `chore` - Maintenance tasks

**Examples:**

```
feat(frontend): add calculation history display
fix(backend): correct fraction calculation for grandfather
docs: update deployment instructions
```

---

## Submitting Changes

### Workflow

1. **Fork the repository**
   - Click "Fork" on GitHub

2. **Create a branch**
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/your-bug-fix
   ```

3. **Make your changes**
   - Write code following the coding standards
   - Add tests for new functionality
   - Update documentation if needed

4. **Test your changes**
   ```bash
   # Run all tests
   npm test
   cargo test

   # Check formatting
   cargo fmt --check
   cargo clippy
   ```

5. **Commit your changes**
   ```bash
   git add .
   git commit -m "feat: add your feature description"
   ```

6. **Push to your fork**
   ```bash
   git push origin feature/your-feature-name
   ```

7. **Create Pull Request**
   - Go to GitHub and click "New Pull Request"
   - Provide a clear description of your changes
   - Link related issues

### Pull Request Guidelines

- **Title** should follow commit message format
- **Description** should explain:
  - What changes were made
  - Why these changes were needed
  - How to test the changes
- **Link** to any related issues
- Ensure all CI checks pass
- Respond to review feedback

---

## Reporting Issues

### Before Reporting

1. Search existing issues first
2. Check if the issue is already fixed in the latest version
3. Try to reproduce the issue in a clean environment

### Issue Report Template

```markdown
**Description**
A clear description of the issue

**Steps to Reproduce**
1. Step one
2. Step two
3. Step three

**Expected Behavior**
What should happen

**Actual Behavior**
What actually happens

**Environment**
- OS:
- Browser:
- Version:

**Screenshots**
If applicable, add screenshots

**Additional Context**
Any other relevant information
```

### Feature Requests

Use the same template but focus on:
- What problem it solves
- Why it's important
- Possible implementation ideas

---

## Development Tips

### Useful Git Commands

```bash
# Sync with upstream
git fetch upstream
git rebase upstream/main

# View commit history
git log --oneline --graph

# Stash changes
git stash save "work in progress"

# Interactive rebase
git rebase -i HEAD~3
```

### Docker Commands

```bash
# Rebuild containers
docker compose build

# View logs
docker compose logs -f

# Restart specific service
docker compose restart backend

# Clean up
docker compose down -v
docker system prune -a
```

---

## Getting Help

- **GitHub Issues:** https://github.com/xkillx/faraidh-calc/issues
- **GitHub Discussions:** https://github.com/xkillx/faraidh-calc/discussions

---

## Recognition

Contributors will be acknowledged in the project's contributors list. Thank you for making FaraidhCalc better!
