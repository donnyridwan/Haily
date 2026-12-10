use std::io::IsTerminal;
use std::process::ExitCode;

use haily::clock::Clock;
use haily::config::Config;
use haily::{AppState, db};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".into());
    match command.as_str() {
        "serve" => serve().await,
        "healthcheck" => healthcheck().await,
        "version" | "--version" | "-V" => {
            println!("haily {}", haily::VERSION);
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {other}\nusage: haily [serve|healthcheck|version]");
            ExitCode::from(2)
        }
    }
}

async fn serve() -> ExitCode {
    tracing_subscriber::fmt()
        .with_ansi(std::io::stdout().is_terminal())
        .with_env_filter(
            EnvFilter::try_from_env("HAILY_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::from(2);
        }
    };

    let pool = match db::connect(&config.db_path()).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!(error = %e, path = %config.db_path().display(), "cannot open database");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = db::migrate_with_backup(&pool, &db::MIGRATOR, &config.backups_dir()).await {
        tracing::error!(error = %e, "database migration failed");
        return ExitCode::FAILURE;
    }

    let listener = match tokio::net::TcpListener::bind(config.addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!(error = %e, addr = %config.addr, "cannot listen");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(version = haily::VERSION, addr = %config.addr, data = %config.data_dir.display(), "HAILY started");

    let state = AppState::new(pool.clone(), config.data_dir.clone(), Clock::system());
    haily::tasks::spawn(state.clone());
    let app = haily::app(state);
    let result = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await;
    pool.close().await;
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "server error");
            ExitCode::FAILURE
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

/// `haily healthcheck`: used by the Docker HEALTHCHECK (the runtime image has no curl).
async fn healthcheck() -> ExitCode {
    let port = Config::from_env()
        .map(|c| c.addr.port())
        .unwrap_or(haily::config::DEFAULT_PORT);
    let check = async {
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await?;
        stream
            .write_all(
                b"GET /api/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await?;
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await?;
        Ok::<_, std::io::Error>(buf.starts_with(b"HTTP/1.1 200"))
    };
    match tokio::time::timeout(std::time::Duration::from_secs(3), check).await {
        Ok(Ok(true)) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
