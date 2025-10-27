use anyhow::Result;
use bincode::deserialize;
use clap::Parser;
use log::{info, warn};
use solana_client::rpc_client::RpcClient;
use solana_config_program::{get_config_data, ConfigKeys};
use solana_sdk::{account::Account, commitment_config::CommitmentConfig, pubkey::Pubkey};

/// CLI tool to fetch and display Solana config program accounts
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// RPC URL to connect to
    #[arg(short, long, env = "RPC_URL", default_value = "https://api.mainnet-beta.solana.com")]
    rpc_url: String,

    /// Optional filter string - only show accounts where keys or data contain this string
    #[arg(short, long)]
    filter: Option<String>,

    #[arg(short, long)]
    config_program: Option<String>,
}

#[derive(Debug)]
struct ConfigAccountData {
    account_pubkey: Pubkey,
    keys: Vec<(Pubkey, bool)>,
    config_data: Option<String>,
}

impl ConfigAccountData {
    fn matches_filter(&self, filter: &str) -> bool {
        let filter_lower = filter.to_lowercase();

        // Check if any key contains the filter
        for (key, _) in &self.keys {
            if key.to_string().to_lowercase().contains(&filter_lower) {
                return true;
            }
        }

        // Check if config data contains the filter
        if let Some(data) = &self.config_data {
            if data.to_lowercase().contains(&filter_lower) {
                return true;
            }
        }

        false
    }
}

fn parse_config_account(pubkey: &Pubkey, account: &Account, solana_config_program: &Pubkey) -> Option<ConfigAccountData> {
    if account.owner != *solana_config_program {
        return None;
    }

    let key_list: ConfigKeys = match deserialize(&account.data) {
        Ok(keys) => keys,
        Err(e) => {
            warn!("Failed to deserialize ConfigKeys for {}: {}", pubkey, e);
            return None;
        }
    };

    let config_data = match get_config_data(&account.data) {
        Ok(data) => match deserialize::<String>(data) {
            Ok(s) => Some(s),
            Err(_) => None,
        },
        Err(_) => None,
    };

    Some(ConfigAccountData {
        account_pubkey: *pubkey,
        keys: key_list.keys,
        config_data,
    })
}

fn get_config_accounts(rpc_client: &RpcClient, solana_config_program: &Pubkey) -> Result<Vec<ConfigAccountData>> {
    info!("Getting config accounts");
    let accounts = rpc_client.get_program_accounts(solana_config_program)?;

    let mut config_accounts = Vec::new();
    if accounts.is_empty() {
        println!("No config accounts found");
    }

    for (pubkey, account) in accounts.iter() {
        if let Some(config_data) = parse_config_account(pubkey, account, solana_config_program) {
            config_accounts.push(config_data);
        }
    }

    Ok(config_accounts)
}

fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    info!("Connecting to RPC: {}", args.rpc_url);
    let client = RpcClient::new_with_commitment(args.rpc_url, CommitmentConfig::confirmed());

    let solana_config_program = if let Some(ref program_str) = args.config_program {
        program_str.parse::<Pubkey>()?
    } else {
        solana_config_program::id()
    };
    info!("Fetching config accounts {} from chain...", solana_config_program);
    let accounts = get_config_accounts(&client, &solana_config_program)?;

    info!("Found {} account(s)", accounts.len());

    // Apply filter if provided
    let filtered_accounts: Vec<_> = if let Some(ref filter_str) = args.filter {
        info!("Filtering accounts containing: '{}'", filter_str);
        accounts
            .into_iter()
            .filter(|account| account.matches_filter(filter_str))
            .collect()
    } else {
        accounts
    };

    // Display results
    println!("\n{} config account(s) found:", filtered_accounts.len());
    println!("{}", "=".repeat(80));

    for account in filtered_accounts.iter() {
        println!("\nAccount: {}", account.account_pubkey);
        println!("  Keys ({}):", account.keys.len());
        for (i, (key, signer)) in account.keys.iter().enumerate() {
            println!("    [{}] {} (signer: {})", i, key, signer);
        }
        if let Some(data) = &account.config_data {
            println!("  Config Data:");
            println!("    {}", data);
        }
        println!();
    }

    Ok(())
}
