# Deployment

## Docker / Podman (recommended)

Pre-built images are available on [GitHub Container Registry](https://github.com/olivierlambert/calrs/pkgs/container/calrs) for `amd64` and `arm64`:

```bash
docker run -d --name calrs \
  -p 3000:3000 \
  -v calrs-data:/var/lib/calrs \
  -e CALRS_BASE_URL=https://cal.example.com \
  ghcr.io/olivierlambert/calrs:latest
```

> **Podman** works as a drop-in replacement — just use `podman` instead of `docker` in all commands. The Containerfile (Dockerfile) is compatible with both runtimes.

To pin to a specific version: `ghcr.io/olivierlambert/calrs:0.14.0`

The image uses a multi-stage build:

- **Builder:** `rust:slim-trixie` — compiles the release binary
- **Runtime:** `debian:trixie-slim` — minimal image with only `ca-certificates`
- Runs as unprivileged `calrs` user
- Data stored in `/var/lib/calrs`
- Templates bundled at `/opt/calrs/templates/`

To build from source instead: `docker build -t calrs .`

## Docker Compose / Podman Compose

```yaml
services:
  calrs:
    image: ghcr.io/olivierlambert/calrs:latest
    ports:
      - "3000:3000"
    volumes:
      - calrs-data:/var/lib/calrs
    environment:
      - CALRS_BASE_URL=https://cal.example.com
    restart: unless-stopped

volumes:
  calrs-data:
```

Works with both `docker compose` and `podman-compose`.

## RPM (RHEL / Fedora)

Community-maintained RPM packages are published on Copr by [@wallon-ines](https://github.com/wallon-ines) for Enterprise Linux 9 and 10:

```bash
# Enable the repo (RHEL 9/10, Rocky, AlmaLinux, ...)
sudo dnf copr enable missd/calrs
sudo dnf install calrs

# Start the service
sudo systemctl enable --now calrs
```

- Copr repository: <https://copr.fedorainfracloud.org/coprs/missd/calrs/>
- RPM spec source: <https://gitlab.famillewallon.com/rpm-packages/calrs>

These packages are not maintained by the calrs project itself; for issues with the package (versioning, dependencies, systemd unit), reach out via the Copr/GitLab links above.

## Binary + systemd

```bash
# Build from source
cargo build --release

# Install binary and templates
sudo cp target/release/calrs /usr/local/bin/
sudo cp -r templates /var/lib/calrs/templates

# Create a system user
sudo useradd -r -s /bin/false -m -d /var/lib/calrs calrs

# Install the service
sudo cp calrs.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now calrs
```

Edit `/etc/systemd/system/calrs.service` to set `CALRS_BASE_URL`.

### systemd service

The included `calrs.service` has security hardening:

- `NoNewPrivileges=true`
- `ProtectSystem=strict`
- `ProtectHome=true`
- `ReadWritePaths=/var/lib/calrs`
- `PrivateTmp=true`
- `ProtectKernelTunables=true`
- `ProtectControlGroups=true`
- `Restart=on-failure` with 5-second delay

## From source (development)

```bash
cargo build --release
calrs serve --port 3000
```

Then register at `http://localhost:3000` — the first user becomes admin.

## Reverse proxy

calrs listens on port 3000 by default. Put nginx or caddy in front for TLS.

### nginx example

```nginx
server {
    listen 443 ssl http2;
    server_name cal.example.com;

    ssl_certificate /etc/letsencrypt/live/cal.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/cal.example.com/privkey.pem;

    # Room for the 2 MB logo and avatar uploads (nginx's default is 1 MB).
    client_max_body_size 3m;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

### Caddy example

```
cal.example.com {
    reverse_proxy localhost:3000
}
```

## Environment variables

| Variable | Description | Default |
|---|---|---|
| `CALRS_DATA_DIR` | SQLite database directory | `/var/lib/calrs` (Docker/systemd) or XDG (dev) |
| `CALRS_BASE_URL` | Public URL (required for OIDC callbacks and email action links) | `http://localhost:3000` |
| `CALRS_ALLOW_PRIVATE_HOSTS` | Comma-separated hostnames or IP addresses allowed to resolve to private IPs for CalDAV/EWS (SSRF opt-out) | _(none)_ |
| `CALRS_TRUSTED_PROXIES` | Addresses and CIDR ranges whose `X-Forwarded-For` is believed for rate limiting, or `none` (see [Security](security.md#trusted-proxies)) | loopback, private, ULA and link-local ranges |
| `CALRS_EMBED_ORIGINS` | Sites that may frame the embedded booking pages (`?embed=1`): a comma or space separated list of origins (`https://example.org`), `none`, or `*` (ilia fork; see [Security](security.md#embedding)) | `*` (any site) |
| `CALRS_GEOIP_CITY_DB` | Path to a DB-IP "IP to City Lite" MaxMind DB file, for the location of a booking guest's IP shown to the host (ilia fork; see [Security](security.md)). Opened per lookup, so a replaced file is read without a restart; unset or unreadable means no location | _(none)_ |
| `CALRS_GEOIP_ASN_DB` | Path to a DB-IP "IP to ASN Lite" MaxMind DB file, for the network (AS number and organization) of a booking guest's IP (ilia fork) | _(none)_ |
| `CALRS_CLIENT_IP_DAYS` | Days a booking guest's raw IP address is kept before it is removed (1 to 3650; the location and network stay) (ilia fork) | `90` |
| `CALRS_BRAND_NAME` | The instance's own name in place of "calrs" where a visitor sees the product name: tab titles, the sign-in and registration subtitles, the email signature and "Sent by" line, and the issuer of new TOTP set-ups. Trimmed, 1-64 characters, no control characters; anything else is ignored (ilia fork) | _(unset: calrs)_ |
| `CALRS_SOURCE_URL` | Footer "Source code" link to the source of the running version (AGPL-3.0 §13). `https://` only; anything else is ignored (ilia fork) | _(none: no link)_ |
| `CALRS_MADE_BY_NAME`, `CALRS_MADE_BY_URL` | Footer credit "Made by <name> · based on source code". The name is 1-64 characters; the URL must be `https://` and is used only when a name is set (ilia fork) | _(unset: "based on calrs")_ |
| `CALRS_SYNC_MIN_AGE` | Minimum time in seconds between two background syncs of the same calendar source, e.g. `900` for every 15 minutes. Booking pages still refresh a host's calendars on demand once they are 5 minutes old. Capped at `86400` (one day). A failing source is retried at this interval too, so the email warning its owner (sent after three failures) comes later: after about 30 minutes at `900` | `0` (the stalest source every minute) |
| `RUST_LOG` | Log level filter | `calrs=info,tower_http=info` |
| `CALRS_SMS_*` | SMS gateway configuration, overriding the admin panel; see [SMS Notifications](./sms.md#environment-variables) | _(none)_ |

`CALRS_BASE_URL` and `CALRS_ALLOW_PRIVATE_HOSTS` can also be set without environment variables — from the admin panel (**System settings**) or the CLI (`calrs config general`). The stored value is persisted in the database; when the matching environment variable is set it takes precedence at runtime. The other variables (`CALRS_DATA_DIR`, `RUST_LOG`, and `CALRS_SECRET_KEY`) are bootstrap settings and remain environment-only. So are the ilia fork's deployment facts (`CALRS_EMBED_ORIGINS`, `CALRS_GEOIP_CITY_DB`, `CALRS_GEOIP_ASN_DB`, `CALRS_CLIENT_IP_DAYS`, `CALRS_BRAND_NAME`, `CALRS_SOURCE_URL`, `CALRS_MADE_BY_NAME`, `CALRS_MADE_BY_URL`): read once at startup, with no admin or CLI setting.

## Observability

calrs uses structured logging via the `tracing` crate. All log output goes to stderr, captured by systemd journal or Docker logs.

### Log levels

```bash
# Default (recommended)
RUST_LOG=calrs=info,tower_http=info

# Verbose (includes per-request details)
RUST_LOG=calrs=debug,tower_http=debug

# Errors only
RUST_LOG=calrs=error
```

### What's logged

| Category | Level | Events |
|----------|-------|--------|
| Auth | info/warn | Login success/failure, registration, logout, OIDC login |
| Bookings | info | Created, cancelled, approved, declined, reminder sent |
| CalDAV | info/error | Sync completed, write-back/delete failures, source added/removed |
| Admin | info/warn | Role changes, user toggle, config updates, impersonation |
| Email | debug/error | Delivery success/failure |
| HTTP | info | Every request (method, path, status, latency) |
| Database | info | Migrations applied on startup |

### Viewing logs

```bash
# systemd
journalctl -u calrs -f

# Docker
docker logs -f calrs
```

## Backup

The entire state is in a single SQLite file (`calrs.db`). To back up:

```bash
sqlite3 /var/lib/calrs/calrs.db ".backup /path/to/backup.db"
```

Or simply copy the file when the server is stopped.
