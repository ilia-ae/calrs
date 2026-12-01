// Domain model structs kept for documentation/future typed queries,
// RawEvent.href for future delta sync.
#![allow(dead_code)]
// Complex tuple types from sqlx::query_as — will migrate to typed queries.
#![allow(clippy::type_complexity)]
// Slot computation functions have many parameters — will refactor into option structs.
#![allow(clippy::too_many_arguments)]

mod auth;
// ilia fork: the guest's client, for the host (src/booking_client/).
mod booking_client;
// ilia fork: where a booking came from (the widget, a link, a direct visit).
mod booking_source;
mod booking_time;
mod booking_window;
// ilia fork: the instance's own name in place of "calrs" (CALRS_BRAND_NAME).
mod brand;
// ilia fork: busy-only calendar storage.
mod busy_only;
mod caldav;
mod commands;
// ilia fork: secrets from systemd credentials (LoadCredentialEncrypted=).
mod credentials;
mod crypto;
mod db;
mod email;
mod ews;
mod google_meet;
mod horizon;
mod i18n;
// ilia fork: the system mailbox and guest mail through the system.
mod inbox;
mod mfa;
mod models;
mod net_guard;
mod oauth2_caldav;
mod providers;
mod resources;
mod rrule;
mod settings;
mod sms;
mod telegram;
#[cfg(test)]
mod test_support;
// ilia fork: TON payments (ilia-booking docs/ton.md).
mod ton;
mod trusted_proxies;
mod tzid;
mod utils;
mod web;
// ilia fork: passkeys and security keys (docs/passkeys-plan.md).
mod webauthn;
mod windows_zones;

use anyhow::Result;
use clap::{Parser, Subcommand};
use directories::ProjectDirs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "calrs", about = "Fast, self-hostable scheduling", version)]
struct Cli {
    /// Custom data directory
    #[arg(long, env = "CALRS_DATA_DIR", global = true)]
    data_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage CalDAV sources
    Source {
        #[command(subcommand)]
        command: commands::source::SourceCommands,
    },
    /// Pull latest events from CalDAV
    Sync {
        /// Full re-sync (ignore sync tokens)
        #[arg(long)]
        full: bool,
    },
    /// View your calendar
    Calendar {
        #[command(subcommand)]
        command: CalendarCommands,
    },
    /// Manage bookable event types
    EventType {
        #[command(subcommand)]
        command: commands::event_type::EventTypeCommands,
    },
    /// Manage bookings
    Booking {
        #[command(subcommand)]
        command: commands::booking::BookingCommands,
    },
    /// Manage users
    User {
        #[command(subcommand)]
        command: commands::user::UserCommands,
    },
    /// Probe and manage shared resource calendars (demo lab, meeting rooms, …)
    Resource {
        #[command(subcommand)]
        command: commands::resource::ResourceCommands,
    },
    /// Configure calrs settings (SMTP, auth, etc.)
    Config {
        #[command(subcommand)]
        command: commands::config::ConfigCommands,
    },
    /// Start the web booking server
    Serve {
        /// Port to listen on
        #[arg(long, default_value = "3000")]
        port: u16,
        /// Address to bind to (use 0.0.0.0 to listen on all interfaces)
        #[arg(long, default_value = "127.0.0.1")]
        host: std::net::IpAddr,
    },
    /// Bridge stdio to calrs serve's admin socket (SSH forced command)
    Mcp {
        /// Admin socket path
        #[arg(long)]
        socket: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum CalendarCommands {
    /// Show events
    Show {
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
}

fn get_data_dir(custom: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(dir) = custom {
        return Ok(dir);
    }
    let proj = ProjectDirs::from("", "", "calrs")
        .ok_or_else(|| anyhow::anyhow!("Could not determine data directory"))?;
    Ok(proj.data_dir().to_path_buf())
}

// ilia fork: `#[tokio::main]` became an explicit runtime, so systemd
// credentials become environment variables before any thread exists
// (`credentials::load_into_env`); the runtime is the one the macro built.
fn main() -> Result<()> {
    let credentials = credentials::load_into_env(credentials::NAMES);
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run(credentials))
}

async fn run(credentials: credentials::Report) -> Result<()> {
    let cli = Cli::parse();
    // The MCP pump starts before logging, the database and the key: it
    // touches none of them, and its stdout carries only the protocol.
    if let Commands::Mcp { socket } = &cli.command {
        return commands::mcp::run(socket.clone()).await;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "calrs=info,tower_http=info".into()),
        )
        .init();
    credentials.log();

    let data_dir = get_data_dir(cli.data_dir)?;
    let pool = db::connect(&data_dir).await?;
    db::migrate(&pool).await?;
    let secret_key = crypto::load_or_create_key(&data_dir)?;
    // ilia fork: reply tokens of guest mail (every command can send one),
    // and the bookings whose guest invites keep naming the host.
    inbox::init_key(&secret_key);
    inbox::organizer::load(&pool).await;
    db::migrate_passwords(&pool, &secret_key).await?;
    // Every command, not only `serve`: outbound calendar clients read the
    // private-host allowlist at connection time (#363), so `calrs sync` and
    // the probes need the DB-stored value too.
    settings::load_from_db(&pool).await;
    // Most commands can make calendar requests (sync, source, resource
    // probe, serve), so the proxy posture is logged for every one.
    net_guard::log_proxy_posture();

    match cli.command {
        Commands::Source { command } => commands::source::run(&pool, &secret_key, command).await?,
        Commands::Sync { full } => commands::sync::run(&pool, &secret_key, full).await?,
        Commands::Calendar { command } => match command {
            CalendarCommands::Show { from, to } => commands::calendar::run(&pool, from, to).await?,
        },
        Commands::EventType { command } => commands::event_type::run(&pool, command).await?,
        Commands::Booking { command } => {
            commands::booking::run(&pool, &secret_key, command).await?
        }
        Commands::User { command } => commands::user::run(&pool, &data_dir, command).await?,
        Commands::Resource { command } => commands::resource::run(command).await?,
        Commands::Config { command } => commands::config::run(&pool, &secret_key, command).await?,
        Commands::Mcp { .. } => unreachable!("dispatched before startup"),
        Commands::Serve { port, host } => {
            let private_hosts = caldav::private_host_allowlist();
            if !private_hosts.is_empty() {
                tracing::warn!(
                    allowed_hosts = ?private_hosts,
                    from_env = settings::allow_private_hosts_from_env(),
                    "private-host allowlist is set (env or DB): listed hostnames \
                     bypass the SSRF private-IP guard for CalDAV/EWS URLs"
                );
            }
            tracing::info!(
                trusted_proxies = %trusted_proxies::current().describe(),
                from_env = trusted_proxies::set_by_env(),
                "X-Forwarded-For is believed only from these peers"
            );
            // Spawn background reminder task
            let reminder_pool = pool.clone();
            let reminder_key = secret_key;
            tokio::spawn(web::run_reminder_loop(reminder_pool, reminder_key));

            let state = web::build_state(pool, data_dir, secret_key).await;
            // ilia fork: `CALRS_EMBED_ORIGINS`, `*` when unset (upstream).
            tracing::info!(
                frame_ancestors = %state.embed_origins.describe(),
                "embedded booking pages may be framed by these sites"
            );
            let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
            let telegram =
                telegram::spawn(state.pool.clone(), state.secret_key, stop_rx.clone()).await;
            let inbox = inbox::spawn(state.pool.clone(), state.secret_key, stop_rx.clone()).await;
            let agent = web::agent::spawn(state.clone(), stop_rx.clone());
            // ilia fork (`booking_client`): the guest's client IP is kept
            // `CALRS_CLIENT_IP_DAYS`, then removed by this hourly purge.
            tracing::info!(
                ip_days = booking_client::retention_days(),
                geoip = %booking_client::geoip::describe(),
                "booking client data: IP retention and GeoIP databases"
            );
            tokio::spawn(booking_client::purge_loop(
                state.pool.clone(),
                stop_rx.clone(),
            ));
            let ton = web::ton_pay::spawn(state.clone(), stop_rx);
            let router = web::router(state);
            let addr = std::net::SocketAddr::from((host, port));
            tracing::info!("calrs server listening on {}", addr);
            let listener = tokio::net::TcpListener::bind(addr).await?;

            // Graceful shutdown on SIGINT (Ctrl+C) or SIGTERM
            let shutdown = async move {
                let ctrl_c = tokio::signal::ctrl_c();
                let mut sigterm =
                    tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                        .expect("failed to install SIGTERM handler");

                tokio::select! {
                    _ = ctrl_c => {},
                    _ = sigterm.recv() => {},
                }

                tracing::info!("Shutdown signal received, stopping gracefully...");
                let _ = stop_tx.send(true);
            };

            // The TCP peer decides whether X-Forwarded-For is believed
            // (`client_ip_for_rate_limit`, `CALRS_TRUSTED_PROXIES`).
            axum::serve(
                listener,
                router.into_make_service_with_connect_info::<std::net::SocketAddr>(),
            )
            .with_graceful_shutdown(shutdown)
            .await?;
            // The agent and the TON watcher stop side by side.
            tokio::join!(
                agent.finish(std::time::Duration::from_secs(20)),
                ton.finish(std::time::Duration::from_secs(20)),
                inbox.finish(std::time::Duration::from_secs(20)),
            );
            // Last: the web server, the agent and the watcher may still have
            // queued notifications (a payment confirmed while stopping).
            telegram.finish(std::time::Duration::from_secs(10)).await;
            // Booking emails are sent in the background after the response;
            // let the ones still in flight finish before the runtime stops.
            web::drain_emails(std::time::Duration::from_secs(30)).await;
        }
    }

    Ok(())
}
