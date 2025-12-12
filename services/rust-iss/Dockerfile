# Multi-stage build для rust-iss

# Stage 1: Builder
FROM rust:bookworm as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Copy manifest files
COPY Cargo.toml ./

# Create dummy source to generate Cargo.lock
RUN mkdir -p src && \
    echo 'fn main() {}' > src/main.rs && \
    cargo build --release 2>&1 | grep -E "Compiling|Finished|error" || true

# Copy actual source tree
COPY src ./src

# Build for release (this will regenerate with real code)
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl && \
    rm -rf /var/lib/apt/lists/*

# Copy the binary from builder
COPY --from=builder /app/target/release/rust_iss /usr/local/bin/

# Set environment
ENV RUST_LOG=info

# Expose port
EXPOSE 3000

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=40s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

# Run the application
CMD ["rust_iss"]
