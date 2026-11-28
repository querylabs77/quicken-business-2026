<h1 align="center">Quicken Business 2026 - Small Business Finance Manager for Windows 10/11</h1>

<p align="center"><i>Quicken Business 2026 is a Windows desktop finance package for sole proprietors, contractors, and small business operators who need income, expense, invoicing, and tax scheduling in a single register. This page documents requirements, configuration paths, settings, shortcuts, CLI flags, and known Windows issues for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Quicken Business 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://querylabs77.github.io/quicken-business-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#report-comparison">Report Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Quicken Business 2026 consolidates business bookkeeping into one register-driven workspace, then produces P&L reporting and tax-schedule exports from the same data set.

### What It Does

The application records business income, categorizes deductible expenses, issues invoices, and reconciles accounts against imported statements. Report generation and Schedule C deduction scheduling draw directly from the register rather than a separate ledger.

### Who It Is For

Sole proprietors, independent contractors, single-member LLCs, and small teams running bookkeeping on a Windows desktop. It fits operators who want a local data file and offline access, not a cloud-first subscription accounting suite.

### What Ships in the Build

The 2026 installer includes the core register engine, invoice designer, P&L and tax report templates, the data file converter from prior Quicken Business versions, and a command-line maintenance utility (`qbusutil.exe`) for backup, validation, and report regeneration.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1903 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280 x 720, 100% scaling | 1920 x 1080, 125% scaling |
| Storage | 2 GB free, SSD not required | 5 GB free on an SSD |
| Data file format | QDF 2020 or later for conversion | Native 2026 QDF format |

## Key Features

* **Unified register** , records income, expense, and invoice line items in a single sortable register view.
* **Invoice designer** , generates branded invoices from register entries and tracks sent, paid, and overdue states.
* **P&L reporting** , compiles profit and loss statements across custom date ranges and class tags.
* **Tax deduction scheduler** , tags purchases as deductible and queues them for Schedule C filing season.
* **Statement reconciliation** , imports CSV and OFX bank feeds and matches cleared transactions.
* **Data file converter** , migrates QDF files from Quicken Business 2020 through 2025.
* **Backup rotation** , writes timestamped local backups on close and on a configurable interval.
* **Class and tag tracking** , segments line items by business unit, client, or project.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Quicken\Business\2026\config.ini` | Primary application config, update channel, and UI state |
| `%LOCALAPPDATA%\Quicken\Business\2026\Cache` | Report cache and thumbnail cache, safe to clear |
| `%LOCALAPPDATA%\Quicken\Business\2026\Logs` | Rolling diagnostic logs (qbus.log, convert.log) |
| `%PROGRAMDATA%\Quicken\Business\2026\ReportTemplates` | Shared P&L and tax report templates |
| `%USERPROFILE%\Documents\Quicken Business 2026` | Default data file directory (.QDF) |
| `%APPDATA%\Quicken\Business\2026\Backups` | Auto-backup rotation output |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Options: Stable, Early Access. Set in config.ini under `[Update]`. |
| Auto-start with Windows | Disabled | Enabled via Settings > Startup; registers HKCU Run entry. |
| Backup interval | On close, plus daily | Configurable to 15 min / 1 hr / 24 hr in Settings > Backup. |
| Log level | Info | Values: Error, Warn, Info, Debug, Trace. |
| Telemetry | Off | Opt-in usage statistics; toggle in Settings > Privacy. |
| Register auto-save | 60 seconds | Idle threshold before unsaved edits commit to the QDF. |
| Report cache retention | 90 days | Older cached reports regenerate on demand. |

## Report Comparison

| Report Type | Data Source | Typical Runtime | Best For |
|-------------|-------------|-----------------|----------|
| Profit and Loss (standard) | Register line items | 2-4 s | Monthly review and lender submissions |
| Profit and Loss by Class | Register with class tags | 5-8 s | Multi-project or per-client breakdowns |
| Tax Schedule (Schedule C) | Deductible tags | 3-6 s | Filing-season preparation |
| Cash Flow Summary | Register plus reconciled balances | 4-7 s | Working capital and runway checks |
| Invoice Aging | Invoice module | 1-2 s | Collections and overdue follow-up |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New transaction in register | Ctrl+N |
| Save current register row | Ctrl+S |
| Open report center | Ctrl+R |
| Reconcile accounts | Ctrl+Shift+R |
| Import bank statement | Ctrl+I |
| Back up data file now | Ctrl+B |
| Search register | Ctrl+F |
| Jump to tax scheduler | Ctrl+T |
| Lock data file | Ctrl+L |
| Open Settings | Ctrl+, |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--file` | Path to .QDF | Opens the specified data file on launch |
| `--backup` | Directory | Writes a timestamped backup to the target directory and exits |
| `--validate` | none | Runs integrity checks on the data file |
| `--convert` | Source .QDF path | Converts a legacy QDF to 2026 format |
| `--report` | Report name | Regenerates a named report headlessly |
| `--export` | CSV or OFX | Exports register data to the chosen format |
| `--channel` | stable, early | Forces the update channel for this session |
| `--loglevel` | Error, Warn, Info, Debug | Overrides configured log verbosity |

```bash
qbusutil.exe --file "%USERPROFILE%\Documents\Quicken Business 2026\Books.QDF" --validate --backup "D:\QB\Backups"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Generic failure, check qbus.log |
| 2 | Data file locked by another process |
| 3 | Validation found integrity errors |
| 4 | Invalid argument or unsupported file version |

## Troubleshooting

### Data file fails to open with error "locked by another process"

Typically caused by a stale lock or a Quicken process still running in the background.

1. Close all Quicken Business windows and confirm no `qbus.exe` process remains in Task Manager.
2. Delete the `.LCK` file adjacent to the QDF in the data directory.
3. Reopen the file; if the error persists, run `qbusutil.exe --validate` against the file.
4. Restore the most recent backup from `%APPDATA%\Quicken\Business\2026\Backups` if validation fails.

### Bank statement import drops or mismatches rows

OFX and CSV imports can fail matching when date formats or column headers drift between exports.

1. Re-export the statement from your bank using OFX or the CSV template linked in the import dialog.
2. Confirm system region date format matches the statement's format.
3. Use the manual match dialog to reconcile any unmatched rows before posting.
4. Clear report cache at `%LOCALAPPDATA%\Quicken\Business\2026\Cache` and re-run the import.

### Invoice PDF export produces a blank page

Usually a missing or outdated PDF rendering component on the Windows install.

1. Confirm the default printer driver is available; invoice export uses the OS print pipeline.
2. Update Windows to the latest cumulative update to refresh the print stack.
3. Switch invoice template to the built-in standard template and re-export.
4. Check `qbus.log` for renderer errors and attach it to a support ticket.

### Legacy QDF fails conversion to 2026 format

Older files with pre-2020 schema need an intermediate conversion pass.

1. Open the file in Quicken Business 2025 and run its backup to QDF 2025.
2. Run `qbusutil.exe --convert` against the 2025 backup.
3. If conversion still fails, run `--validate` on the source to locate corrupted rows.

## FAQ

### Can I run Quicken Business 2026 on a Windows Server host for a single user?

Not officially. The installer and UI target Windows 10/11 desktop SKUs. Remote Desktop into a desktop VM is the supported workaround.

### Does the tax scheduler file returns directly with the IRS?

No. It produces deductible-purchase schedules and a Schedule C worksheet you hand off to your preparer or import into tax software.

### How do I move my data file to a new Windows PC?

Back up the QDF from `%USERPROFILE%\Documents\Quicken Business 2026`, copy the file plus the `Backups` folder to the new machine, then open the QDF from the same Documents path on the target.

## Notes

Quicken and Quicken Business are trademarks of Quicken Inc. This documentation reflects the 2026 Windows release and is provided for reference; feature availability, file formats, and installer behavior may change with vendor updates.