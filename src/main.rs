use anyhow::{bail, Result};
use bincode::deserialize;
use clap::Parser;
use log::{info, warn};
use serde_json::Map;
use solana_client::rpc_client::RpcClient;
use solana_config_program::{get_config_data, ConfigKeys};
use solana_sdk::{account::Account, commitment_config::CommitmentConfig, pubkey::Pubkey};
use std::collections::HashMap;

/// CLI tool to fetch and filter Solana validator info from the config program
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// RPC URL to connect to
    #[arg(short, long, env = "RPC_URL")]
    rpc_url: String,

    /// Optional filter string - only show validators containing this string in name, url, details, or keybase
    #[arg(short, long)]
    filter: Option<String>,
}

#[derive(Debug, Clone)]
struct ValidatorInfo {
    name: Option<String>,
    url: Option<String>,
    details: Option<String>,
    keybase: Option<String>,
}

impl ValidatorInfo {
    fn contains(&self, search: &str) -> bool {
        let search_lower = search.to_lowercase();

        self.name.as_ref().map_or(false, |v| v.to_lowercase().contains(&search_lower))
            || self.url.as_ref().map_or(false, |v| v.to_lowercase().contains(&search_lower))
            || self.details.as_ref().map_or(false, |v| v.to_lowercase().contains(&search_lower))
            || self.keybase.as_ref().map_or(false, |v| v.to_lowercase().contains(&search_lower))
    }
}

fn extract_json_value(map: &Map<String, serde_json::Value>, key: String) -> Option<String> {
    map.get(&key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn parse_validator_info(
    pubkey: &Pubkey,
    account: &Account,
) -> Result<(Pubkey, ValidatorInfo)> {
    if account.owner != solana_config_program::id() {
        bail!("{} is not a validator info account", pubkey);
    }

    let key_list: ConfigKeys = deserialize(&account.data)?;

    if !key_list.keys.is_empty() && key_list.keys.contains(&(solana_sdk::config::program::id(), false)) {
        let (validator_pubkey, _) = key_list.keys[1];
        let validator_info_string: String = deserialize(get_config_data(&account.data)?)?;
        let validator_info: Map<_, _> = serde_json::from_str(&validator_info_string)?;

        Ok((
            validator_pubkey,
            ValidatorInfo {
                name: extract_json_value(&validator_info, "name".to_string()),
                url: extract_json_value(&validator_info, "website".to_string()),
                details: extract_json_value(&validator_info, "details".to_string()),
                keybase: extract_json_value(&validator_info, "keybaseUsername".to_string()),
            },
        ))
    } else {
        bail!("{} could not be parsed as a validator info account", pubkey);
    }
}

fn get_validators_info(
    rpc_client: &RpcClient,
) -> Result<HashMap<String, ValidatorInfo>> {
    info!("Getting validator info");
    let validator_info = rpc_client.get_program_accounts(&solana_config_program::id())?;

    let mut validator_info_map = HashMap::new();
    if validator_info.is_empty() {
        println!("No validator info accounts found");
    }

    for (validator_info_pubkey, validator_info_account) in validator_info.iter() {
        match parse_validator_info(validator_info_pubkey, validator_info_account) {
            Ok((validator_pubkey, validator_info)) => {
                validator_info_map.insert(validator_pubkey.to_string(), validator_info);
            }
            Err(err) => warn!("Couldn't parse validator info: {}", err),
        }
    }

    Ok(validator_info_map)
}

fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    info!("Connecting to RPC: {}", args.rpc_url);
    let client = RpcClient::new_with_commitment(args.rpc_url, CommitmentConfig::confirmed());

    info!("Fetching validator info from chain...");
    let validators = get_validators_info(&client)?;

    info!("Found {} validator(s)", validators.len());

    // Apply filter if provided
    let filtered_validators: HashMap<_, _> = if let Some(ref filter_str) = args.filter {
        info!("Filtering validators containing: '{}'", filter_str);
        validators
            .into_iter()
            .filter(|(_, info)| info.contains(filter_str))
            .collect()
    } else {
        validators
    };

    // Display results
    println!("\n{} validator(s) found:", filtered_validators.len());
    println!("{}", "=".repeat(80));

    for (pubkey, info) in filtered_validators.iter() {
        println!("\nValidator: {}", pubkey);
        if let Some(name) = &info.name {
            println!("  Name:    {}", name);
        }
        if let Some(url) = &info.url {
            println!("  URL:     {}", url);
        }
        if let Some(keybase) = &info.keybase {
            println!("  Keybase: {}", keybase);
        }
        if let Some(details) = &info.details {
            println!("  Details: {}", details);
        }
    }

    Ok(())
}
