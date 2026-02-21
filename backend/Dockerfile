# ========================================
# Stage 1: Build Environment
# ========================================
FROM rust:1.85-slim AS builder

# Set working directory
WORKDIR /build

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo manifests
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source code
COPY src ./src

# Build the application
RUN cargo build --release

# ========================================
# Stage 2: Runtime Environment
# ========================================
FROM debian:bookworm-slim AS runtime

# Install runtime dependencies only
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && update-ca-certificates

# Create non-root user
RUN useradd -m -u 1000 -s /bin/bash faraidh

# Set working directory
WORKDIR /app

# Copy binary from builder
COPY --from=builder /build/target/release/faraidh_api /app/faraidh-api

# Change ownership
RUN chown -R faraidh:faraidh /app

# Switch to non-root user
USER faraidh

# Expose port
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Set default environment variables
ENV RUST_LOG=info \
    RUST_BACKTRACE=1 \
    PORT=8080

# Run the application
CMD ["./faraidh-api"]
