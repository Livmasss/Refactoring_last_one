# Build stage
FROM golang:1.22-alpine AS builder
RUN apk add --no-cache git ca-certificates
WORKDIR /app
COPY go.mod ./
COPY main.go .
RUN go mod tidy && CGO_ENABLED=0 GOOS=linux go build -o csv_generator .

# Runtime stage
FROM debian:12-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates postgresql-client \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/csv-generator
COPY --from=builder /app/csv_generator .
VOLUME /data/csv

CMD ["./csv_generator"]
