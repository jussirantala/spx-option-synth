use clap::{Parser, Subcommand};
use spx_option_synth::{
    api::{AppState, router},
    config::Config,
    data::MarketData,
};
use std::{error::Error, fs, io, net::SocketAddr, path::PathBuf};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(version, about, subcommand_negates_reqs = true)]
struct Cli {
    /// Directory containing the market-data CSV files.
    #[arg(long, env = "SPX_SYNTH_DATA_DIR", required = true)]
    data_dir: Option<PathBuf>,
    /// Optional TOML file (uses ./config.toml if present by default).
    #[arg(long, env = "SPX_SYNTH_CONFIG")]
    config: Option<PathBuf>,
    /// HTTP listener address.
    #[arg(long, env = "SPX_SYNTH_BIND", default_value = "127.0.0.1:8080")]
    bind: SocketAddr,
    /// Tracing filter (e.g. info, or spx_option_synth=debug).
    #[arg(long, env = "SPX_SYNTH_LOG", default_value = "info")]
    log: String,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print the default configuration as TOML and exit.
    PrintConfig,
}

fn load_config(path: Option<PathBuf>) -> Result<Config, Box<dyn Error + Send + Sync>> {
    let explicit = path.is_some();
    let path = path.unwrap_or_else(|| PathBuf::from("config.toml"));
    match fs::read_to_string(&path) {
        Ok(text) => {
            let config: Config =
                toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            config
                .validate()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(config)
        }
        Err(e) if !explicit && e.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(format!("{}: {e}", path.display()).into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let cli = Cli::parse();
    if matches!(cli.command, Some(Command::PrintConfig)) {
        print!("{}", toml::to_string_pretty(&Config::default())?);
        return Ok(());
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_new(&cli.log)?)
        .try_init()?;
    let config = load_config(cli.config)?;
    let dir = cli
        .data_dir
        .ok_or("--data-dir or SPX_SYNTH_DATA_DIR is required")?;
    let data = MarketData::load(&dir, &config.data)?;
    let listener = tokio::net::TcpListener::bind(cli.bind).await?;
    tracing::info!(address = %listener.local_addr()?, "listening");
    axum::serve(listener, router(AppState::new(data, config))).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_is_used_and_cli_takes_precedence() {
        // Use the test process's environment rather than mutating process-global
        // variables while the Rust test harness may be running other threads.
        if std::env::var_os("SPX_SYNTH_TEST_CLI_CHILD").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tests::env_is_used_and_cli_takes_precedence",
                    "--nocapture",
                ])
                .env("SPX_SYNTH_TEST_CLI_CHILD", "1")
                .env("SPX_SYNTH_DATA_DIR", "env-data")
                .env("SPX_SYNTH_CONFIG", "env.toml")
                .env("SPX_SYNTH_BIND", "127.0.0.1:7070")
                .env("SPX_SYNTH_LOG", "debug")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
            return;
        }
        let env = Cli::try_parse_from(["spx-option-synth"]).unwrap();
        assert_eq!(env.data_dir, Some(PathBuf::from("env-data")));
        assert_eq!(env.config, Some(PathBuf::from("env.toml")));
        assert_eq!(env.bind.to_string(), "127.0.0.1:7070");
        assert_eq!(env.log, "debug");
        let cli = Cli::try_parse_from([
            "spx-option-synth",
            "--data-dir",
            "cli-data",
            "--config",
            "cli.toml",
            "--bind",
            "127.0.0.1:9090",
            "--log",
            "warn",
        ])
        .unwrap();
        assert_eq!(cli.data_dir, Some(PathBuf::from("cli-data")));
        assert_eq!(cli.config, Some(PathBuf::from("cli.toml")));
        assert_eq!(cli.bind.to_string(), "127.0.0.1:9090");
        assert_eq!(cli.log, "warn");
    }
}
