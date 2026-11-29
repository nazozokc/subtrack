<p align="center">
  <img src="images/subtrack-cli-logo.jpg" alt="subtrack" width="400"/>
</p>

<div align="center">
<h1>subtrack</h1>
</div>

[![Socket Badge](https://badge.socket.dev/npm/package/subtrack)](https://socket.dev/npm/package/subtrack)

<p align="center">
  <img src="images/subtrack-demo.png" alt="subtrack demo" width="700"/>
</p>

A CLI tool to manage your subscription services from the terminal.

**subtrack** lets you add, list, filter, and delete subscriptions with an interactive CLI. Data is stored locally in SQLite.

Read the full documentation at [nazozokc.github.io/subtrack](https://nazozokc.github.io/subtrack/), including the [quick start](https://nazozokc.github.io/subtrack/quick-start), [command reference](https://nazozokc.github.io/subtrack/commands), and [configuration guide](https://nazozokc.github.io/subtrack/configuration).

> [!TIP]
> This tool is a completely standalone CLI tool and is not affiliated with, bundled with, or part of any other software.

## Features

- **List** all subscriptions in a formatted table — auto-width, Unicode box-drawing, currency-grouped
- **Currency conversion** via `list --currency <CUR>` — automatically fetches live exchange rates
- **Add** subscriptions interactively, or fully non-interactive via flags
- **Delete** multiple subscriptions at once with a checkbox selector
- **Filter by tags** — AND-based filtering with multiple tags
- **Tag autocomplete hints** — shows existing tags during input
- **Payment totals** — see how much you pay per month, year, or any cycle with `npx @subtrack-org/subtrack payment`
- **Cycle-aware calculation** — automatically converts weekly, quarterly, yearly etc. to any period
- **37 currencies** supported: AED, ARS, AUD, BRL, CAD, CHF, CLP, CNY, COP, CZK, DKK, EGP, EUR, GBP, HKD, HUF, IDR, ILS, INR, JPY, KRW, MXN, MYR, NGN, NOK, NZD, PHP, PLN, SAR, SEK, SGD, THB, TRY, TWD, USD, VND, ZAR
- **6 billing cycles**: weekly, bi-weekly, monthly, quarterly, semi-annual, yearly
- **Status tracking** — active, paused, cancelled with color-coded display
- **Upcoming bills** — see what's due soon with `npx @subtrack-org/subtrack upcoming`
- **Analytics** — detailed spending breakdown with `npx @subtrack-org/subtrack analytics`
- **Configuration** — customize default currency, monthly budget via `npx @subtrack-org/subtrack config`
- **Budget tracking** — compare spending against monthly/yearly/named budgets with `npx @subtrack-org/subtrack budget` (overrun detection for scripts via `--check`)
- **Duplicate detection** — find and merge duplicate subscriptions with `npx @subtrack-org/subtrack dedupe`
- **Guided cancellation** — cancel subscriptions with a checklist via `npx @subtrack-org/subtrack cancel`
- **Subscription lifecycle** — pause, resume, and renew subscriptions while preserving price history
- **Renewal review** — review upcoming bills, contract expirations, and trials with `npx @subtrack-org/subtrack review`
- **Reusable templates** — create subscriptions from saved templates with `npx @subtrack-org/subtrack template`
- **Contract & vendor tracking** — contract dates, vendor URLs, plan tiers, discounts, and auto-renewal flags
- **Audit and integrity tools** — inspect changes with `npx @subtrack-org/subtrack changes` and validate data with `npx @subtrack-org/subtrack check`
- **Yearly report** — spending overview, monthly chart, price changes, and budget comparison via `npx @subtrack-org/subtrack report`
- **Interactive menu** — run bare `subtrack` for a guided, non-flag interface
- **MCP server** — expose 20 tools to AI assistants via `npx @subtrack-org/subtrack mcp`
- **Script friendly** — clean output when piped, `-j, --json` everywhere, exit codes for CI
- **SQLite** storage — portable, zero-config, lives in `~/.config/subtrack/subtrack.db`
- **Input validation** — name length, price bounds, tag limits

## Quick start

Run the CLI with `npx` — no installation required (Node.js 22.5+):

```bash
npx @subtrack-org/subtrack --help
npx @subtrack-org/subtrack add
npx @subtrack-org/subtrack list
```

## Usage

Run `npx @subtrack-org/subtrack --help` for the complete, version-specific command and option list. The examples below cover the most common workflows and use `subtrack` as a shorthand for the npx command.

```bash
# List all subscriptions (grouped by currency)
npx @subtrack-org/subtrack list

# List with currency conversion
npx @subtrack-org/subtrack list --currency JPY

# Add a subscription (interactive)
npx @subtrack-org/subtrack add

# Add a subscription non-interactively
npx @subtrack-org/subtrack add --name Spotify --price 980 --currency JPY --cycle monthly --tags music

# Delete subscriptions (interactive checkbox)
npx @subtrack-org/subtrack delete

# Filter subscriptions by tags (AND)
npx @subtrack-org/subtrack tags music video

# Edit a subscription (interactive)
npx @subtrack-org/subtrack edit

# Edit a subscription by ID
npx @subtrack-org/subtrack edit 1 --name "New Name" --price 1200

# Show monthly payment total
npx @subtrack-org/subtrack payment

# Show yearly payment total (converts all cycles automatically)
npx @subtrack-org/subtrack payment yearly

# Show monthly payment in a specific currency
npx @subtrack-org/subtrack payment monthly --currency JPY

# Export all subscriptions as JSON
npx @subtrack-org/subtrack export json

# Import subscriptions from CSV
npx @subtrack-org/subtrack import subscriptions.csv

# Show subscription summary
npx @subtrack-org/subtrack summary

# Backup database
npx @subtrack-org/subtrack backup

# Restore from backup
npx @subtrack-org/subtrack restore

# Show upcoming bills (next 7 days)
npx @subtrack-org/subtrack upcoming

# Show subscription analytics
npx @subtrack-org/subtrack analytics

# View or change configuration
npx @subtrack-org/subtrack config list
npx @subtrack-org/subtrack config set defaultCurrency JPY

# Track LLM API usage (note: kebab-case flags)
npx @subtrack-org/subtrack usage add --provider openai --model gpt-4o --input-tokens 1000 --output-tokens 500

# Review upcoming bills, contracts, and trials
npx @subtrack-org/subtrack review

# Pause, resume, or renew a subscription
npx @subtrack-org/subtrack pause 1 --force
npx @subtrack-org/subtrack resume 1 --force
npx @subtrack-org/subtrack renew 1 --price 1200

# Show annual spending and audit changes
npx @subtrack-org/subtrack yearly --year 2026
npx @subtrack-org/subtrack changes --from 2026-01-01

# Check data integrity
npx @subtrack-org/subtrack check --strict

# Create and use a reusable template
npx @subtrack-org/subtrack template add spotify --price 980 --currency JPY --cycle monthly
npx @subtrack-org/subtrack template use spotify
```

## npx usage
```bash
# List all subscriptions (grouped by currency)
npx @subtrack-org/subtrack list

# List with currency conversion
npx @subtrack-org/subtrack list --currency JPY

# Add a subscription (interactive)
npx @subtrack-org/subtrack add

# Add a subscription non-interactively
npx @subtrack-org/subtrack add --name Spotify --price 980 --currency JPY --cycle monthly --tags music

# Delete subscriptions (interactive checkbox)
npx @subtrack-org/subtrack delete

# Filter subscriptions by tags (AND)
npx @subtrack-org/subtrack tags music video

# Edit a subscription
npx @subtrack-org/subtrack edit 1 --name "New Name"

# Show monthly payment total
npx @subtrack-org/subtrack payment

# Show yearly payment total
npx @subtrack-org/subtrack payment yearly

# Export subscriptions as JSON
npx @subtrack-org/subtrack export json

# Import subscriptions from CSV
npx @subtrack-org/subtrack import subscriptions.csv

# Show summary statistics
npx @subtrack-org/subtrack summary

# Backup database
npx @subtrack-org/subtrack backup

# Restore from backup
npx @subtrack-org/subtrack restore

# Track LLM API usage
npx @subtrack-org/subtrack usage add --provider openai --model gpt-4o
```

### Command index

<details>
<summary><strong>All 50 commands</strong></summary>

| Group | Commands |
| ----- | -------- |
| Core CRUD | `list`, `add`, `edit`, `delete`, `clone`, `search` |
| Lifecycle | `pause`, `resume`, `renew`, `cancel`, `archive`, `unarchive`, `review` |
| Totals & reports | `payment`, `summary`, `analytics`, `yearly`, `report`, `budget`, `upcoming`, `compare`, `forecast`, `timeline`, `calendar`, `optimize`, `history` |
| Organization | `tags`, `tag list\|rename\|delete\|prune\|merge`, `template list\|add\|edit\|delete\|use`, `profile save\|switch\|list\|show\|delete`, `bulk status\|delete\|tag` |
| Data in/out | `export csv\|json\|md\|excel\|ics`, `import <file>`, `backup`, `restore` |
| LLM API usage | `usage add\|list\|edit\|delete\|import\|refresh\|total` |
| Maintenance | `check`, `changes`, `dedupe`, `stats`, `currency`, `maintenance`, `cleanup`, `audit list\|prune` |
| Notifications | `notify`, `trial add\|list\|expiring\|delete` |
| Suggestions | `suggest list\|view\|add\|dismiss`, `receipt <file>` |
| AI integration | `mcp` |

Run `subtrack` with no arguments to open the interactive menu.

</details>

### Commands

#### `list`

Lists all subscriptions in a formatted table. Subscriptions are grouped by
currency by default. Each group shows a subtotal row.

| Option                | Description                                                   |
| --------------------- | ------------------------------------------------------------- |
| `-c, --currency <C>`  | Convert all prices to the given currency using live exchange rates |
| `--sort <field>`      | Sort by field: `name`, `price`, `currency`, `cycle`, `status`, `id` |
| `-d, --desc`          | Sort descending                                               |
| `-a, --api`           | Include LLM API usage cost for the current month              |
| `-n, --notes`         | Show notes column                                             |
| `-m, --method`        | Show payment method column                                    |
| `--contract`          | Show contract dates column                                    |
| `--vendor`            | Show vendor column                                            |
| `--status <status>`   | Filter by status: `active`, `paused`, `cancelled`, `archived` |
| `--min-price <n>`     | Filter by minimum price                                       |
| `--max-price <n>`     | Filter by maximum price                                       |
| `--tags <tags>`       | Filter by comma-separated tags (AND logic)                     |
| `--limit <n>`         | Max number of items to show                                   |
| `--offset <n>`        | Number of items to skip                                       |
| `--include-archived`  | Include archived subscriptions                                |
| `-j, --json`          | Output as JSON                                                |

When `--currency` is used, all prices are converted to the target currency
(fetched from [open.er-api.com](https://open.er-api.com)) and displayed as a
single group with a total.

#### `add`

Adds a new subscription. Without flags, prompts for all fields interactively.

| Option                | Description                          |
| --------------------- | ------------------------------------ |
| `--name <name>`       | Subscription name                    |
| `--price <price>`     | Payment amount (major currency unit) |
| `--currency <currency>` | Currency code (e.g. JPY, USD)      |
| `--cycle <cycle>`      | Billing cycle (e.g. monthly, yearly) |
| `--tags <tags>`       | Comma-separated tags                 |
| `--billingDay <day>`  | Billing day of month (1-31)          |
| `--status <status>`   | Status: active, paused, cancelled    |

All flags are optional. Providing all flags skips prompts entirely (useful for
scripts). Partial flags still prompt for missing fields.

#### `delete [ids...]`

Shows an interactive checkbox list of all subscriptions. Select one or more
to delete. Confirmation is required before deletion.

Subscription IDs can also be passed directly for non-interactive deletion.

```bash
npx @subtrack-org/subtrack delete
npx @subtrack-org/subtrack delete 3
npx @subtrack-org/subtrack delete 2 5 7
```

#### `edit [id]`

Edits an existing subscription. If no ID is given, an interactive selector
shows all subscriptions to pick from.

| Option                  | Description                          |
| ----------------------- | ------------------------------------ |
| `--name <name>`         | New subscription name                |
| `--price <price>`       | New payment amount (major currency unit) |
| `--currency <currency>` | New currency code (e.g. JPY, USD)    |
| `--cycle <cycle>`       | New billing cycle                    |
| `--status <status>`     | New status: active, paused, cancelled |
| `--billingDay <day>`    | New billing day of month (1-31)      |
| `--tags <tags>`         | New comma-separated tags             |
| `--paymentMethod <m>`   | New payment method                   |
| `--vendorName <name>`   | New vendor name                      |
| `--vendorUrl <url>`     | New vendor URL                       |
| `--planTier <tier>`     | New plan tier                        |
| `--discountAmount <n>`  | New discount amount                  |
| `--discountType <type>` | New discount type: `percentage` or `fixed` |
| `--contractStart <date>`| New contract start date (`YYYY-MM-DD`) |
| `--contractEnd <date>`  | New contract end date (`YYYY-MM-DD`) |
| `--autoRenewal <bool>`  | Auto renew: `true` or `false`        |

Without flags, prompts for which fields to change. With flags, only the
specified fields are updated (non-interactive).

```bash
# Interactive: pick subscription, then pick fields to edit
npx @subtrack-org/subtrack edit

# Non-interactive: update name and price by ID
npx @subtrack-org/subtrack edit 1 --name "Netflix" --price 1490
```

#### `payment [period]`

Calculates and displays how much you pay over a given billing period. All
subscriptions are converted to the target period automatically based on their
billing cycle.

| Option              | Description                                       |
| ------------------- | ------------------------------------------------- |
| `-c, --currency <C>` | Convert all prices to the given currency using live exchange rates |
| `-a, --api`         | Include LLM API usage costs in the total          |
| `-m, --method`      | Group by payment method                           |
| `-j, --json`        | Output as JSON                                    |

When `--currency` is used, the total is displayed as a single amount in the
target currency. Without it, totals are grouped by currency.

```bash
# Monthly total (default)
npx @subtrack-org/subtrack payment

# Yearly total
npx @subtrack-org/subtrack payment yearly

# Weekly total in JPY
npx @subtrack-org/subtrack payment weekly --currency JPY
```

When exchange rates cannot be fetched (e.g. offline), the command falls back to
per-currency display without conversion.

#### `tags <taglist...>`

Filters and displays subscriptions that have **all** specified tags (AND logic).

```bash
# Subscriptions tagged with both "music" and "video"
npx @subtrack-org/subtrack tags music video
```

#### `tag list|rename|delete|prune|merge`

Manages tags stored in the database.

| Subcommand | Description                                      |
| ---------- | ------------------------------------------------ |
| `list`     | List all tags with usage count                   |
| `rename`   | Rename a tag (merges if new name already exists) |
| `delete`   | Delete a tag and its associations                |
| `prune`    | Remove orphaned tags (no associated subscriptions)|
| `merge`    | Merge a source tag into a target tag            |

```bash
# List all tags
npx @subtrack-org/subtrack tag list

# Rename a tag
npx @subtrack-org/subtrack tag rename old-name new-name

# Delete a tag
npx @subtrack-org/subtrack tag delete unused-tag

# Prune orphaned tags
npx @subtrack-org/subtrack tag prune

# Merge one tag into another
npx @subtrack-org/subtrack tag merge old-name new-name
```

#### `export <format>`

Exports subscriptions in the specified format.

| Option               | Description                                       |
| -------------------- | ------------------------------------------------- |
| `-c, --currency <C>` | Convert all prices to target currency             |
| `--tags <tags>`      | Filter by comma-separated tags                    |
| `--status <status>`  | Filter by status (comma-separated)                |
| `-o, --output <file>` | Write to file instead of stdout                  |

Supported formats: `csv`, `json`, `md`, `excel`, `ics`.

```bash
# Export as CSV
npx @subtrack-org/subtrack export csv

# Export as JSON with currency conversion
npx @subtrack-org/subtrack export json --currency JPY

# Export as Markdown filtered by tag
npx @subtrack-org/subtrack export md --tags video

# Export as Excel / iCalendar
npx @subtrack-org/subtrack export excel
npx @subtrack-org/subtrack export ics

# Export to file
npx @subtrack-org/subtrack export csv --output subscriptions.csv
```

#### `import <file>`

Imports subscriptions from a CSV file. The CSV must have the header:
`name,cycle,tags,price,currency`.

| Option          | Description                                        |
| --------------- | -------------------------------------------------- |
| `--dry-run`     | Validate the CSV without importing                 |
| `--deduplicate` | Skip or update existing subscriptions with the same name |

```bash
# Import from CSV
npx @subtrack-org/subtrack import subscriptions.csv

# Dry-run (validate only)
npx @subtrack-org/subtrack import subscriptions.csv --dry-run
```

Tags in the CSV are separated by semicolons (`;`) within the tags column.

#### `summary`

Shows summary statistics: total count, most expensive subscription, monthly
total by currency, and monthly total by tag.

```bash
npx @subtrack-org/subtrack summary
```

#### `backup [destination]`

Creates a compressed (gzip) backup of the database. Optionally encrypts it
using the database encryption key.

| Option              | Description                                                   |
| ------------------- | ------------------------------------------------------------- |
| `-e, --encrypt`     | Encrypt the backup with your database encryption key          |

Destination defaults to `~/.config/subtrack/backups/`.

```bash
# Backup to default directory
npx @subtrack-org/subtrack backup

# Backup to a specific directory
npx @subtrack-org/subtrack backup /path/to/backups

# Create an encrypted backup
npx @subtrack-org/subtrack backup --encrypt
```

#### `restore [file]`

Restores the database from a backup file. Current data is automatically
backed up before restoration.

| Option            | Description                                        |
| ----------------- | -------------------------------------------------- |
| `-f, --force`     | Skip confirmation and integrity check warnings     |
| `--dir <dir>`     | Directory to scan for backup files (interactive)   |

```bash
# Restore from a specific backup file
npx @subtrack-org/subtrack restore /path/to/backup.db.gz

# Interactive restore (choose from available backups)
npx @subtrack-org/subtrack restore

# Force restore (skip confirmation)
npx @subtrack-org/subtrack restore backup.db.gz --force
```

#### `upcoming [days]`

Shows subscriptions with upcoming bills within the specified number of days.
Filters out cancelled subscriptions.

| Option              | Description                                       |
| ------------------- | ------------------------------------------------- |
| `-c, --currency <C>` | Convert all prices to target currency             |
| `-j, --json`        | Output as JSON                                    |

```bash
# Show bills due in the next 7 days (default)
npx @subtrack-org/subtrack upcoming

# Show bills due in the next 30 days
npx @subtrack-org/subtrack upcoming 30
```

#### `analytics`

Shows detailed subscription analytics: status breakdown, monthly spending by
currency, budget comparison (if configured), and monthly spending by tag.

| Option | Description |
| ------ | ----------- |
| `-c, --currency <C>` | Convert all prices to target currency |
| `--period <monthly\|yearly>` | Comparison period (default: `monthly`) |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack analytics
npx @subtrack-org/subtrack analytics --period yearly --currency JPY
```

#### `config list|get|set|reset`

Manages subtrack configuration stored in `~/.config/subtrack/config.json`.

| Subcommand | Description                                      |
| ---------- | ------------------------------------------------ |
| `list`     | List all configuration values                    |
| `get`      | Get a specific configuration value               |
| `set`      | Set a configuration value                        |
| `reset`    | Reset configuration to defaults                  |

Available config keys include: `defaultCurrency`, `monthlyBudget`,
`yearlyBudget`, `budgets`, `theme`, `table*` color keys, `dateFormat`,
`listShowNotes`, `listShowMethod`, `notifyDays`, `notifyChannels`,
`slackWebhook`, `webhookUrl`, `profiles`, `activeProfile`, `templates`.
See the [configuration guide](https://nazozokc.github.io/subtrack/configuration)
for the full table.

```bash
# List all config
npx @subtrack-org/subtrack config list

# Get a specific value
npx @subtrack-org/subtrack config get defaultCurrency

# Set default currency to JPY
npx @subtrack-org/subtrack config set defaultCurrency JPY

# Set monthly budget (in major currency units: dollars for USD, yen for JPY, etc.)
npx @subtrack-org/subtrack config set monthlyBudget 50000

# Reset to defaults
npx @subtrack-org/subtrack config reset
```

#### `usage add|list|edit|delete|import|refresh|total`

Tracks LLM API usage costs. Costs are supplied with `--cost` (USD); no pricing data is fetched automatically.

> **Note:** `usage` subcommands use kebab-case flags — `--input-tokens` /
> `--output-tokens`, not `--inputTokens`.

| Subcommand | Description                                                              |
| ---------- | ------------------------------------------------------------------------ |
| `add`      | Add an LLM API usage entry                                               |
| `list`     | List usage entries (filterable by provider/date)                         |
| `edit`     | Update fields of an existing entry                                       |
| `delete`   | Delete usage entries (interactive or by ID)                              |
| `import`   | Import LLM API usage from JSONL/JSON response log files                  |
| `refresh`  | Check known local sources (no entries imported in the current implementation) |
| `total`    | Show aggregated costs for a period                                       |

```bash
# Add a usage entry (--cost is required outside interactive mode)
npx @subtrack-org/subtrack usage add --provider openai --model gpt-4o --input-tokens 1000 --output-tokens 500 --cost 0.15

# Add with a different model and cost
npx @subtrack-org/subtrack usage add --provider openai --model custom-model --input-tokens 1000 --output-tokens 500 --cost 0.50

# List recent usage
npx @subtrack-org/subtrack usage list

# List usage filtered by provider and date range
npx @subtrack-org/subtrack usage list --provider anthropic --from 2026-01-01 --to 2026-06-22

# Update an entry
npx @subtrack-org/subtrack usage edit 42 --cost 0.75

# Delete a specific usage entry
npx @subtrack-org/subtrack usage delete 42

# Interactive delete
npx @subtrack-org/subtrack usage delete

# Refresh — auto-scan known sources and import usage data for current month
npx @subtrack-org/subtrack usage refresh

# Refresh scanning a specific date range
npx @subtrack-org/subtrack usage refresh --from 2026-01-01 --to 2026-06-22

# Import usage from JSONL log file
npx @subtrack-org/subtrack usage import usage_log.jsonl

# Aggregated totals
npx @subtrack-org/subtrack usage total --period yearly
```

#### `budget`

Shows spending vs a configured budget and detects overruns. Supports monthly,
yearly, and multiple named budgets.

| Option | Description |
| ------ | ----------- |
| `--check` | Exit with code 1 when over budget (for scripts) |
| `--period <monthly\|yearly>` | Comparison period (default: `monthly`) |
| `-c, --currency <code>` | Convert all prices to target currency |
| `--name <name>` | Compare against a named budget from `config budgets` |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack config set monthlyBudget 5000
npx @subtrack-org/subtrack budget --check

npx @subtrack-org/subtrack config set yearlyBudget 60000
npx @subtrack-org/subtrack budget --period yearly

npx @subtrack-org/subtrack config set budgets '[{"name":"streaming","amount":3000,"currency":"JPY","categories":["video"]}]'
npx @subtrack-org/subtrack budget --name streaming
```

#### `dedupe`

Detects duplicate subscriptions by name similarity. Merges duplicates with
`dedupe merge <keepId> <removeId>` (price history and tags are preserved).

| Option | Description |
| ------ | ----------- |
| `--threshold <0-1>` | Similarity threshold (default: `0.8`) |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack dedupe
npx @subtrack-org/subtrack dedupe merge 4 5
```

#### `cancel <id>`

Cancels a subscription with a guided checklist (export, alternatives, note,
confirmation). Marks it `cancelled` and sets `contractEnd` when unset.

| Option | Description |
| ------ | ----------- |
| `-f, --force` | Skip the checklist and cancel immediately |
| `-j, --json` | Output subscription info as JSON (no changes) |

```bash
npx @subtrack-org/subtrack cancel 3
npx @subtrack-org/subtrack cancel 3 --force
```

#### `report`

Shows a yearly report: total spending, monthly bar chart, top subscriptions,
added/cancelled this year, price changes, and budget comparison.

| Option | Description |
| ------ | ----------- |
| `--year <year>` | Target year (default: current year) |
| `-c, --currency <code>` | Convert all prices to target currency |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack report
npx @subtrack-org/subtrack report --year 2025 --currency USD
```

### Non-interactive mode

All flags on `add` can be combined for fully automated usage:

```bash
npx @subtrack-org/subtrack add --name "Netflix" --price 1490 --currency JPY --cycle monthly --tags "video,entertainment"
```

When all required flags are provided, the confirmation prompt is skipped.
Validation errors still produce error messages.

## Data

Subscriptions are stored in:

```
~/.config/subtrack/subtrack.db
```

The database directory can be overridden with the `SUBSC_CLI_DB_DIR` environment
variable:

```bash
SUBSC_CLI_DB_DIR=/path/to/custom/dir npx @subtrack-org/subtrack list
```

The database is an encrypted SQLite file. It stores subscriptions, tags,
LLM usage, trials, price history, suggestions, and an audit log. Deleting a
subscription automatically cleans up associated tag links via `ON DELETE CASCADE`.
See the [data and storage guide](https://nazozokc.github.io/subtrack/data) for
backup, restore, encryption, and schema details.

## Development

```bash
# Install dependencies
pnpm install

# Build (docs site)
pnpm build

# Lint
pnpm lint:typos     # typos check
```

> The CLI is being ported from TypeScript to Rust. The reference TypeScript
> implementation and its golden outputs live on the `rust` branch under
> `rust/fixtures/` (tag `last-typescript`).

## Tech Stack

| Category        | Choice                        |
| --------------- | ----------------------------- |
| Language        | Rust (port in progress; reference TS impl at tag `last-typescript`) |
| Database        | SQLite (local file)           |
| Exchange rates  | open.er-api.com               |
| Package manager | pnpm                          |

## Environment Variables

| Variable                 | Description                              |
| ------------------------ | ---------------------------------------- |
| `SUBSC_CLI_DB_DIR`       | Override the database directory (default: `~/.config/subtrack`) |
| `SUBSC_CLI_DB_PASSPHRASE`| Derive encryption key from passphrase instead of using a key file |

## License

MIT
