# Solana Config Print

Printing accounts stored by Solana config program.

Program:

```quote
Config1111111111111111111111111111111111111
```

See

* https://docs.rs/solana-config-program/latest/solana_config_program/
* https://github.com/solana-program/config

## Usage

```sh
cargo run
```

### Help

```
CLI tool to fetch and display Solana config program accounts

Usage: solana-config-print [OPTIONS]

Options:
-r, --rpc-url <RPC_URL>
RPC URL to connect to [env: RPC_URL=https://marinade.rpcpool.com/6eb35429-0614-46be-9c2b-565fef71891b] [default: https://api.mainnet-beta.solana.com]
-f, --filter <FILTER>
Optional filter string - only show accounts where keys or data contain this string
-c, --config-program <CONFIG_PROGRAM>

-h, --help
Print help
-V, --version
Print version
```
