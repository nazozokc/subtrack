# Quick start

subtrack runs through `npx`. There is no global installation step.

## Requirements

- Node.js 22.5 or newer (for `npx` and `node:sqlite`)
- A terminal; no accounts, servers, or daemon required

## Run the CLI

```bash
npx @subtrack-org/subtrack --help
npx @subtrack-org/subtrack add
npx @subtrack-org/subtrack list
npx @subtrack-org/subtrack summary
```

`npx` downloads the package on first use and caches it locally. To pin a version, use
`npx @subtrack-org/subtrack@13 ...`.

Every command can be run non-interactively with flags:

```bash
npx @subtrack-org/subtrack add \
  --name Netflix \
  --price 14.99 \
  --currency USD \
  --cycle monthly \
  --status active
```

## Where data lives

By default, the encrypted SQLite database and config files are stored in `~/.config/subtrack`.
Override the directory with `SUBSC_CLI_DB_DIR`, or set `SUBSC_CLI_DB_PASSPHRASE` to derive the
encryption key from a passphrase instead of a `.key` file. See [configuration](./configuration)
and [data & backups](./data).

## Next steps

- [Usage guides](./guides) — common workflows
- [Command reference](./commands) — all commands and flags
- [MCP server](./mcp) — connect an AI assistant
