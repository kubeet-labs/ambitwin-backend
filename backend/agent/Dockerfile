# Build context is the repo root (see docker-compose.yml / just/k8s.just) —
# agent reads the shared Cedar policy bundle at backend/auth-policy
# AND the role-weight ladder at backend/auth-contracts/roles.json (both
# siblings of backend/agent), resolved in app/cedar_authz.py relative
# to this file's own location. COPY paths and WORKDIR below preserve the
# repo's real nesting so that relative path resolution is identical to local
# dev.
FROM python:3.14.8-slim AS builder
WORKDIR /app/backend/agent
RUN pip install --no-cache-dir uv==0.11.32
# installs what uv.lock pins, so the image ships the versions CI tested and audited
COPY backend/agent/pyproject.toml backend/agent/uv.lock ./
RUN uv sync --locked --no-dev --no-cache

FROM python:3.14.8-slim AS production
# Patch base-image OS CVEs for the cd-registry Trivy scan. DL3005 (no apt upgrade) is intentionally waived here.
# hadolint ignore=DL3005
RUN apt-get update && apt-get upgrade -y && rm -rf /var/lib/apt/lists/*
WORKDIR /app/backend/agent
COPY --from=builder /app/backend/agent/.venv ./.venv
ENV PATH="/app/backend/agent/.venv/bin:$PATH"
COPY backend/libs/auth-policy /app/backend/libs/auth-policy
COPY backend/libs/auth-contracts /app/backend/libs/auth-contracts
COPY backend/agent/app ./app
COPY backend/agent/alembic ./alembic
COPY backend/agent/alembic.ini ./
EXPOSE 3000
USER 65532
CMD ["sh", "-c", "alembic upgrade head && uvicorn app.main:app --host 0.0.0.0 --port 3000"]
