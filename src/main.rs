mod client;
mod commands;
mod config;
mod types;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wise", about = "Wise CLI — manage your Wise account")]
struct Cli {
    /// Use sandbox environment
    #[arg(long, global = true)]
    sandbox: bool,

    /// Profile ID (defaults to first business profile)
    #[arg(long, short, global = true)]
    profile: Option<u64>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Authenticate with Wise (stores token via secretspec)
    Login,

    /// Remove stored Wise credentials
    Logout,

    /// List profiles
    Profiles,

    /// List balances
    Balances {
        /// Filter by currency (e.g. EUR, USD)
        #[arg(short, long)]
        currency: Option<String>,
    },

    /// Get balance statement
    Statement {
        /// Balance ID
        balance_id: u64,

        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        from: String,

        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        to: String,

        /// Output format: json, csv, pdf, xlsx
        #[arg(short = 'F', long, default_value = "json")]
        format: String,

        /// Output file (required for pdf/xlsx)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Get exchange rate
    Rate {
        /// Source currency (e.g. EUR)
        source: String,
        /// Target currency (e.g. USD)
        target: String,
    },

    /// List recipients
    Recipients {
        /// Filter by currency
        #[arg(short, long)]
        currency: Option<String>,
    },

    /// Create a quote
    Quote {
        /// Source currency
        source: String,
        /// Target currency
        target: String,
        /// Amount
        amount: f64,
        /// Amount is in target currency
        #[arg(long)]
        target_amount: bool,
    },

    /// Create and fund a transfer
    Transfer {
        /// Quote ID
        quote_id: String,
        /// Recipient ID
        recipient_id: u64,
        /// Reference text for recipient's bank statement
        #[arg(short, long)]
        reference: Option<String>,
    },

    /// List recent transfers
    Transfers {
        /// Max results
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // login/logout don't need a token
    match &cli.command {
        Command::Login => return config::login(cli.sandbox),
        Command::Logout => return config::logout(cli.sandbox),
        _ => {}
    }

    let config = config::Config::load(cli.sandbox)?;
    let client = client::WiseClient::new(&config.token, cli.sandbox)?;

    let profile_id = match cli.profile {
        Some(id) => Some(id),
        None => match &cli.command {
            Command::Profiles => None,
            _ => Some(commands::resolve_profile(&client).await?),
        },
    };

    match cli.command {
        Command::Login | Command::Logout => unreachable!(),
        Command::Profiles => commands::profiles(&client).await?,
        Command::Balances { currency } => {
            commands::balances(&client, profile_id.unwrap(), currency).await?
        }
        Command::Statement {
            balance_id,
            from,
            to,
            format,
            output,
        } => {
            commands::statement(&client, profile_id.unwrap(), balance_id, &from, &to, &format, output)
                .await?
        }
        Command::Rate { source, target } => commands::rate(&client, &source, &target).await?,
        Command::Recipients { currency } => {
            commands::recipients(&client, profile_id.unwrap(), currency).await?
        }
        Command::Quote {
            source,
            target,
            amount,
            target_amount,
        } => {
            commands::quote(&client, profile_id.unwrap(), &source, &target, amount, target_amount).await?
        }
        Command::Transfer {
            quote_id,
            recipient_id,
            reference,
        } => commands::transfer(&client, profile_id.unwrap(), &quote_id, recipient_id, reference).await?,
        Command::Transfers { limit } => commands::transfers(&client, profile_id.unwrap(), limit).await?,
    }

    Ok(())
}
