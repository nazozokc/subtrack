---
title: Commands
description: Full reference for all subtrack CLI commands.
outline: [2, 2]
---

# Commands

subtrack provides 51 commands. Run them with `npx @subtrack-org/subtrack <command>` — no installation required. Every command can run non-interactively from flags and positional arguments. When invoked without required arguments on a terminal, commands prompt for the missing values; bare `npx @subtrack-org/subtrack` opens a menu. The list below is grouped by task — use the map to jump to a category, or see [Scripting notes](#scripting-notes) for behavior that applies to every command.

<div class="doc-map">
  <a class="doc-map-item" href="#subscription-management"><span class="doc-map-title">Subscription management</span><span class="doc-map-desc">Create, inspect, and maintain the subscriptions you track.</span><span class="doc-map-names"><code>add</code> · <code>list</code> · <code>edit</code> · <code>delete</code> · <code>cancel</code> · <code>pause</code> · <code>resume</code> · <code>renew</code> · <code>clone</code> · <code>archive</code> · <code>unarchive</code> · <code>bulk</code> · <code>review</code> · <code>upcoming</code></span></a>
  <a class="doc-map-item" href="#spending-insights"><span class="doc-map-title">Spending & insights</span><span class="doc-map-desc">Totals, budgets, forecasts, and reports.</span><span class="doc-map-names"><code>payment</code> · <code>expense</code> · <code>summary</code> · <code>analytics</code> · <code>budget</code> · <code>report</code> · <code>yearly</code> · <code>forecast</code> · <code>timeline</code> · <code>compare</code> · <code>optimize</code> · <code>calendar</code></span></a>
  <a class="doc-map-item" href="#organization-discovery"><span class="doc-map-title">Organization & discovery</span><span class="doc-map-desc">Tags, search, profiles, templates, and duplicate handling.</span><span class="doc-map-names"><code>tags</code> · <code>tag</code> · <code>search</code> · <code>trial</code> · <code>profile</code> · <code>dedupe</code> · <code>template</code> · <code>suggest</code></span></a>
  <a class="doc-map-item" href="#data-safety"><span class="doc-map-title">Data & safety</span><span class="doc-map-desc">Import, export, backups, integrity checks, and history.</span><span class="doc-map-names"><code>import</code> · <code>export</code> · <code>backup</code> · <code>restore</code> · <code>history</code> · <code>changes</code> · <code>audit</code> · <code>maintenance</code> · <code>cleanup</code> · <code>check</code> · <code>stats</code> · <code>currency</code></span></a>
  <a class="doc-map-item" href="#automation-integrations"><span class="doc-map-title">Automation & integrations</span><span class="doc-map-desc">LLM usage tracking, notifications, receipts, and MCP.</span><span class="doc-map-names"><code>usage</code> · <code>notify</code> · <code>receipt</code> · <code>mcp</code></span></a>
  <a class="doc-map-item" href="#settings"><span class="doc-map-title">Settings</span><span class="doc-map-desc">Runtime configuration and display preferences.</span><span class="doc-map-names"><code>config</code></span></a>
</div>

::: tip Not listed here?
`npx @subtrack-org/subtrack <command> --help` is always authoritative. Option names are case-sensitive, and unknown flags abort with an error (exit 1) instead of being dropped, so copy-paste mistakes fail loudly. Common traps: `usage` uses kebab-case (`--input-tokens`), while `add` / `edit` / `forecast` use camelCase (`--billingDay`, `--addName`).
:::

## Subscription management

Create, inspect, and maintain the subscriptions you track.

### `add`

Adds a new subscription. Requires at least `--name`, `--price`, `--currency`, `--cycle`, and `--status`. On a terminal, any field not supplied as a flag is prompted for — including optional metadata and a final save confirmation. Providing all flags skips every prompt (useful for scripts); in a non-TTY session missing required input exits 0 without creating anything.

| Option | Description |
|--------|-------------|
| `--name <name>` | Subscription name (max 100 characters) |
| `--price <price>` | Payment amount in major currency units — non-negative, max 99,999,999 |
| `--currency <C>` | Currency code (ISO 4217). Accepts any 3-letter code; run `npx @subtrack-org/subtrack currency` for the curated list of 37 |
| `--cycle <cycle>` | Billing cycle. One of: weekly, bi-weekly, monthly, quarterly, semi-annual, yearly, or `Nd` for a custom day count (e.g. `3d`, 1–365) |
| `--tags <tags>` | Comma-separated tags (max 10 tags, each max 50 characters) |
| `--status <status>` | Subscription status: `active`, `paused`, `cancelled` (default: `active`) |
| `--billingDay <n>` | Billing day of month (1–31). If not set, defaults to the creation date |
| `--paymentMethod <method>` | Payment method (e.g. `credit_card`, `paypal`) |
| `--vendorName <name>` | Vendor name (max 100 characters) |
| `--vendorUrl <url>` | Vendor URL |
| `--planTier <tier>` | Plan tier (e.g. `Pro`, `Family`) |
| `--discountAmount <n>` | Discount amount in major currency units — non-negative |
| `--discountType <type>` | Discount type: `percentage` or `fixed` |
| `--contractStart <date>` | Contract start date (`YYYY-MM-DD`) |
| `--contractEnd <date>` | Contract end date (`YYYY-MM-DD`) |
| `--autoRenewal <bool>` | Auto renew: `true` or `false` (default: `true`) |

#### Examples

```bash
# Fully non-interactive
npx @subtrack-org/subtrack add \
  --name Spotify \
  --price 980 \
  --currency JPY \
  --cycle monthly \
  --status active \
  --tags music

# Minimal form: only the required flags
npx @subtrack-org/subtrack add \
  --name Netflix \
  --price 14.99 \
  --currency USD \
  --cycle monthly \
  --status active

# Tags with existing tag autocomplete
npx @subtrack-org/subtrack add --name "AWS" --price 50 --currency USD --cycle monthly

# Add a paused subscription
npx @subtrack-org/subtrack add \
  --name "Adobe CC" \
  --price 6980 \
  --currency JPY \
  --cycle monthly \
  --status paused

# Set a custom billing day
npx @subtrack-org/subtrack add \
  --name Netflix \
  --price 1980 \
  --currency JPY \
  --cycle monthly \
  --billingDay 15

# Set payment method
npx @subtrack-org/subtrack add \
  --name Spotify \
  --price 980 \
  --currency JPY \
  --cycle monthly \
  --paymentMethod credit_card
```

### `list`

Lists all subscriptions in a formatted table. Subscriptions are grouped by currency by default, with a subtotal row per group. Each row shows the subscription's `next` billing date (highlighted in red within 3 days, yellow within 7 days); cancelled/archived subscriptions show `-`.

| Option | Description |
|--------|-------------|
| `-c, --currency <C>` | Convert all prices to the given currency using embedded exchange rates |
| `--sort <field>` | Sort by field: `name`, `price`, `currency`, `cycle`, `status`, `id` (default) |
| `-d, --desc` | Sort in descending order (use with `--sort`) |
| `-a, --api` | Include LLM API usage costs for the current month |
| `-n, --notes` | Show notes column |
| `-m, --method` | Show payment method column |
| `--contract` | Show contract dates column |
| `--vendor` | Show vendor column |
| `--status <status>` | Filter by status: `active`, `paused`, `cancelled`, `archived` |
| `--min-price <n>` | Filter by minimum price (major currency units, e.g. `14.99`) |
| `--max-price <n>` | Filter by maximum price (major currency units, e.g. `14.99`) |
| `-j, --json` | Output as JSON |
| `--tags <tags>` | Comma-separated tag names to filter by (AND logic) |
| `--limit <n>` | Max number of items to show |
| `--offset <n>` | Number of items to skip |
| `--include-archived` | Include archived subscriptions |

Archived subscriptions are hidden unless `--include-archived` is passed or
`--status archived` is requested explicitly.

#### Examples

```bash
# List all subscriptions (grouped by currency)
npx @subtrack-org/subtrack list

# Convert all prices to JPY
npx @subtrack-org/subtrack list --currency JPY

# Sort by price (cheapest first)
npx @subtrack-org/subtrack list --sort price

# Sort by name, descending
npx @subtrack-org/subtrack list --sort name --desc

# Include LLM API usage for current month
npx @subtrack-org/subtrack list --api

# Combine with currency conversion
npx @subtrack-org/subtrack list --api --currency JPY

# Show payment method and notes columns
npx @subtrack-org/subtrack list --method --notes

# Show contract dates and vendor columns
npx @subtrack-org/subtrack list --contract --vendor

# Filter by tags
npx @subtrack-org/subtrack list --tags music,video

# Filter by status and price range
npx @subtrack-org/subtrack list --status active --min-price 500 --max-price 5000

# Page through results
npx @subtrack-org/subtrack list --limit 20 --offset 40

# JSON output for scripting
npx @subtrack-org/subtrack list --json

# Include archived subscriptions
npx @subtrack-org/subtrack list --include-archived
```

When `--currency` is used, all prices are converted to the target currency using the rates embedded in the binary and displayed as a single group with a grand total.

When `--api` is used, LLM API usage costs for the current month are fetched from the `llm_usage` table and displayed in a separate table below the subscription list, including a provider breakdown.

### `edit`

Edits an existing subscription. `[id]` selects the target subscription. On a terminal, omitting the ID prompts for one and then lets you pick the fields to change from a checkbox list; each selected field gets its own prompt. Flags skip the prompts. In a non-TTY session, omitting the ID exits 0 and does nothing.

| Option | Description |
|--------|-------------|
| `[id]` | Subscription ID (prompted on a terminal; without ID in a non-TTY session the command exits 0) |
| `--name <name>` | New subscription name |
| `--price <price>` | New payment amount |
| `--currency <C>` | New currency code |
| `--cycle <cycle>` | New billing cycle |
| `--tags <tags>` | New comma-separated tags |
| `--status <status>` | New status: `active`, `paused`, `cancelled` |
| `--billingDay <n>` | New billing day (1–31, or empty to clear) |
| `--paymentMethod <method>` | New payment method |
| `--vendorName <name>` | New vendor name (or empty to clear) |
| `--vendorUrl <url>` | New vendor URL (or empty to clear) |
| `--planTier <tier>` | New plan tier (or empty to clear) |
| `--discountAmount <n>` | New discount amount (or empty to clear) |
| `--discountType <type>` | New discount type: `percentage` or `fixed` |
| `--contractStart <date>` | New contract start date (or empty to clear) |
| `--contractEnd <date>` | New contract end date (or empty to clear) |
| `--autoRenewal <bool>` | Auto renew: `true` or `false` |

#### Examples

```bash
# Edit a specific subscription by ID
npx @subtrack-org/subtrack edit 3

# Non-interactive: update price only
npx @subtrack-org/subtrack edit 3 --price 1500

# Update multiple fields
npx @subtrack-org/subtrack edit 3 --name "Netflix Premium" --price 2500 --currency JPY

# Pause a subscription
npx @subtrack-org/subtrack edit 3 --status paused

# Change billing day
npx @subtrack-org/subtrack edit 3 --billingDay 1

# Clear billing day (use cycle creation date instead)
npx @subtrack-org/subtrack edit 3 --billingDay ""

# Change payment method
npx @subtrack-org/subtrack edit 3 --paymentMethod paypal
```

Without any field flags, `edit <id>` opens the field picker on a terminal. In a non-TTY session it prints the subscription's current values and exits without changing anything.

### `delete [ids...]`

Deletes one or more subscriptions by ID. On a terminal, omitting the IDs opens a checkbox list and asks for confirmation. Explicit IDs delete immediately (no confirmation) and are recorded in the audit log. In a non-TTY session, omitting the IDs exits 0 and does nothing.

#### Examples

```bash
# Delete one subscription by ID
npx @subtrack-org/subtrack delete 3

# Delete several subscriptions
npx @subtrack-org/subtrack delete 2 5 7
```

### `cancel <id>`

Cancels a subscription. Without `--force`, the command prints the cancellation preview — the guided checklist steps (optional data export, alternative-service check, cancellation-date note, final confirmation) — and aborts without changes. With `--force` it skips the checklist, marks the subscription `cancelled` (not deleted), sets `contractEnd` to today when unset, and writes the audit log.

| Option | Description |
|--------|-------------|
| `-f, --force` | Skip the checklist and cancel immediately |
| `-j, --json` | Output subscription info as JSON (no changes made) |

```bash
# Preview the cancellation without changing anything
npx @subtrack-org/subtrack cancel 3

# Cancel immediately (cron / scripting)
npx @subtrack-org/subtrack cancel 3 --force

# Inspect the target subscription as JSON (no changes made)
npx @subtrack-org/subtrack cancel 3 --json
```

When the checklist's "note the cancellation date" step is confirmed, `Cancelled: <date>` is appended to the subscription notes. Use `npx @subtrack-org/subtrack delete <id>` to remove a cancelled subscription permanently.

### `pause [ids...]`

Pauses one or more subscriptions by ID, setting their status to `paused`. Paused subscriptions are excluded from payment totals, analytics, and upcoming bills.

| Option | Description |
|--------|-------------|
| `-f, --force` | Skip the confirmation prompt |

```bash
npx @subtrack-org/subtrack pause 3
npx @subtrack-org/subtrack pause 3 5 --force
```

### `resume [ids...]`

Resumes one or more paused or cancelled subscriptions by ID, restoring their status to `active`. `resume` accepts paused or cancelled subscriptions.

| Option | Description |
|--------|-------------|
| `-f, --force` | Skip the confirmation prompt |

```bash
npx @subtrack-org/subtrack resume 3 --force
```

### `renew <id>`

Renews a subscription and records the change in its price history. Existing values are kept when an option is omitted.

| Option | Description |
|--------|-------------|
| `--price <n>` | New price |
| `--currency <code>` | New currency |
| `--cycle <cycle>` | New billing cycle |
| `--contractEnd <date>` | New contract end date (`YYYY-MM-DD`) |
| `--planTier <tier>` | New plan tier |
| `--autoRenewal` | Enable automatic renewal |

```bash
npx @subtrack-org/subtrack renew 3 --price 1980 --contractEnd 2027-08-31
```

### `clone <id>`

Clones an existing subscription. Creates a new subscription pre-filled with all fields from the source, with optional overrides.

| Argument | Description |
|----------|-------------|
| `<id>` | Subscription ID to clone (required) |

| Option | Description |
|--------|-------------|
| `--name <name>` | New name (default: `<original> (copy)`) |
| `--price <price>` | Override price |
| `--currency <C>` | Override currency |
| `--cycle <cycle>` | Override billing cycle |
| `--tags <tags>` | Override tags (comma-separated) |

#### Examples

```bash
# Clone subscription 3 with auto-naming
npx @subtrack-org/subtrack clone 3

# Clone with custom name
npx @subtrack-org/subtrack clone 3 --name "Netflix (Secondary)"

# Clone with overrides
npx @subtrack-org/subtrack clone 3 --price 1500 --tags "video,4k"
```

### `archive <id>`

Archives a subscription by setting its status to `archived`. Archived subscriptions are preserved in the database but excluded from all payment calculations and reports. Unlike `cancelled`, archived subscriptions are intended for long-term record-keeping.

| Argument | Description |
|----------|-------------|
| `<id>` | Subscription ID to archive (required) |

```bash
# Archive subscription 3
npx @subtrack-org/subtrack archive 3
```

### `unarchive <id>`

Unarchives a subscription, restoring its status to `active`.

| Argument | Description |
|----------|-------------|
| `<id>` | Subscription ID to unarchive (required) |

```bash
# Unarchive subscription 3
npx @subtrack-org/subtrack unarchive 3
```

Output is sorted by due date and shows each subscription's name, amount, cycle, and tags. A total row is displayed when multiple subscriptions are shown.

### `bulk`

Perform bulk operations on multiple subscriptions at once, with optional filtering by tag, status, or name pattern.

#### `bulk status`

| Option | Description |
|--------|-------------|
| `--set <status>` | **Required.** Target status: `active`, `paused`, `cancelled` |
| `--tag <name>` | Only affect subscriptions with this tag |
| `--status <status>` | Only affect subscriptions with this current status |
| `--name <pattern>` | Only affect subscriptions whose name contains this |
| `-f, --force` | Skip confirmation prompt |

#### `bulk delete`

| Option | Description |
|--------|-------------|
| `--tag <name>` | Only affect subscriptions with this tag |
| `--status <status>` | Only affect subscriptions with this status |
| `--name <pattern>` | Only affect subscriptions whose name contains this |
| `-f, --force` | Skip confirmation prompt |

#### `bulk tag add`

| Option | Description |
|--------|-------------|
| `--add <tag>` | **Required.** Tag to add |
| `--tag <name>` | Filter by existing tag |
| `--status <status>` | Filter by status |
| `--name <pattern>` | Filter by name pattern |

#### `bulk tag remove`

| Option | Description |
|--------|-------------|
| `--remove <tag>` | **Required.** Tag to remove |
| `--tag <name>` | Filter by existing tag |
| `--status <status>` | Filter by status |
| `--name <pattern>` | Filter by name pattern |

```bash
# Pause all subscriptions tagged "unused"
npx @subtrack-org/subtrack bulk status --set paused --tag unused

# Bulk delete cancelled subscriptions
npx @subtrack-org/subtrack bulk delete --status cancelled --force

# Add "essential" tag to all active subscriptions
npx @subtrack-org/subtrack bulk tag add --add essential --status active

# Remove "trial" tag from subscriptions expiring soon
npx @subtrack-org/subtrack bulk tag remove --remove trial --name "Free"
```

### `review`

Displays upcoming bills, contract expirations, and expiring trials. Use the day-range options to customize the review window.

| Option | Description |
|--------|-------------|
| `--billDays <n>` | Days ahead for bills |
| `--contractDays <n>` | Days ahead for contract expirations |
| `--trialDays <n>` | Days ahead for trials |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack review
npx @subtrack-org/subtrack review --billDays 30 --contractDays 60 --json
```

### `upcoming [days]`

Shows subscriptions that are due for billing within the specified number of days (default: 7). Only active and paused subscriptions are included. Bills are calculated based on each subscription's billing cycle and `billingDay` (or creation date if not set).

| Argument | Description |
|----------|-------------|
| `[days]` | Number of days to look ahead (default: 7). Must be a non-negative integer. |

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |
| `-c, --currency <C>` | Convert all prices to the given currency |

#### Examples

```bash
# Bills due in the next 7 days (default)
npx @subtrack-org/subtrack upcoming

# Bills due in the next 30 days
npx @subtrack-org/subtrack upcoming 30

# Bills due today
npx @subtrack-org/subtrack upcoming 0

# Convert all amounts to JPY
npx @subtrack-org/subtrack upcoming 30 --currency JPY

# JSON output
npx @subtrack-org/subtrack upcoming --json
```

## Spending & insights

Totals, budgets, forecasts, and reports.

### `payment [period]`

Calculates and displays how much you pay over a given billing period. All subscriptions are automatically converted to the target period based on their billing cycle.

The `period` argument defaults to `monthly`. Valid values:

| Period | Alias | Suffix |
|--------|-------|--------|
| `weekly` | per week | `/week` |
| `bi-weekly` | per two weeks | `/2 weeks` |
| `monthly` | per month (default) | `/month` |
| `quarterly` | per 3 months | `/quarter` |
| `semi-annual` | per 6 months | `/6 months` |
| `yearly` | per year | `/year` |

| Option | Description |
|--------|-------------|
| `-c, --currency <C>` | Convert all prices to the given currency using embedded exchange rates |
| `-a, --api` | Include LLM API usage costs in the total |
| `-m, --method` | Group by payment method |
| `-j, --json` | Output as JSON |

#### Examples

```bash
# Monthly total (default)
npx @subtrack-org/subtrack payment

# Yearly total
npx @subtrack-org/subtrack payment yearly

# Weekly total in JPY
npx @subtrack-org/subtrack payment weekly --currency JPY

# Include LLM API usage costs
npx @subtrack-org/subtrack payment monthly --api

# API costs in a specific currency
npx @subtrack-org/subtrack payment monthly --api --currency JPY

# Group by payment method
npx @subtrack-org/subtrack payment --method

# JSON output
npx @subtrack-org/subtrack payment --json
```

When `--currency` is used, the total is displayed as a single amount in the target currency. Without it, totals are grouped by currency.

When `--api` is used, API usage costs for the current period are fetched from the `llm_usage` table and added to the subscription totals. API costs are stored in USD cents and are shown both individually and as part of the grand total.

If a currency has no embedded exchange rate, that amount stays in its original currency instead of being converted.

### `expense`

Records everyday spending separately from subscriptions. A day is stored as one summary row with a JSON array of line items; each item has its own amount, currency, category, payment method, and optional note. Multiple items can be added to the same day.

#### `expense add [options]`

Adds one or more items to a day. With no flags on a terminal, it prompts for amount, currency, category, method, and note, then asks whether to add another item. Scripted use requires at least `--amount`.

| Option | Description |
|--------|-------------|
| `--date <YYYY-MM-DD>` | Day to update (default: today) |
| `--amount <number>` | Amount in major currency units, `> 0` and at most `99,999,999` |
| `--currency <C>` | Three-letter currency code (default: `defaultCurrency` from config) |
| `--category <name>` | Free-form category, stored lowercase (default: `other`) |
| `--method <m>` | One of `cash`, `card`, `bank`, `other` (default: `other`) |
| `--note <text>` | Optional note |

Common category suggestions: `food`, `transport`, `daily`, `shopping`, `entertainment`, `utilities`, `health`, `other`. Categories are not a fixed list.

#### `expense list [options]`

Lists day summaries. Defaults to today; with `--from`/`--to` it lists a closed date range.

| Option | Description |
|--------|-------------|
| `--date <YYYY-MM-DD>` | Show one date |
| `--from <YYYY-MM-DD>` | Inclusive start date |
| `--to <YYYY-MM-DD>` | Inclusive end date |
| `--all` | Ignore the date filter and show every recorded day |
| `-j, --json` | Output as JSON |

#### `expense total [options]`

Aggregates item amounts for a period. Without `--currency`, totals and groups are reported per source currency.

| Option | Description |
|--------|-------------|
| `--month <YYYY-MM>` | Month to summarize (default: current month) |
| `--from <YYYY-MM-DD>` | Inclusive start date (overrides `--month`) |
| `--to <YYYY-MM-DD>` | Inclusive end date (overrides `--month`) |
| `--group <category\|method\|day>` | Grouping for the breakdown (default: `category`) |
| `--currency <C>` | Convert every total to one currency using bundled FX rates |
| `-j, --json` | Output as JSON |

#### `expense delete <date|id>... [--force]`

Deletes whole day summaries. Accepts a date (`YYYY-MM-DD`) or the numeric day ID shown in `expense list`. Interactive runs prompt for confirmation unless `--force` is given.

#### `expense item delete <date|id> <item-id>`

Deletes one line item. Removing the last item also removes the now-empty day.

#### `expense item edit <date|id> <item-id> [options]`

Edits one line item. Only supplied fields change.

| Option | Description |
|--------|-------------|
| `--amount <number>` | New amount |
| `--currency <C>` | New currency code |
| `--category <name>` | New category |
| `--method <m>` | New payment method |
| `--note <text>` | New note |
| `--clear-note` | Remove the existing note |

#### Examples

```bash
# Add a lunch and a train ticket to today
npx @subtrack-org/subtrack expense add --amount 1200 --currency JPY --category food --method cash --note ramen
npx @subtrack-org/subtrack expense add --amount 300 --currency JPY --category transport --method card

# Interactive: add several items to a specific date
npx @subtrack-org/subtrack expense add --date 2026-11-23

# List all days in a range as JSON
npx @subtrack-org/subtrack expense list --from 2026-11-01 --to 2026-11-30 --json

# Monthly totals by payment method, converted to USD
npx @subtrack-org/subtrack expense total --month 2026-11 --group method --currency USD

# Fix an item and delete another
npx @subtrack-org/subtrack expense item edit 2026-11-23 1 --amount 1500 --clear-note
npx @subtrack-org/subtrack expense item delete 2026-11-23 2

# Delete a whole day without confirmation
npx @subtrack-org/subtrack expense delete 2026-11-23 --force
```

### `summary`

Shows a summary of all subscriptions including:

- Total number of subscriptions
- Most expensive subscription per currency (raw prices are never compared across currencies)
- Monthly spending by currency
- Monthly spending by tag (sorted by cost)

When every subscription uses the same currency, the headline is `Most expensive:`. With mixed currencies it becomes `Most expensive by currency:` so a ¥250 yearly plan is never ranked against a $15.99 monthly plan. In JSON, the single-currency form uses `mostExpensive`; the mixed form uses `mostExpensiveByCurrency`.

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |

#### Example

```bash
npx @subtrack-org/subtrack summary

# JSON output
npx @subtrack-org/subtrack summary --json
```

Output:

```
Total subscriptions:  5
Most expensive by currency:
  JPY  AWS (¥4,940/month)
  USD  Adobe ($50.00/month)

Monthly by currency:
  JPY    ¥4,940
  USD    $85.00

Monthly by tag:
  hosting           $50.00/month (1 sub)
  video             $47.00/month (3 subs)
  ...
```

### `analytics`

Shows detailed subscription analytics, including a status breakdown (active/paused/cancelled/archived), monthly spending by currency and tag, and budget tracking if a monthly budget has been configured.

| Option | Description |
|--------|-------------|
| `-c, --currency <C>` | Convert all prices to target currency |
| `--period <period>` | Period: `monthly`, `yearly` (default: `monthly`) |
| `-j, --json` | Output as JSON |

#### Example

```bash
npx @subtrack-org/subtrack analytics

# Yearly analytics converted to JPY
npx @subtrack-org/subtrack analytics --period yearly --currency JPY

# JSON output
npx @subtrack-org/subtrack analytics --json
```

Output:

```
Subscription Analytics

Overview:
  Total subscriptions:  5
  Status breakdown:
    active: 4
    paused: 1
  Most expensive by currency:
    JPY  AWS (¥4,940/month)
    USD  Adobe ($50.00/month)

Monthly spending:
  JPY    ¥4,940
  USD    $85.00
  ──────────────────────────────
  Budget:     $500.00
  Remaining:  $415.00

Monthly by tag:
  hosting           $50.00/month (1 sub)
  video             $47.00/month (3 subs)
  ...
```

With `--period yearly`, the same tag lines use `/year`. As with `summary`, mixed currencies are never ranked against each other: the overview lists one most-expensive subscription per currency. The budget display requires a monthly budget set via `npx @subtrack-org/subtrack config set monthlyBudget <amount>`.

### `budget`

Shows spending vs a configured budget and detects budget overruns. Supports a single monthly/yearly budget, or multiple named budgets from config.

| Option | Description |
|--------|-------------|
| `--check` | Exit with code 1 when over budget (for cron/scripts) |
| `--period <monthly\|yearly>` | Comparison period (default: `monthly`) |
| `-c, --currency <code>` | Convert all prices to target currency |
| `--name <name>` | Compare against a named budget from `config budgets` |
| `-j, --json` | Output as JSON |

Budgets are configured via `config set`:

```bash
# Monthly budget
npx @subtrack-org/subtrack config set monthlyBudget 5000
npx @subtrack-org/subtrack budget

# Yearly budget
npx @subtrack-org/subtrack config set yearlyBudget 60000
npx @subtrack-org/subtrack budget --period yearly --check

# Named budget (JSON array — amount, currency, optional period/categories)
npx @subtrack-org/subtrack config set budgets '[{"name":"streaming","amount":3000,"currency":"JPY","categories":["video","music"]}]'
npx @subtrack-org/subtrack budget --name streaming

# Convert everything for a fair comparison
npx @subtrack-org/subtrack budget --currency USD
```

Named budgets filter subscriptions by their tags when `categories` is set, and can use their own period (`monthly` or `yearly`). `--check` is useful in cron scripts: it sets the exit code to 1 when spending exceeds the budget.

### `report`

Shows a yearly subscription report: total spending, monthly bar chart (single currency), top subscriptions by yearly cost, subscriptions added/cancelled during the year, price changes, and budget comparison.

| Option | Description |
|--------|-------------|
| `--year <year>` | Target year (default: current year) |
| `-c, --currency <code>` | Convert all prices to target currency |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack report
npx @subtrack-org/subtrack report --year 2025
npx @subtrack-org/subtrack report --currency USD
npx @subtrack-org/subtrack report --json
```

The monthly chart requires a single currency — use `--currency` to convert. Without conversion, totals are reported per currency in `byCurrency` and the top-level JSON `total` is `null` rather than a meaningless cross-currency sum. Cancelled subscriptions are counted only until their contract end date. The report compares yearly spending against `yearlyBudget` when configured.

### `yearly`

Shows annual spending for a year, optionally converted to one currency. A thin alias of `npx @subtrack-org/subtrack report`.

| Option | Description |
|--------|-------------|
| `--year <yyyy>` | Target year (default: current year) |
| `-c, --currency <C>` | Convert all prices to target currency |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack yearly
npx @subtrack-org/subtrack yearly --year 2026
npx @subtrack-org/subtrack yearly --year 2026 --currency JPY --json
```

### `forecast`

Projects subscription spending over a given number of months. Supports what-if scenarios (cancelling or adding hypothetical subscriptions) and currency conversion.

| Option | Description |
|--------|-------------|
| `--months <n>` | Number of months to forecast (default: 12) |
| `-c, --currency <C>` | Convert all prices to target currency |
| `--cancel <names>` | Comma-separated subscription names to exclude |
| `--addName <name>` | Hypothetical subscription name to add |
| `--addPrice <price>` | Hypothetical subscription price |
| `--addCurrency <C>` | Hypothetical subscription currency |
| `--addCycle <cycle>` | Hypothetical subscription cycle |
| `-j, --json` | Output as JSON |

```bash
# Basic 12-month forecast
npx @subtrack-org/subtrack forecast

# 6-month forecast in JPY
npx @subtrack-org/subtrack forecast --months 6 --currency JPY

# What if I cancel Netflix?
npx @subtrack-org/subtrack forecast --cancel Netflix

# What if I add a new service?
npx @subtrack-org/subtrack forecast --addName "New Service" --addPrice 1500 --addCurrency JPY --addCycle monthly
```

### `timeline`

Shows a monthly spending timeline with an ASCII bar chart. Useful for visualizing spending trends over time.

| Option | Description |
|--------|-------------|
| `--months <n>` | Number of months to display (default: 12) |
| `-c, --categories` | Show breakdown by category (first tag) |
| `--currency <C>` | Convert all prices to target currency |
| `-j, --json` | Output as JSON |

Without `--currency`, each currency gets its own chart and is never summed with another currency. With `--currency`, rows that cannot be converted are excluded and a warning is printed.

```bash
# 12-month spending timeline
npx @subtrack-org/subtrack timeline

# 6-month timeline with category breakdown
npx @subtrack-org/subtrack timeline --months 6 --categories

# Convert everything to USD
npx @subtrack-org/subtrack timeline --currency USD

# JSON output
npx @subtrack-org/subtrack timeline --json
```

### `compare`

Compares subscription spending between the current period and the previous period. Useful for understanding how your costs have changed over time.

| Argument | Description |
|----------|-------------|
| `[period]` | Period: `monthly` (default), `quarterly`, `yearly` |

| Option | Description |
|--------|-------------|
| `-c, --currency <C>` | Convert all prices to target currency |
| `-a, --api` | Include LLM API usage costs |

```bash
# Compare current month vs previous month
npx @subtrack-org/subtrack compare

# Compare current quarter vs previous quarter
npx @subtrack-org/subtrack compare quarterly

# With currency conversion and API costs
npx @subtrack-org/subtrack compare monthly --currency JPY --api
```

### `optimize`

Analyzes your subscriptions for cost optimization opportunities. Detects potential savings from cycle changes, duplicate subscriptions, inactive subscriptions, and cancelled subscription waste.

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |
| `--min-savings <amount>` | Minimum yearly savings to show (default: 0) |
| `-c, --currency <C>` | Convert all prices to target currency |
| `--discount-rate <percent>` | Assumed yearly discount rate for annual plans (default: 15) |
| `--exclude <names>` | Comma-separated subscription names to exclude from analysis |

Without `--currency`, savings are reported per currency and never summed across currencies. `--min-savings` requires `--currency` when subscriptions use more than one currency.

```bash
# Show all optimization suggestions
npx @subtrack-org/subtrack optimize

# Only show suggestions saving at least $100/year
npx @subtrack-org/subtrack optimize --min-savings 100

# JSON output
npx @subtrack-org/subtrack optimize --json

# Show savings in JPY, assuming 10% annual discount
npx @subtrack-org/subtrack optimize --currency JPY --discount-rate 10

# Skip subscriptions you can't cancel
npx @subtrack-org/subtrack optimize --exclude "GitHub Copilot,Adobe CC"
```

### `calendar`

Displays a monthly calendar with billing days marked. Shows which subscriptions bill on which day.

| Option | Description |
|--------|-------------|
| `--month <n>` | Month (1–12, default: current) |
| `--year <yyyy>` | Year (default: current) |
| `-c, --currency <C>` | Convert all prices to target currency |
| `-j, --json` | Output as JSON |

```bash
# Show current month calendar
npx @subtrack-org/subtrack calendar

# Show a specific month
npx @subtrack-org/subtrack calendar --month 12 --year 2026

# Convert amounts to JPY
npx @subtrack-org/subtrack calendar --currency JPY

# JSON output
npx @subtrack-org/subtrack calendar --json
```

## Organization & discovery

Tags, search, profiles, templates, and duplicate handling.

### `tags <taglist...>`

Filters and displays subscriptions that have **all** specified tags (AND logic).

#### Examples

```bash
# Subscriptions tagged with "music"
npx @subtrack-org/subtrack tags music

# Subscriptions tagged with both "music" AND "video"
npx @subtrack-org/subtrack tags music video

# Subscriptions tagged with "entertainment", "video", and "kids"
npx @subtrack-org/subtrack tags entertainment video kids
```

### `tag`

Manages tags with the following subcommands:

#### `tag list`

Lists all tags with their subscription count.

```bash
# List all tags
npx @subtrack-org/subtrack tag list
```

#### `tag rename <old> <new>`

Renames a tag. If the new name already exists, the old tag is merged into it.

```bash
npx @subtrack-org/subtrack tag rename entertainment fun
```

#### `tag delete <name>`

Deletes a tag and removes its associations from subscriptions.

```bash
npx @subtrack-org/subtrack tag delete fun
```

#### `tag prune`

Removes orphaned tags (tags not associated with any subscription).

```bash
npx @subtrack-org/subtrack tag prune
```

#### `tag merge <source> <target>`

Merges a source tag into a target tag. All subscriptions tagged with the source tag are reassigned to the target tag, and the source tag is deleted. If the target tag doesn't exist, it's created.

```bash
npx @subtrack-org/subtrack tag merge entertainment fun
```

### `search`

Searches subscriptions by name, notes, or tags. Useful for quickly finding subscriptions without scrolling through the full list.

| Option | Description |
|--------|-------------|
| `[query]` | Search query (required to return results — without it the command does nothing) |
| `--names` | Search in names only |
| `--notes` | Search in notes only |
| `--tags` | Search in tags only |
| `-j, --json` | Output as JSON |

#### Examples

```bash
# Search by keyword
npx @subtrack-org/subtrack search netflix

# Search in notes only
npx @subtrack-org/subtrack search "family plan" --notes

# JSON output
npx @subtrack-org/subtrack search aws --json
```

### `trial`

Track free trial periods and set reminders before they expire.

#### `trial add`

| Option | Description |
|--------|-------------|
| `--name <name>` | Trial name |
| `--expires-at <YYYY-MM-DD>` | Expiration date |
| `--price <price>` | Price after trial ends |
| `--currency <C>` | Currency |
| `--cycle <cycle>` | Billing cycle |
| `--notes <text>` | Notes |

#### `trial list`

Lists all tracked trial periods.

#### `trial expiring [days]`

Shows trials expiring within the given number of days (default: 7).

#### `trial delete [ids...]`

Deletes trial entries (one or more IDs; batch deletion with multiple IDs).

```bash
# Add a trial
npx @subtrack-org/subtrack trial add \
  --name "Spotify Premium" \
  --expires-at 2026-08-01 \
  --price 980 \
  --currency JPY \
  --cycle monthly

# List all trials
npx @subtrack-org/subtrack trial list

# Trials expiring within 7 days
npx @subtrack-org/subtrack trial expiring

# Trials expiring within 30 days
npx @subtrack-org/subtrack trial expiring 30

# Delete trials by ID
npx @subtrack-org/subtrack trial delete 1 2
```

### `profile`

Save and switch between subscription filter profiles. Each profile stores a set of filters (tags, status, payment method) that can be activated to temporarily filter all views.

#### `profile save <name>`

| Option | Description |
|--------|-------------|
| `--tag <name>` | Filter by tag (repeatable or comma-separated) |
| `--status <status>` | Filter by status |
| `--payment-method <method>` | Filter by payment method |

#### `profile switch <name>`

Activates a saved profile. All list, payment, and summary commands will only show matching subscriptions.

#### `profile list`

Lists all saved profiles.

#### `profile show [name]`

Shows the details of a saved profile (or the active one if no name given).

#### `profile delete <name>`

Deletes a saved profile.

```bash
# Save a profile for work subscriptions
npx @subtrack-org/subtrack profile save work --tag work --status active

# Switch to the work profile
npx @subtrack-org/subtrack profile switch work

# List all profiles
npx @subtrack-org/subtrack profile list

# Show active profile details
npx @subtrack-org/subtrack profile show

# Delete a profile
npx @subtrack-org/subtrack profile delete work
```

### `dedupe`

Detects duplicate subscriptions by name similarity (Levenshtein distance on normalized names, default threshold 0.8). Pairs sharing the same vendor URL are boosted to a 0.9 score.

| Option | Description |
|--------|-------------|
| `--threshold <0-1>` | Similarity threshold (default: `0.8`) |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack dedupe
npx @subtrack-org/subtrack dedupe --threshold 0.7
npx @subtrack-org/subtrack dedupe --json

# Merge a duplicate into the keeper (prices, tags, history preserved)
npx @subtrack-org/subtrack dedupe merge <keepId> <removeId>
```

`dedupe merge` moves the removed subscription's price history and tags onto the kept one and deletes the duplicate. Cancelled subscriptions are excluded from detection.

### `template`

Manages reusable subscription templates. Templates are stored in `config.json` and can be listed, added, edited, deleted, or used to create a subscription.

| Subcommand | Description |
|------------|-------------|
| `list` | List all templates |
| `add <name>` | Create a new template |
| `edit <name>` | Update an existing template |
| `delete <name>` | Delete a template |
| `use <name>` | Create a subscription from a template |

#### `template add <name>` / `template edit <name>`

| Option | Description |
|--------|-------------|
| `<name>` | Template name (required) |
| `--price <n>` | Price in major currency units (for example, `9.99`) |
| `--currency <C>` | Currency code |
| `--cycle <cycle>` | Billing cycle |
| `--tags <tags>` | Comma-separated tags |
| `--billingDay <n>` | Billing day of month (1–31) |
| `--notes <text>` | Notes |
| `--paymentMethod <method>` | Payment method |
| `--vendorName <name>` | Vendor name |
| `--vendorUrl <url>` | Vendor URL |
| `--planTier <tier>` | Plan tier |
| `--autoRenewal` | Enable automatic renewal |

#### `template use <name>`

| Option | Description |
|--------|-------------|
| `<name>` | Template name (required) |
| `--price <n>` | Override price |
| `--currency <C>` | Override currency |
| `--cycle <cycle>` | Override billing cycle |
| `--tags <tags>` | Override tags (comma-separated) |

```bash
npx @subtrack-org/subtrack template add spotify --price 980 --currency JPY --cycle monthly --tags music
npx @subtrack-org/subtrack template list
npx @subtrack-org/subtrack template use spotify
npx @subtrack-org/subtrack template use spotify --price 1080
npx @subtrack-org/subtrack template edit spotify --price 1080
npx @subtrack-org/subtrack template delete spotify
```

### `suggest`

Manages subscription suggestions — candidates imported from receipts with `receipt`.

| Subcommand | Description |
|------------|-------------|
| `list` | List pending suggestions |
| `view [id]` | Show full details of a suggestion (id prompted on a terminal) |
| `add [id]` | Add a suggestion as a subscription (id prompted on a terminal) |
| `dismiss [id]` | Dismiss one suggestion (prompted on a terminal), or all with `--all` |

#### `suggest list`

| Option | Description |
|--------|-------------|
| `--all` | Show all suggestions (including dismissed/added) |
| `-j, --json` | Output as JSON |

#### `suggest dismiss [id]`

| Option | Description |
|--------|-------------|
| `[id]` | Suggestion ID (required, or use `--all`) |
| `--all` | Dismiss all pending suggestions |

```bash
# List pending suggestions
npx @subtrack-org/subtrack suggest list

# Inspect one suggestion
npx @subtrack-org/subtrack suggest view 3

# Accept a suggestion
npx @subtrack-org/subtrack suggest add 3

# Dismiss one, or all
npx @subtrack-org/subtrack suggest dismiss 3
npx @subtrack-org/subtrack suggest dismiss --all
```

## Data & safety

Import, export, backups, integrity checks, and history.

### `import <file>`

Imports subscriptions from a CSV file. The CSV must have a header row with `name,cycle,tags,price,currency` (an optional `notes` column is also accepted). CSVs produced by `npx @subtrack-org/subtrack export csv` can be imported as-is (extra columns such as `status`, `billing_day`, `payment_method`, and contract fields are preserved).

| Argument | Description |
|----------|-------------|
| `<file>` | Path to the CSV file |
| `--dry-run` | Validate rows without importing |
| `--deduplicate` | Skip rows whose name already exists |

#### CSV format

```
name,cycle,tags,price,currency
Netflix,monthly,video;entertainment,1980,JPY
GitHub Copilot,monthly,development,10,USD
AWS,monthly,cloud;hosting,50,USD
```

- Tags are separated by `;` (semicolon) in the CSV
- Price is a non-negative number in major currency units
- Currency is an ISO 4217 code
- Cycle must be one of: weekly, bi-weekly, monthly, quarterly, semi-annual, yearly, or `Nd` for a custom day count (e.g. `3d`, 1–365)
- Optional columns recognised by name: `status`, `notes`, `billing_day` (1–31), `payment_method`, `contract_start`, `contract_end`, `auto_renewal`, `vendor_name`, `vendor_url`, `plan_tier`, `discount_amount`, `discount_type`

#### Examples

```bash
# Import from file
npx @subtrack-org/subtrack import subscriptions.csv

# Dry-run: validate without importing
npx @subtrack-org/subtrack import subscriptions.csv --dry-run
```

### `export <format>`

Exports subscriptions to the specified format.

| Argument | Description |
|----------|-------------|
| `<format>` | Export format: `csv`, `json`, `md`, `excel`, `ics` |

| Option | Description |
|--------|-------------|
| `-c, --currency <C>` | Convert all prices to the given currency before exporting |
| `--tags <tags>` | Filter by comma-separated tags before exporting |
| `--status <status>` | Filter by status (comma-separated: `active`, `paused`, `cancelled`) |
| `-o, --output <path>` | Write to file instead of stdout |

#### Examples

```bash
# Export as CSV
npx @subtrack-org/subtrack export csv

# Export as JSON
npx @subtrack-org/subtrack export json

# Export as Markdown
npx @subtrack-org/subtrack export md

# Export as Excel (.xlsx)
npx @subtrack-org/subtrack export excel

# Export as iCalendar (.ics) — importable into calendar apps
npx @subtrack-org/subtrack export ics

# Export only tagged subscriptions, converted to JPY
npx @subtrack-org/subtrack export csv --tags music,video --currency JPY

# Write to a file instead of stdout
npx @subtrack-org/subtrack export csv --output subscriptions.csv
```

### `backup [destination]`

Creates a timestamped gzip-compressed backup of the SQLite database. The backup filename follows the format `subtrack_YYYYMMDD_HHmmss.db.gz`.

If no destination is specified, backups are saved to `~/.config/subtrack/backups/` (created automatically). Backups use exclusive file creation and will never overwrite existing files.

| Option | Description |
|--------|-------------|
| `-e, --encrypt` | Encrypt the backup using AES-256-GCM with your database encryption key |

Encrypted backups use the `.db.enc` extension and require the same derived key material to restore (either the same `.key` file, or the same passphrase **and** the persisted `.key.salt` / `.key.kdf` files). Backups made with an older work factor are still restorable.

#### Examples

```bash
# Backup to default directory (~/.config/subtrack/backups/)
npx @subtrack-org/subtrack backup

# Backup to a specific directory
npx @subtrack-org/subtrack backup ~/backups

# Backup to current directory
npx @subtrack-org/subtrack backup .

# Create an encrypted backup
npx @subtrack-org/subtrack backup --encrypt
```

### `restore [file]`

Restores the database from a backup file. Pass `--force` to proceed — without it the command takes no action and the current database is left unchanged.

Before restoring, the current database is automatically backed up as a safety measure (timestamped with `_before_restore.db.enc` suffix, encrypted).

Each backup has a SHA-256 hash sidecar file (`<backup>.sha256`) for integrity verification. The restore command checks this hash before proceeding and warns if it doesn't match.

| Option | Description |
|--------|-------------|
| `-f, --force` | Skip confirmation prompt and hash check warnings |
| `--dir <dir>` | Directory to scan for backup files |

#### Examples

```bash
# Restore from a specific file (confirmation step skipped)
npx @subtrack-org/subtrack restore ~/backups/subtrack_20260617_143000.db.gz --force
```

### `history`

View price change history for subscriptions. Supports filtering by ID, showing all changes, or viewing recent activity.

| Option | Description |
|--------|-------------|
| `[id]` | Subscription ID to view history for |
| `--all` | Show all price changes across all subscriptions |
| `--days <n>` | Filter to recent N days (use with `--all`) |
| `-j, --json` | Output as JSON |

```bash
# View history for a specific subscription
npx @subtrack-org/subtrack history 3

# View all price changes
npx @subtrack-org/subtrack history --all

# Recent changes in the last 30 days
npx @subtrack-org/subtrack history --all --days 30

# JSON output
npx @subtrack-org/subtrack history --all --json
```

### `changes`

Shows audit-log changes to subscriptions. Filter by subscription ID or date range.

| Option | Description |
|--------|-------------|
| `--id <n>` | Filter by subscription ID |
| `--from <YYYY-MM-DD>` | Start date (inclusive) |
| `--to <YYYY-MM-DD>` | End date (inclusive) |
| `--limit <n>` | Max entries to show |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack changes --from 2026-01-01 --to 2026-12-31
npx @subtrack-org/subtrack changes --id 3 --json
```

### `audit`

View and manage the audit log. All mutating operations (add, edit, delete, clone, archive, import, etc.) are recorded in an audit trail.

#### `audit list`

| Option | Description |
|--------|-------------|
| `--action <action>` | Filter by action type |
| `--limit <n>` | Max entries (default: 50) |
| `--from <YYYY-MM-DD>` | Start date |
| `--to <YYYY-MM-DD>` | End date |
| `-j, --json` | Output as JSON |

```bash
# Show last 50 audit entries
npx @subtrack-org/subtrack audit list

# Filter by action type
npx @subtrack-org/subtrack audit list --action subscription.delete

# Filter by date range
npx @subtrack-org/subtrack audit list --from 2026-01-01 --to 2026-06-30

# JSON output
npx @subtrack-org/subtrack audit list --json
```

#### `audit prune`

Removes old audit log entries to save space.

| Option | Description |
|--------|-------------|
| `--days <n>` | Delete entries older than N days (default: 90) |
| `-f, --force` | Skip confirmation |
| `-j, --json` | Output as JSON |

```bash
# Prune entries older than 90 days
npx @subtrack-org/subtrack audit prune

# Prune entries older than 30 days
npx @subtrack-org/subtrack audit prune --days 30
```

### `maintenance`

Run database maintenance operations: integrity check and VACUUM.

| Option | Description |
|--------|-------------|
| `--vacuum` | Run VACUUM to reclaim disk space (not run by default) |
| `--check` | Run integrity check (default: true) |
| `-j, --json` | Output as JSON |

```bash
# Default: integrity check only
npx @subtrack-org/subtrack maintenance

# Run VACUUM to reclaim space
npx @subtrack-org/subtrack maintenance --vacuum

# JSON output
npx @subtrack-org/subtrack maintenance --json
```

#### `maintenance rekey-kdf`

Re-encrypt a passphrase-protected database and config from any older scrypt work factor (Legacy `N=2^17`, marker `1`; Fast `N=2^15`, marker `2`) to the Balanced default (`N=2^14`, marker `3`). A timestamped safety backup is created before the marker changes, and older backups stay restorable. Re-running on an already-Balanced install is a no-op. Key-file installs do not use a KDF and are rejected.

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack maintenance rekey-kdf
npx @subtrack-org/subtrack maintenance rekey-kdf --json
```

### `cleanup`

One-command database cleanup: runs integrity check, VACUUM, prunes old audit entries and orphaned tags.

| Option | Description |
|--------|-------------|
| `--vacuum` | Run VACUUM (default: `true`) |
| `--audit-days <n>` | Prune audit entries older than N days (default: 90) |
| `-j, --json` | Output as JSON |

VACUUM runs by default and cannot be turned off — use `npx @subtrack-org/subtrack maintenance` if you only want an integrity check.

```bash
# Full cleanup with defaults
npx @subtrack-org/subtrack cleanup

# Keep 30 days of audit history
npx @subtrack-org/subtrack cleanup --audit-days 30

# JSON output
npx @subtrack-org/subtrack cleanup --json
```

### `check`

Checks subscription data integrity (duplicate IDs, orphaned tags, invalid prices/cycles, missing links). `--strict` exits with code 1 when problems are found.

| Option | Description |
|--------|-------------|
| `--strict` | Exit with code 1 when problems are found |
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack check
npx @subtrack-org/subtrack check --strict
npx @subtrack-org/subtrack check --json
```

### `stats`

Shows database statistics: subscription counts by status, tag count, trial count, usage entry count, database file size, and per-currency price ranges.

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |

Price ranges are reported separately for each currency; `--json` exposes them as `priceRanges`.

```bash
npx @subtrack-org/subtrack stats

# JSON output
npx @subtrack-org/subtrack stats --json
```

### `currency`

Lists all 37 supported currencies with their display names.

| Option | Description |
|--------|-------------|
| `-j, --json` | Output as JSON |

```bash
npx @subtrack-org/subtrack currency

# JSON output — useful for scripting
npx @subtrack-org/subtrack currency --json
```

## Automation & integrations

LLM usage tracking, notifications, receipts, and MCP.

### `usage`

Tracks LLM API usage costs. Costs are supplied explicitly; there is no network pricing lookup.

#### `usage add`

Records an LLM API usage entry. Flags supply any field; on a terminal, omitted values (provider, model, cost, tokens, date, description) are prompted for. In a non-TTY session `--provider`, `--model`, and `--cost` are required.

| Option | Description |
|--------|-------------|
| `--provider <name>` | Provider: `openai`, `anthropic`, `google-ai`, `mistral`, `groq`, `together`, `deepseek`, `cohere`, or custom |
| `--model <name>` | Model name (e.g. `gpt-4o`, `claude-3-opus-20240229`) |
| `--input-tokens <n>` | Input token count |
| `--output-tokens <n>` | Output token count |
| `--date <YYYY-MM-DD>` | Date of usage (default: today) |
| `--description <text>` | Optional description |
| `--cost <amount>` | Total cost in USD (e.g. `0.50` for 50 cents); required in non-interactive mode |

```bash
# Non-interactive (--cost is required)
npx @subtrack-org/subtrack usage add \
  --provider openai \
  --model gpt-4o \
  --input-tokens 500 \
  --output-tokens 200 \
  --cost 0.15 \
  --date 2026-06-19 \
  --description "Chat completion"

# Interactive: omit fields to be prompted
npx @subtrack-org/subtrack usage add
```

Cost is not fetched or calculated automatically. In interactive mode, omitting `--cost` prompts for a USD amount; in non-interactive mode it fails with an error telling you to pass `--cost`.

#### `usage list`

Lists LLM API usage entries with optional filtering.

| Option | Description |
|--------|-------------|
| `--provider <name>` | Filter by provider |
| `--from <YYYY-MM-DD>` | Start date (inclusive) |
| `--to <YYYY-MM-DD>` | End date (inclusive) |
| `--limit <n>` | Max entries to show (default: 100) |
| `--offset <n>` | Skip the first N entries (for paging) |
| `-j, --json` | Output as JSON |

```bash
# List all entries
npx @subtrack-org/subtrack usage list

# Filter by provider and date range
npx @subtrack-org/subtrack usage list --provider openai --from 2026-01-01 --to 2026-06-30

# Page through entries
npx @subtrack-org/subtrack usage list --limit 50 --offset 100

# JSON output
npx @subtrack-org/subtrack usage list --json
```

Shows up to 100 entries by default (configurable with `--limit`) with provider, model, token counts, cost, date, and description. Displays a total cost at the bottom.

#### `usage edit`

Updates fields of an existing LLM API usage entry. Only the fields you pass as flags are changed; everything else is left untouched.

| Option | Description |
|--------|-------------|
| `<id>` | Entry ID to edit (required) |
| `--provider <name>` | New provider name |
| `--model <name>` | New model name |
| `--input-tokens <n>` | New input token count |
| `--output-tokens <n>` | New output token count |
| `--date <YYYY-MM-DD>` | New date |
| `--description <text>` | New description (empty string clears it) |
| `--cost <USD>` | New total cost in USD (e.g. `0.50` for 50 cents) |

```bash
# Fix the cost of entry 3
npx @subtrack-org/subtrack usage edit 3 --cost 0.75

# Update model and tokens
npx @subtrack-org/subtrack usage edit 5 --model gpt-4o-mini --input-tokens 500 --output-tokens 250

# Clear the description
npx @subtrack-org/subtrack usage edit 7 --description ""
```

#### `usage delete`

Deletes one or more usage entries by ID in a single batch.

```bash
npx @subtrack-org/subtrack usage delete 3 5 7
```

#### `usage import`

Imports LLM API usage from JSONL or JSON response log files. Supports importing from provider API response formats (e.g. OpenAI, Anthropic) by parsing token usage from the response body. If `~/.config/subtrack/litellm_cache.json` exists, it is used to calculate costs from token counts; no pricing data is fetched over the network. Entries without a known cost are skipped with a warning.

| Option | Description |
|--------|-------------|
| `<file>` | JSONL/JSON file to import (use `-` for stdin) |
| `--dryRun` | Validate without importing |

Input size protections:
- **File import**: max 50 MB
- **Stdin import**: max 10 MB
- Exceeding these limits will abort with an error message

```bash
# Import from a JSONL file
npx @subtrack-org/subtrack usage import ./openai-responses.jsonl

# Import from stdin
cat responses.jsonl | npx @subtrack-org/subtrack usage import -

# Dry-run to validate
npx @subtrack-org/subtrack usage import ./responses.jsonl --dryRun
```

#### `usage refresh`

Checks for known local CLI usage sources (OpenCode, Claude Code, Codex CLI, Cursor, Copilot CLI, and Windsurf). The current implementation only reports source availability and prints `No new usage entries found`; it does not import entries or download pricing data.

```bash
npx @subtrack-org/subtrack usage refresh
```

#### `usage total`

Shows aggregated LLM API usage for a given period: cost broken down by provider and by model, plus total input/output tokens.

| Option | Description |
|--------|-------------|
| `--from <YYYY-MM-DD>` | Start date (inclusive) |
| `--to <YYYY-MM-DD>` | End date (inclusive) |
| `--period <period>` | Period: `monthly`, `quarterly`, `yearly` (default: `monthly`) |
| `-j, --json` | Output as JSON |

When neither `--from`/`--to` nor `--period` is specified, defaults to the current month. The JSON output includes `total` (cost in USD cents), `tokens` (`inputTokens`/`outputTokens`), `byProvider`, and `byModel` (per-model cost and token totals).

```bash
# Current month total
npx @subtrack-org/subtrack usage total

# Specific date range
npx @subtrack-org/subtrack usage total --from 2026-01-01 --to 2026-06-30

# Yearly total with provider breakdown
npx @subtrack-org/subtrack usage total --period yearly

# JSON output
npx @subtrack-org/subtrack usage total --json
```

### `notify`

Sends a notification for upcoming bills (OS desktop by default). Supports dry-run mode to preview without notifying, and JSON output for scripting.

| Option | Description |
|--------|-------------|
| `--days <n>` | Number of days to look ahead (default: config `notifyDays` or 7) |
| `-c, --channel <name>` | Channel: `os`, `slack`, `webhook` (default: config `notifyChannels` or `os`) |
| `--dry-run` | Show upcoming bills without sending notification |
| `-j, --json` | Output as JSON |

```bash
# Send notification for bills due in 7 days
npx @subtrack-org/subtrack notify

# Preview without sending
npx @subtrack-org/subtrack notify --dry-run

# Next 30 days
npx @subtrack-org/subtrack notify --days 30

# Send to Slack instead of the desktop
npx @subtrack-org/subtrack notify --channel slack

# JSON output
npx @subtrack-org/subtrack notify --json
```

### `receipt <file>`

Imports subscription candidates from a receipt file. Use `--dryRun` or `--json` for a read-only JSON preview without writing.

| Argument | Description |
|----------|-------------|
| `<file>` | Receipt file path (required) |

| Option | Description |
|--------|-------------|
| `--dryRun` | Parse and print candidates as JSON without writing |
| `-j, --json` | Print candidates as JSON without writing |

```bash
npx @subtrack-org/subtrack receipt receipt.txt --dryRun
```

### `mcp`

Starts a Model Context Protocol (MCP) server over stdio, enabling AI assistants (Claude Desktop, Cursor, etc.) to interact with your subscription data programmatically.

```bash
npx @subtrack-org/subtrack mcp
```

The MCP server exposes 20 tools for subscription management. See the [MCP page](/mcp) for full details, tool reference, and integration examples.

## Settings

Runtime configuration and display preferences.

### `config`

Manages subtrack configuration. Configuration is stored in `~/.config/subtrack/config.json`.

| Subcommand | Description |
|------------|-------------|
| `list` | List all config values |
| `get <key>` | Get a specific config value |
| `set <key> <value>` | Set a config value |
| `reset` | Reset config to defaults |

#### Config keys

| Key | Description | Default |
|-----|-------------|---------|
| `language` | Output language for the common UI (help, menu, prompts, status messages): `en` or `ja` | `en` |
| `logLevel` | Status-message verbosity: `quiet`, `normal`, `verbose` | `normal` |
| `defaultCurrency` | Default currency for display and analytics | `USD` |
| `monthlyBudget` | Monthly spending budget in USD (0 = disabled) | `0` |
| `yearlyBudget` | Yearly spending budget (used by `budget --period yearly` and `report`) | — |
| `budgets` | JSON array of named budgets (see below) | — |
| `theme` | Display theme preset: `default`, `light`, `high-contrast`, `none` | `default` |
| `tableBorderColor` | Table border color override (color name) | theme default |
| `tableHeaderColor` | Table header color override (color name) | theme default |
| `tableZebraColor` | Zebra stripe background color override (color name) | theme default |
| `accentColor` | Accent color override for headings (color name) | theme default |
| `tableZebra` | Zebra striping on/off | `on` |
| `tableMinWidth` | Minimum table width in columns (20–200) | `40` |
| `dateFormat` | Date display format: `iso` or `short` | `iso` |
| `listShowNotes` | Show notes column in `list` by default | `off` |
| `listShowMethod` | Show payment method column in `list` by default | `off` |
| `profiles` | Saved filter profiles (JSON object) | `{}` |
| `activeProfile` | Currently active filter profile name | — |
| `templates` | Reusable subscription templates (JSON object) | `{}` |
| `notifyDays` | Notification look-ahead in days | `7` |
| `notifyChannels` | Comma-separated channels: `os`, `slack`, `webhook` | `os` |
| `slackWebhook` | Slack webhook URL for `slack` notifications | — |
| `webhookUrl` | Generic webhook URL for `webhook` notifications | — |

Named budgets accept a JSON array of entries with `name`, `amount`, `currency`,
and optional `period` (`monthly`/`yearly`) and `categories` (tag filter):

```bash
npx @subtrack-org/subtrack config set budgets \
  '[{"name":"streaming","amount":3000,"currency":"JPY","categories":["video","music"]}]'
```

#### Examples

```bash
# List all config values
npx @subtrack-org/subtrack config list

# Get a specific config value
npx @subtrack-org/subtrack config get defaultCurrency

# Set a monthly budget of $500
npx @subtrack-org/subtrack config set monthlyBudget 500

# Set a yearly budget
npx @subtrack-org/subtrack config set yearlyBudget 60000

# Set default display currency
npx @subtrack-org/subtrack config set defaultCurrency JPY

# Send notifications to both desktop and Slack
npx @subtrack-org/subtrack config set notifyChannels os,slack
npx @subtrack-org/subtrack config set slackWebhook https://hooks.slack.com/services/...

# Switch to the light theme (for light terminal backgrounds)
npx @subtrack-org/subtrack config set theme light

# Override a single color on top of a preset
npx @subtrack-org/subtrack config set accentColor yellow

# Disable zebra striping entirely
npx @subtrack-org/subtrack config set tableZebra off

# Reset all config to defaults
npx @subtrack-org/subtrack config reset
```

The `config set` command validates input (e.g., currency codes must be ISO 4217, budget must be non-negative, channels must be one of `os`/`slack`/`webhook`).

With a terminal attached, bare `npx @subtrack-org/subtrack config` (and the "Configuration" action in the root menu) opens a guided editor: pick a key by name or by typing a filter, then choose or type a value. Empty input keeps the current value, `-` goes back without saving, and `Done` exits. `config list` stays the scriptable listing in every environment. The webhook keys (`slackWebhook`, `webhookUrl`) are deliberately excluded from the editor so secrets are never echoed; set them with `config set`. `budgets` is entered as JSON in the editor.

The `theme` key switches between four presets: `default` (dark backgrounds), `light`, `high-contrast`, and `none` (plain monochrome). Individual color keys (`tableBorderColor`, `tableHeaderColor`, `tableZebraColor`, `accentColor`) override the preset. Valid color names: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray`, and the `bright*` variants.

`dateFormat` controls human-facing dates in `cancel` and `notify` (`short` uses `MM/DD` style); machine-readable output (JSON) always uses ISO 8601. `listShowNotes` / `listShowMethod` enable the notes and payment method columns in `npx @subtrack-org/subtrack list` by default — CLI flags still take precedence.

`language` switches the common UI (help, root menu, prompts and short status messages) between English (`en`) and Japanese (`ja`). Strings outside that surface, including report text and JSON output, keep their original wording. Change it with `npx @subtrack-org/subtrack config set language ja`.

`logLevel` controls status commentary, not data: `normal` (default) keeps status messages but hides progress/debug chatter (e.g. exchange-rate fetching), `quiet` hides status and success messages while keeping results plus warnings/errors, and `verbose` shows everything. Tables, JSON and other command output are never suppressed. Change it with `npx @subtrack-org/subtrack config set logLevel quiet`.

## Scripting notes

- **TTY-aware output.** The `npx @subtrack-org/subtrack vX.Y.Z` header line is printed only when stdout is a terminal. Piped output is plain data with no banner or ANSI escapes, so `npx @subtrack-org/subtrack list | jq` works without extra flags. `-j, --json` and `npx @subtrack-org/subtrack mcp` always suppress the header.
- **Color control.** Colors follow `NO_COLOR`, `FORCE_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE`, and `TERM=dumb`. Override per run with `--no-color` or `--color=auto|always|never`. `--no-color` wins if both are present.
- **Width.** Tables use the terminal width (or `COLUMNS` when set). `--wide` forces the wide layout, which is useful for long names and notes.
- **Interactive prompts.** Prompt flows run when stdin is a terminal (or `SUBTRACK_ASSUME_TTY=1`). Flags always take precedence, and `--json` never prompts. In a non-TTY session the scriptable behavior is unchanged: missing required input exits 0 without prompting (e.g. bare `npx @subtrack-org/subtrack add`, `edit`, `delete`, `restore`, `search`), or the command aborts without changes (e.g. `cancel` without `--force`).
- **Exit codes for automation.** `budget --check` exits 1 when over budget; `check --strict` exits 1 when data problems are found.
- **Diagnostics use stderr.** Errors and warnings are written to stderr; data and success messages go to stdout.
- **Parent commands have useful defaults.** `npx @subtrack-org/subtrack config`, `suggest`, `tag`, `template`, `profile`, and `usage` run their `list` subcommand. Bare `npx @subtrack-org/subtrack forecast` runs a 12-month forecast, and bare `npx @subtrack-org/subtrack search` prints a query hint in non-TTY sessions.
- **Unknown flags fail loudly.** A misspelled option aborts with an error and exit code 1: `npx @subtrack-org/subtrack list --min-pricee 500` → `✖ --min-pricee: Unknown option '--min-pricee'`. Typos are never silently dropped.

