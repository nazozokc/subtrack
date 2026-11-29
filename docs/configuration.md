---
title: Configuration
description: Environment variables and configuration options for subtrack.
---

# Configuration

subtrack follows a **zero-configuration** philosophy. It works out of the box with sensible defaults.

## Environment variables

| Variable | Description | Default |
|----------|-------------|---------|
| `SUBSC_CLI_DB_DIR` | Override the database directory | `~/.config/subtrack` |
| `SUBSC_CLI_DB_PASSPHRASE` | Derive encryption key from a passphrase instead of a key file | none (uses `.key` file) |

### Example usage

```bash
# Use a custom directory for the database
export SUBSC_CLI_DB_DIR=~/project/subtrack-data
npx @subtrack-org/subtrack list

# Or set it per-command
SUBSC_CLI_DB_DIR=/tmp/test-db npx @subtrack-org/subtrack add \
  --name Spotify \
  --price 980 \
  --currency JPY \
  --cycle monthly

# Use a passphrase instead of a key file
export SUBSC_CLI_DB_PASSPHRASE="my-secure-passphrase"
npx @subtrack-org/subtrack list
```

::: tip Separate profiles
Changing `SUBSC_CLI_DB_DIR` lets you maintain separate databases — useful for testing or multi-profile setups.
:::

::: warning Back up your key material
For the auto-generated key, back up `~/.config/subtrack/.key` (and `.key.sha256`). For `SUBSC_CLI_DB_PASSPHRASE`, also back up `.key.salt` and `.key.kdf` — the passphrase alone cannot reproduce the derived key on another machine.
:::

## Database encryption

subtrack automatically encrypts the SQLite database file on disk using **AES-256-GCM**. On first run, a random 256-bit key is generated and stored in:

```text
~/.config/subtrack/.key
```

Alternatively, you can set `SUBSC_CLI_DB_PASSPHRASE` to derive the encryption key from a passphrase (using scrypt key derivation). This is useful for CI environments or when you want to avoid storing a key file. New installs use the balanced `N=2^14` work factor (marker `3`); existing installs keep their current factor so their data and backups stay readable. The derived key is computed once per command.

Passphrase installs still using `N=2^15` (marker `2`) or the legacy `N=2^17` can migrate with `npx @subtrack-org/subtrack maintenance rekey-kdf` (or accept the prompt on the first interactive `add`). It creates a safety backup first; older backups remain restorable.

Backups can also be encrypted with `npx @subtrack-org/subtrack backup --encrypt`.

## Configuration management (`npx @subtrack-org/subtrack config`)

subtrack provides a `config` command to manage runtime settings stored in `~/.config/subtrack/config.json`:

```bash
# List all config values
npx @subtrack-org/subtrack config list

# Get a specific value
npx @subtrack-org/subtrack config get defaultCurrency

# Set a value
npx @subtrack-org/subtrack config set monthlyBudget 500

# Reset all config to defaults
npx @subtrack-org/subtrack config reset
```

See the [Commands reference](/commands#config) for full details.

### Config keys

| Key | Description | Default |
|-----|-------------|---------|
| `defaultCurrency` | Default currency for display and analytics | `USD` |
| `monthlyBudget` | Monthly spending budget in USD (0 = disabled) | `0` |
| `theme` | Display theme preset (`default`, `light`, `high-contrast`, `none`) | `default` |
| `notifyDays` | Default look-ahead days for `npx @subtrack-org/subtrack notify` | `7` |
| `notifyChannels` | Notification channels (comma-separated: `os`, `slack`, `webhook`) | `os` |
| `slackWebhook` | Slack webhook URL for Slack notifications | — |
| `webhookUrl` | Generic webhook URL for notifications | — |
| `yearlyBudget` | Yearly budget target in USD | — |
| `profiles` | Saved filter profiles (stored as JSON object) | `{}` |
| `activeProfile` | Currently active filter profile name | — |
| `templates` | Reusable subscription templates (stored as JSON object) | `{}` |
| `budgets` | Multiple named budgets for budget-vs-actual tracking | — |
| `tableBorderColor` | Table border color override (color name) | theme default |
| `tableHeaderColor` | Table header color override (color name) | theme default |
| `tableZebraColor` | Zebra stripe background color override (color name) | theme default |
| `accentColor` | Accent color override for headings (color name) | theme default |
| `tableZebra` | Enable/disable zebra striping (`on`/`off`) | `on` |
| `tableMinWidth` | Minimum table width in columns (20–200) | `40` |
| `dateFormat` | Date display format (`iso` or `short`) | `iso` |
| `listShowNotes` | Show notes column in `npx @subtrack-org/subtrack list` by default (`on`/`off`) | `off` |
| `listShowMethod` | Show payment method column in `npx @subtrack-org/subtrack list` by default (`on`/`off`) | `off` |

Set values with:

```bash
npx @subtrack-org/subtrack config set notifyDays 3
npx @subtrack-org/subtrack config set defaultCurrency JPY
```

The `config set` command validates input (e.g., currency codes must be ISO 4217, budget must be non-negative).

### Display themes

The `theme` key switches between color presets:

| Preset | Best for |
|--------|----------|
| `default` | Dark terminal backgrounds (default) |
| `light` | Light terminal backgrounds |
| `high-contrast` | Accessibility / high ambient light |
| `none` | Plain monochrome output (piping, screen readers) |

Individual color keys (`tableBorderColor`, `tableHeaderColor`, `tableZebraColor`, `accentColor`) override the preset. Valid color names: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray`, and the `bright*` variants.

```bash
# Switch to the light theme
npx @subtrack-org/subtrack config set theme light

# Or fine-tune a preset
npx @subtrack-org/subtrack config set theme high-contrast
npx @subtrack-org/subtrack config set accentColor yellow

# Disable zebra striping
npx @subtrack-org/subtrack config set tableZebra off
```

## No config file

subtrack does not use configuration files (`.subtrackrc`, `subtrack.json`, etc.). All settings are controlled via the `config` command, environment variables, or CLI flags. This keeps the tool simple and predictable.

## Currency & cycle choices

### Supported currencies (37)

The curated list contains 37 currencies with exchange rates embedded in the binary — view it with `npx @subtrack-org/subtrack currency`. The `--currency` flag accepts any valid ISO 4217 3-letter code; codes without an embedded rate are left unconverted.

```
AED  ARS  AUD  BRL  CAD  CHF  CLP  CNY  COP  CZK
DKK  EGP  EUR  GBP  HKD  HUF  IDR  ILS  INR  JPY
KRW  MXN  MYR  NGN  NOK  NZD  PHP  PLN  SAR  SEK
SGD  THB  TRY  TWD  USD  VND  ZAR
```

View the full list with descriptions using:

```bash
npx @subtrack-org/subtrack currency
```

### Supported billing cycles

```
weekly  bi-weekly  monthly  quarterly  semi-annual  yearly
```

Custom day-based cycles are also supported: use `Nd` (e.g. `3d` for a 3-day trial cycle, 1–365 days) via the `--cycle` flag. Displayed as "every N days".
