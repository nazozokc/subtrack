---
title: Usage Guides
description: Practical usage examples and workflows for subtrack.
outline: [2, 2]
---

# Usage Guides

Practical workflows for managing your subscriptions with subtrack. Run every example through `npx @subtrack-org/subtrack` (no installation required). The guide is grouped by task — start with the category that matches what you want to do, or search for a command name.

<div class="doc-map">
  <a class="doc-map-item" href="#managing-subscriptions"><span class="doc-map-title">Managing subscriptions</span><span class="doc-map-desc">Add, edit, pause, cancel, clone, and clean up subscriptions.</span><span class="doc-map-names"><code>First-time setup & adding subscriptions</code> · <code>Editing subscriptions</code> · <code>Pausing, resuming, and renewing</code> · <code>Cancelling with the guided checklist</code> · <code>Cloning subscriptions</code> · <code>Archiving and unarchiving</code> · <code>Bulk operations</code> · <code>Finding duplicates</code> · <code>Reusable templates</code> · <code>Subscription suggestions</code> · <code>Tracking free trials</code></span></a>
  <a class="doc-map-item" href="#spending-budgets"><span class="doc-map-title">Spending & budgets</span><span class="doc-map-desc">Understand totals, plan budgets, and forecast future costs.</span><span class="doc-map-names"><code>Tracking upcoming bills</code> · <code>Analytics and budget tracking</code> · <code>Budgets and yearly reports</code> · <code>Understanding your spending</code> · <code>Managing multi-currency subscriptions</code> · <code>Spending forecast</code> · <code>Cost optimization</code> · <code>Comparing spending over time</code> · <code>Monthly spending timeline</code> · <code>Price change history</code> · <code>Reviewing what's coming up</code></span></a>
  <a class="doc-map-item" href="#organizing-searching"><span class="doc-map-title">Organizing & searching</span><span class="doc-map-desc">Tags, search, imports, and saved filter profiles.</span><span class="doc-map-names"><code>Importing from CSV</code> · <code>Tag-based organization</code> · <code>Searching subscriptions</code> · <code>Filter profiles</code></span></a>
  <a class="doc-map-item" href="#data-maintenance"><span class="doc-map-title">Data & maintenance</span><span class="doc-map-desc">Exports, backups, audits, and integrity checks.</span><span class="doc-map-names"><code>Exporting data</code> · <code>Regular backups</code> · <code>Audit trail</code> · <code>Database maintenance</code> · <code>Database statistics</code> · <code>Data integrity and change history</code></span></a>
  <a class="doc-map-item" href="#llm-api-usage"><span class="doc-map-title">LLM API usage</span><span class="doc-map-desc">Track and import API costs.</span><span class="doc-map-names"><code>Tracking LLM API costs</code></span></a>
  <a class="doc-map-item" href="#display-alerts"><span class="doc-map-title">Display & alerts</span><span class="doc-map-desc">Themes, columns, and desktop notifications.</span><span class="doc-map-names"><code>Calendar view</code> · <code>Desktop notifications</code> · <code>Customizing the display</code></span></a>
  <a class="doc-map-item" href="#integrations"><span class="doc-map-title">Integrations</span><span class="doc-map-desc">Connect subtrack to AI assistants.</span><span class="doc-map-names"><code>MCP integration</code></span></a>
</div>

## Managing subscriptions

Add, edit, pause, cancel, clone, and clean up subscriptions.

### First-time setup & adding subscriptions

Start by adding your subscriptions. Each subscription needs a name, price, currency, billing cycle, and status:

```bash
npx @subtrack-org/subtrack add \
  --name Netflix \
  --price 14.99 \
  --currency USD \
  --cycle monthly \
  --status active
```

Once added, verify with:

```bash
npx @subtrack-org/subtrack list
```

#### Example: Adding a Netflix subscription

```bash
npx @subtrack-org/subtrack add \
  --name "Netflix Premium" \
  --price 1980 \
  --currency JPY \
  --cycle monthly \
  --status active \
  --tags "video,entertainment"
```

### Editing subscriptions

Update existing subscriptions with `npx @subtrack-org/subtrack edit`. Specify the subscription ID and the fields to update — only the passed fields change:

```bash
npx @subtrack-org/subtrack edit 3 --price 2500 --tags "video,entertainment,4k"
```

To see subscription IDs, run `npx @subtrack-org/subtrack list`. Editing without an ID — or without any field flag — takes no action.

#### Managing status and billing day

Each subscription has a **status** (`active`, `paused`, `cancelled`, `archived`) and an optional **billing day** (day of month).

```bash
# Pause a subscription (excluded from totals and upcoming bills)
npx @subtrack-org/subtrack edit 3 --status paused

# Set a specific billing day for accurate upcoming bill predictions
npx @subtrack-org/subtrack edit 3 --billingDay 15

# Reactivate a paused subscription
npx @subtrack-org/subtrack edit 3 --status active
```

Paused subscriptions are preserved in the database but excluded from payment calculations. Cancelled subscriptions are kept for record-keeping but excluded from all totals.

### Pausing, resuming, and renewing

`npx @subtrack-org/subtrack edit --status` works, but the dedicated commands are faster for multiple IDs:

```bash
# Pause one or more subscriptions
npx @subtrack-org/subtrack pause 3
npx @subtrack-org/subtrack pause 3 5 --force

# Bring a paused or cancelled subscription back to active
npx @subtrack-org/subtrack resume 3 --force

# Renew with a new price and contract end date (recorded in price history)
npx @subtrack-org/subtrack renew 3 --price 1980 --contractEnd 2027-08-31
```

`--force` skips the confirmation prompt, which makes these safe to script.

### Cancelling with the guided checklist

`npx @subtrack-org/subtrack cancel` reviews the cancellation steps (optional data export, alternative-service checks, a cancellation-date note, and a final confirmation) and aborts without changes until you pass `--force`. With `--force`, the subscription is marked `cancelled` (not deleted) and written to the audit log.

```bash
# Preview the cancellation without changing anything
npx @subtrack-org/subtrack cancel 3

# Cancel immediately (cron / scripting)
npx @subtrack-org/subtrack cancel 3 --force

# Inspect the target subscription as JSON (no changes made)
npx @subtrack-org/subtrack cancel 3 --json
```

To remove a cancelled subscription permanently, use `npx @subtrack-org/subtrack delete <id>`.

### Cloning subscriptions

Clone an existing subscription to quickly create a similar one:

```bash
# Clone subscription 3 with auto-generated name
npx @subtrack-org/subtrack clone 3

# Clone with custom name and price override
npx @subtrack-org/subtrack clone 3 --name "Netflix (Travel)" --price 1500
```

All fields from the source subscription are copied. Use optional flags to override specific fields.

### Archiving and unarchiving

Archive subscriptions you no longer actively use but want to keep for reference:

```bash
# Archive a subscription
npx @subtrack-org/subtrack archive 5

# Restore it when needed
npx @subtrack-org/subtrack unarchive 5
```

Archived subscriptions are excluded from all payment calculations and reports, unlike cancelled subscriptions which are kept for record-keeping without a path back to active.

### Bulk operations

Manage multiple subscriptions at once with filters:

```bash
# Pause all unused subscriptions
npx @subtrack-org/subtrack bulk status --set paused --tag unused

# Delete cancelled subscriptions
npx @subtrack-org/subtrack bulk delete --status cancelled

# Tag all active music subscriptions
npx @subtrack-org/subtrack bulk tag add --add music --status active
```

### Finding duplicates

`npx @subtrack-org/subtrack dedupe` compares normalized subscription names for near-matches (Levenshtein distance, default threshold 0.8; pairs sharing a vendor URL are boosted):

```bash
npx @subtrack-org/subtrack dedupe
npx @subtrack-org/subtrack dedupe --threshold 0.7
npx @subtrack-org/subtrack dedupe --json

# Merge the duplicate (price history and tags move to the kept entry)
npx @subtrack-org/subtrack dedupe merge 4 5
```

### Reusable templates

Save a frequently used subscription shape once, then create instances from it:

```bash
npx @subtrack-org/subtrack template add spotify --price 980 --currency JPY --cycle monthly --tags music
npx @subtrack-org/subtrack template list

# Create a subscription from the template
npx @subtrack-org/subtrack template use spotify

# Override fields at creation time
npx @subtrack-org/subtrack template use spotify --price 1080

npx @subtrack-org/subtrack template edit spotify --price 1080
npx @subtrack-org/subtrack template delete spotify
```

### Subscription suggestions

Suggestions are candidate subscriptions detected by the scanner (for example AI tool usage that looks like a paid plan) or imported from a receipt file:

```bash
# List pending candidates
npx @subtrack-org/subtrack suggest list
npx @subtrack-org/subtrack suggest view 3

# Accept a candidate
npx @subtrack-org/subtrack suggest add 3

# Dismiss one, or all
npx @subtrack-org/subtrack suggest dismiss 3
npx @subtrack-org/subtrack suggest dismiss --all
```

`npx @subtrack-org/subtrack receipt <file>` parses a receipt and creates candidates; use `--dryRun` to inspect without writing.

### Tracking free trials

Add trial periods to get reminders before they expire:

```bash
# Add a trial
npx @subtrack-org/subtrack trial add --name "Spotify Premium" --expires-at 2026-08-01 --price 980 --currency JPY --cycle monthly

# List all trials
npx @subtrack-org/subtrack trial list

# See what's expiring soon
npx @subtrack-org/subtrack trial expiring 7
```

## Spending & budgets

Understand totals, plan budgets, and forecast future costs.

### Tracking upcoming bills

See which subscriptions are due for payment soon:

```bash
# Bills due in the next 7 days (default)
npx @subtrack-org/subtrack upcoming

# Bills due in the next 30 days
npx @subtrack-org/subtrack upcoming 30

# Bills due today
npx @subtrack-org/subtrack upcoming 0
```

The `upcoming` command uses each subscription's `billingDay` (or creation date) to calculate the next billing date. Only active and paused subscriptions are included.

### Analytics and budget tracking

Get detailed analytics including status breakdown and budget tracking:

```bash
npx @subtrack-org/subtrack analytics
```

Set a monthly budget to track spending:

```bash
npx @subtrack-org/subtrack config set monthlyBudget 500
npx @subtrack-org/subtrack analytics
```

The analytics command shows whether you're within budget or over.

### Budgets and yearly reports

Set a budget and check it against actual spending:

```bash
# Monthly budget
npx @subtrack-org/subtrack config set monthlyBudget 5000
npx @subtrack-org/subtrack budget

# Yearly budget, with a cron-friendly exit code
npx @subtrack-org/subtrack config set yearlyBudget 60000
npx @subtrack-org/subtrack budget --period yearly --check

# Named budgets (JSON array — amount, currency, optional period/categories)
npx @subtrack-org/subtrack config set budgets '[{"name":"streaming","amount":3000,"currency":"JPY","categories":["video","music"]}]'
npx @subtrack-org/subtrack budget --name streaming
```

`--check` exits with code 1 when spending exceeds the budget, which makes it usable as a cron guardrail.

For a full yearly breakdown, use `npx @subtrack-org/subtrack report` (or its alias `npx @subtrack-org/subtrack yearly`):

```bash
npx @subtrack-org/subtrack report
npx @subtrack-org/subtrack report --year 2025
npx @subtrack-org/subtrack report --year 2025 --currency USD
npx @subtrack-org/subtrack report --year 2025 --json
```

The report shows total spending, a monthly bar chart, top subscriptions, what was added or cancelled during the year, price changes, and a comparison against `yearlyBudget`.

### Understanding your spending

Use `npx @subtrack-org/subtrack payment` to see your total spending across different periods:

```bash
# How much per month?
npx @subtrack-org/subtrack payment

# How much per year?
npx @subtrack-org/subtrack payment yearly

# Weekly cost in USD
npx @subtrack-org/subtrack payment weekly --currency USD
```

`payment` automatically converts all billing cycles to the target period. A yearly subscription will be divided into monthly cost, and a weekly subscription will be multiplied accordingly.

You can also include LLM API usage costs in the payment calculation:

```bash
# Monthly subscription + API costs
npx @subtrack-org/subtrack payment monthly --api

# API costs converted to JPY
npx @subtrack-org/subtrack payment monthly --api --currency JPY
```

#### Summary statistics

Get a quick overview of all your subscriptions:

```bash
npx @subtrack-org/subtrack summary
```

This shows total count, the most expensive subscription, monthly spending broken down by currency, and monthly spending broken down by tag.

### Managing multi-currency subscriptions

If you have subscriptions in different currencies (e.g., JPY for local services and USD for international ones), subtrack handles this natively:

```bash
# See everything in your local currency
npx @subtrack-org/subtrack list --currency JPY

# Compare spending across currencies
npx @subtrack-org/subtrack list
```

Without `--currency`, subscriptions are grouped by their original currency with per-group subtotals.

### Spending forecast

Project your subscription costs into the future:

```bash
# 12-month forecast
npx @subtrack-org/subtrack forecast

# What if I cancel Netflix?
npx @subtrack-org/subtrack forecast --cancel Netflix

# What if I add a new service?
npx @subtrack-org/subtrack forecast --addName "New Service" --addPrice 1500 --addCurrency JPY --addCycle monthly
```

### Cost optimization

Let subtrack analyze your subscriptions for savings:

```bash
# Show all optimization suggestions
npx @subtrack-org/subtrack optimize

# Only show suggestions saving $100+/year
npx @subtrack-org/subtrack optimize --min-savings 100
```

The optimizer flags:
- **Cycle changes** — switching from monthly to yearly could save money
- **Duplicate subscriptions** — similar services with overlapping features
- **Inactive subscriptions** — paused or long-unused subscriptions
- **Cancelled waste** — subscriptions that were cancelled but had recent payments

### Comparing spending over time

See how your costs have changed between periods:

```bash
# Current month vs last month
npx @subtrack-org/subtrack compare

# Current quarter vs last quarter
npx @subtrack-org/subtrack compare quarterly
```

The `compare` command accounts for price changes recorded in your subscription history.

### Monthly spending timeline

Visualize spending trends:

```bash
# 12-month view
npx @subtrack-org/subtrack timeline

# 6-month view with category breakdown
npx @subtrack-org/subtrack timeline --months 6 --categories
```

### Price change history

Track when subscription prices changed:

```bash
# History for a specific subscription
npx @subtrack-org/subtrack history 3

# All recent changes
npx @subtrack-org/subtrack history --all --days 30
```

### Reviewing what's coming up

`npx @subtrack-org/subtrack review` combines upcoming bills, contract expirations, and expiring trials into one screen:

```bash
npx @subtrack-org/subtrack review
npx @subtrack-org/subtrack review --billDays 30 --contractDays 60 --trialDays 14
npx @subtrack-org/subtrack review --json
```

## Organizing & searching

Tags, search, imports, and saved filter profiles.

### Importing from CSV

Bulk-import subscriptions from a CSV file:

```bash
npx @subtrack-org/subtrack import subscriptions.csv
```

The CSV must have the header `name,cycle,tags,price,currency` (an optional `notes` column is also accepted; CSVs produced by `npx @subtrack-org/subtrack export csv` work as-is). Tags are separated by semicolons:

```csv
name,cycle,tags,price,currency
Netflix,monthly,video;entertainment,1980,JPY
GitHub Copilot,monthly,development,10,USD
```

Use `--dry-run` to validate without importing:

```bash
npx @subtrack-org/subtrack import subscriptions.csv --dry-run
```

### Tag-based organization

Tags are a powerful way to categorize subscriptions. Examples:

- **By category:** `music`, `video`, `cloud`, `productivity`
- **By priority:** `essential`, `nice-to-have`
- **By payment method:** `credit-card`, `paypal`
- **By usage:** `personal`, `work`, `family`

Filter by tags:

```bash
# Find all music-related subscriptions
npx @subtrack-org/subtrack tags music

# Find subscriptions used for both work and personal
npx @subtrack-org/subtrack tags work personal
```

Tags use AND logic — only subscriptions matching **all** specified tags are shown.

#### Managing tags

View all tags and their usage count:

```bash
npx @subtrack-org/subtrack tag list
```

Rename a tag (merges if the new name already exists):

```bash
npx @subtrack-org/subtrack tag rename entertainment fun
```

Delete a tag and its associations:

```bash
npx @subtrack-org/subtrack tag delete fun
```

Clean up orphaned tags (tags no longer attached to any subscription):

```bash
npx @subtrack-org/subtrack tag prune
```

### Searching subscriptions

Quickly find subscriptions by name, notes, or tags:

```bash
# Search by keyword
npx @subtrack-org/subtrack search netflix

# Search in notes only
npx @subtrack-org/subtrack search "family plan" --notes
```

### Filter profiles

Save and switch between filter profiles to focus on specific subscription groups:

```bash
# Save a "work" profile
npx @subtrack-org/subtrack profile save work --tag work --status active

# Switch to work profile
npx @subtrack-org/subtrack profile switch work

# Deactivate it again (also clears it when active)
npx @subtrack-org/subtrack profile delete work

# List saved profiles
npx @subtrack-org/subtrack profile list
```

## Data & maintenance

Exports, backups, audits, and integrity checks.

### Exporting data

Export subscriptions for use in spreadsheets or other tools:

```bash
# CSV (for Excel / Google Sheets)
npx @subtrack-org/subtrack export csv

# JSON (for programmatic use)
npx @subtrack-org/subtrack export json

# Markdown (for documentation)
npx @subtrack-org/subtrack export md

# Filter by tags and convert currency
npx @subtrack-org/subtrack export csv --tags video --currency JPY
```

### Regular backups

Set up a cron job (or Task Scheduler on Windows) for automatic backups:

```bash
# Example cron: daily backup at 3 AM
0 3 * * * npx @subtrack-org/subtrack backup ~/subtrack-backups
```

Backups are timestamped and will never overwrite previous files. See [Data & Storage](/data) for restore instructions.

### Audit trail

Track all changes made to your subscription data:

```bash
# View recent audit entries
npx @subtrack-org/subtrack audit list

# Filter by action type
npx @subtrack-org/subtrack audit list --action subscription.edit

# Prune old entries
npx @subtrack-org/subtrack audit prune --days 90
```

### Database maintenance

Keep your database healthy with regular maintenance:

```bash
# Integrity check only
npx @subtrack-org/subtrack maintenance

# Full maintenance with VACUUM
npx @subtrack-org/subtrack maintenance --vacuum

# One-command cleanup (integrity check + VACUUM + prune audit + prune tags)
npx @subtrack-org/subtrack cleanup

# Migrate a passphrase install from Legacy/Fast to the Balanced KDF
npx @subtrack-org/subtrack maintenance rekey-kdf
```

### Database statistics

Get a quick overview of your database's health and contents:

```bash
npx @subtrack-org/subtrack stats
```

Shows subscription counts by status, tag count, trial count, usage entry count, database file size, and price range information.

### Data integrity and change history

```bash
# Check for data problems (exits 1 with --strict)
npx @subtrack-org/subtrack check
npx @subtrack-org/subtrack check --strict

# Review what changed and when
npx @subtrack-org/subtrack changes --from 2026-01-01 --to 2026-12-31
npx @subtrack-org/subtrack changes --id 3
```

## LLM API usage

Track and import API costs.

### Tracking LLM API costs

subtrack can track LLM API usage costs alongside subscription costs. This is useful if you use paid LLM APIs (OpenAI, Anthropic, etc.) and want to see total AI spending.

#### Adding usage entries

```bash
npx @subtrack-org/subtrack usage add \
  --provider openai \
  --model gpt-4o \
  --input-tokens 5000 \
  --output-tokens 1500 \
  --cost 0.35 \
  --date 2026-06-19 \
  --description "Code review"
```

`--cost` is required outside an interactive terminal. On a terminal, omitting it prompts for a USD amount (for example `0.50` for 50 cents). No pricing data is fetched automatically.

#### Listing and filtering

```bash
# All entries
npx @subtrack-org/subtrack usage list

# Filter by provider and date range
npx @subtrack-org/subtrack usage list --provider anthropic --from 2026-06-01
```

#### Including API costs in payment totals

```bash
# See subscription + API costs together
npx @subtrack-org/subtrack payment monthly --api
```

API costs for the current period are read from the `llm_usage` table and added to the subscription totals. They are stored in USD cents and automatically converted if you use `--currency`.

#### Checking local AI tool sources

`usage refresh` checks for known local sources (OpenCode DB, Claude Code, Codex CLI, Cursor, GitHub Copilot, and Windsurf) and reports `No new usage entries found`. It does not import entries in the current implementation.

```bash
npx @subtrack-org/subtrack usage refresh
```

#### Importing from log files

Import usage data from provider response logs:

```bash
# Import from a JSONL file
npx @subtrack-org/subtrack usage import ./openai-responses.jsonl

# Pipe from stdin
cat responses.jsonl | npx @subtrack-org/subtrack usage import -
```

#### Pricing data

`usage import` reads `~/.config/subtrack/litellm_cache.json` if it exists. The CLI never downloads pricing data. Entries whose model has no cache entry are skipped with a warning.

## Display & alerts

Themes, columns, and desktop notifications.

### Calendar view

See which days of the month have bills due:

```bash
# Current month
npx @subtrack-org/subtrack calendar

# Specific month
npx @subtrack-org/subtrack calendar --month 12 --year 2026
```

### Desktop notifications

Get OS-level reminders for upcoming bills:

```bash
# Preview upcoming bills
npx @subtrack-org/subtrack notify --dry-run

# Send notification
npx @subtrack-org/subtrack notify

# Custom look-ahead period
npx @subtrack-org/subtrack notify --days 3
```

### Customizing the display

subtrack's tables and headings are themeable via `npx @subtrack-org/subtrack config set`. Everything is stored in `config.json` and validated on write, so an invalid value never breaks your terminal.

#### Choosing a theme preset

The `theme` key picks a preset tuned for your terminal:

```bash
# Dark terminal backgrounds (default)
npx @subtrack-org/subtrack config set theme default

# Light terminal backgrounds
npx @subtrack-org/subtrack config set theme light

# Maximum contrast for accessibility or bright environments
npx @subtrack-org/subtrack config set theme high-contrast

# Plain monochrome — ideal for piping output or screen readers
npx @subtrack-org/subtrack config set theme none
```

#### Overriding individual colors

Any color key overrides the active preset. Valid color names are `black`, `red`,
`green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray`, plus the `bright*`
variants (`brightRed`, `brightGreen`, ...).

```bash
# Accent color used for section headings
npx @subtrack-org/subtrack config set accentColor brightCyan

# Table chrome: border, header, and zebra stripe background
npx @subtrack-org/subtrack config set tableBorderColor blue
npx @subtrack-org/subtrack config set tableHeaderColor brightBlue
npx @subtrack-org/subtrack config set tableZebraColor gray
```

#### Table sizing and zebra stripes

```bash
# Turn zebra striping off (or back on)
npx @subtrack-org/subtrack config set tableZebra off

# Minimum table width in columns (20–200); tables still grow
# to fit the terminal width when content requires it
npx @subtrack-org/subtrack config set tableMinWidth 60
```

#### Dates and list columns

```bash
# Compact MM/DD dates in cancel/notify messages
# (JSON output always stays ISO 8601)
npx @subtrack-org/subtrack config set dateFormat short

# Show notes / payment method columns in `npx @subtrack-org/subtrack list` by default
npx @subtrack-org/subtrack config set listShowNotes on
npx @subtrack-org/subtrack config set listShowMethod on
```

CLI flags (`npx @subtrack-org/subtrack list --notes --method`) always take precedence over these defaults.

#### Seeing the current configuration

```bash
npx @subtrack-org/subtrack config list
```

## Integrations

Connect subtrack to AI assistants.

### MCP integration

subtrack runs an MCP (Model Context Protocol) server, allowing AI assistants to manage your subscriptions:

```bash
npx @subtrack-org/subtrack mcp
```

This enables AI tools like Claude Desktop, Cursor, and Windsurf to read and modify your subscription data. See the [MCP page](/mcp) for setup instructions and tool reference.

