mod api;
mod cache;
mod config;
mod tray;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wkbp", about = "WaniKani + BunPro review tracker")]
struct WKBPCLI {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Print review counts and exit (default)
    Fetch,
    /// Run as a background tray app (macOS only)
    Tray,
}

async fn run_cli(config: &config::Config) -> Result<()> {
    let client = reqwest::Client::builder()
        .cookie_store(true)
        // We don't want any redirects so that we can intercept 302 FOUND responses
        .redirect(reqwest::redirect::Policy::none())
        .build()?;

    let bunpro_token = match cache::load_token() {
        Some(cached) => {
            println!("Using cached token");
            cached
        }
        None => {
            println!("No cache found, logging in...");
            let fresh = api::bunpro::get_bunpro_token(
                &client,
                &config.bunpro_email,
                &config.bunpro_password,
            )
            .await?;
            cache::save_token(&fresh, 4 * 3600); // cache for 4 hours
            fresh
        }
    };

    let (bp, wk) = tokio::join!(
        api::bunpro::get_bunpro_reviews(bunpro_token),
        api::wanikani::get_wanikani_reviews(&config.wanikani_api_key)
    );

    let wk_data = wk.unwrap_or_default();
    let bp_data = bp.unwrap_or_default();

    println!(
        "漢: {} | 文: {}",
        wk_data.total_count,
        bp_data.total_due_grammar + bp_data.total_due_vocab
    );

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = WKBPCLI::parse();
    let config = config::load_toml_config()?;

    match cli.command.unwrap_or(Command::Fetch) {
        Command::Fetch => run_cli(&config).await?,
        Command::Tray => tray::run_tray(config),
    }

    Ok(())
}
