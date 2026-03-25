# Build Stage
FROM rust:bookworm AS builder

WORKDIR /usr/src/tx-parser

# Copy the entire workspace
COPY . .

# Build the api-server binary
# Using --release for optimized production build
RUN cargo build --release -p api-server

# Runtime Stage
FROM debian:bookworm-slim

# Install OpenSSL and CA certificates (often needed for HTTPS/RPC requests and solana-client)
RUN apt-get update \
    && apt-get install -y libssl3 ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/tx-parser/target/release/api-server /usr/local/bin/api-server

# The API server runs on port 3000 by default
EXPOSE 3000

# Optionally set default environment variables
# ENV RPC_URL="https://api.mainnet-beta.solana.com"
# ENV RUST_LOG="info"

# Run the binary
CMD ["api-server"]
