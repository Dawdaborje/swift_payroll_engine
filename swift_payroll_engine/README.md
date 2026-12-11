<p align="center">
  <img src="https://raw.githubusercontent.com/Dawdaborje/swift_payroll_engine/main/docs/logo.svg" alt="Swift Payroll Engine" width="420">
</p>

# swift_payroll_engine

**Payroll that adds up. Exactly.**

A fast, strict payroll engine in Rust. Describe a salary structure once, hand it your people, and get back
payslips in exact decimal amounts, with every line explained and every mistake in the structure caught
*before* the first person is paid.

[![crates.io](https://img.shields.io/crates/v/swift_payroll_engine.svg)](https://crates.io/crates/swift_payroll_engine)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/LICENSE)
![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange.svg)

```sh
cargo install swift_payroll_engine
```

## Why it exists

Most payroll code is a pile of spreadsheet formulas or scripts that compute with binary floating point.
That is how a payslip ends up a cent off, how last year's run cannot be reproduced, and how a typo in a rate
quietly underpays hundreds of people.

Swift Payroll Engine takes the opposite view: money is decimal, mistakes should be loud, and an auditor should
be able to recompute any line by hand.

## What you get

| | |
|---|---|
| **Exact money** | Every amount is a decimal number. `0.15` is fifteen hundredths, `0.1 + 0.2` is `0.3`, and a payslip can be reproduced years later. Set `"precision": "exact"` and any result that cannot be held exactly is an error instead of a silent rounding. |
| **Mistakes caught before payday** | The engine works out the order of your components from what each formula reads, then refuses loops, unknown names, bad tables and misspelt fields (`"wehn"` never quietly replaces `"when"`) before it calculates anyone. |
| **Strict inputs** | A missing input is an error, never zero. An unknown input is an error, never ignored. Inputs can declare a type that is checked before any maths. |
| **Every line explained** | `--explain` shows where each amount came from and which names it read. |
| **Real-world rounding** | Per-line rounding to 0 to 8 digits in four modes (half up, half even, down, up), with warnings when a currency's usual decimal places don't match. |
| **Protected pay** | With `"negative_net": "zero"`, deductions are taken in a priority order you set (tax before loans, loans before voluntary items) until pay runs out. What could not be taken is reported as a `shortfall`. |
| **Rules as data** | Progressive tax bands with `bracket(...)`, conditions, proration, and decision tables, all in a small formula language with no loops and no side effects. |
| **Built for volume** | Streams people from newline-delimited JSON and calculates them in parallel. |

## See it work

```sh
swift_payroll_engine --input example_data/demo_run.json --explain
```

One person with a base salary of 50,000 and a transport allowance of 2,000 comes out as:

| Line | Kind | Amount |
|---|---|---:|
| Base salary | earning | 50,000.00 |
| Transport | earning | 2,000.00 |
| Housing (20% of base) | earning | 10,000.00 |
| **Gross** | | **62,000.00** |
| Social security (5% of pensionable pay) | deduction | 2,500.00 |
| Income tax (progressive bands) | deduction | 4,700.00 |
| **Net pay** | | **54,800.00** |
| Employer social security (10%) | employer | 5,000.00 |

The demo's third employee is missing a required salary on purpose. The engine reports that person's error,
still finishes everyone else, and exits with status 2 so a pipeline can tell.

## Decision tables, not nested ifs

Pay that depends on grade and service shouldn't be a wall of `? :`. Write it as a table; the first matching rule
wins, and the engine checks it when the structure is compiled.

```json
{ "id": "housing", "label": "Housing allowance", "kind": "earning", "table": {
  "inputs": ["grade", "years_service"],
  "rules": [
    { "when": ["'A'", "_ >= 10"], "then": "base * 0.25" },
    { "when": ["'A'", "-"],       "then": "base * 0.20" },
    { "when": ["'B'", "-"],       "then": "base * 0.10" }
  ],
  "default": "0"
} }
```

A rule that an earlier rule always catches is reported as a warning, so dead rows don't hide in a big table.

## Built to be trusted

Payroll is a place where "probably right" isn't good enough, so the engine is tested like it.

- **Golden payslips** worked out by hand and compared digit by digit.
- **A plain-Rust oracle** that recomputes the stress data independently. The stress harness runs up to a
  million people against 10,000 rules and checks every answer it is asked to.
- **Fuzzing**: seeded fuzzers in the test suite, plus coverage-guided `cargo-fuzz` targets for expressions, whole
  runs and rule packs.
- **Formal proof harnesses** with [Kani](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/kani/README.md);
  the notes say plainly what they do and don't cover yet.
- **Hostile input fails cleanly.** Formulas are depth-limited, numbers that don't fit are errors rather than
  wrapped values, and a product that would round to zero is an error, never a silent zero.

## Who it's for

- **Teams building payroll into a product** who want a calculation kernel they can embed and trust.
- **Finance and HR engineers** who need to explain a payslip to an auditor, line by line.
- **Anyone moving off spreadsheets** who wants rules in versioned JSON that can be reviewed, diffed and tested.

## Usage

```text
swift_payroll_engine --input <run.json> [--explain]
swift_payroll_engine --structure <structure.json> --employees <people.ndjson|-> [--summary] [--explain] [--window N]
swift_payroll_engine check-rules <dir>
```

* `--input run.json` reads one file holding `{ "structure": {...}, "employees": [...] }` and prints a JSON
  array with one payslip or error per person, in input order.
* `--structure` with `--employees` streams people from newline-delimited JSON (one person per line; `-` reads
  standard input). At most `--window` people (default 4096) are held in memory at once. Each output line is a
  payslip, only the totals with `--summary`, or an error record. A malformed line or a failing person is
  reported and processing continues.
* `--explain` adds, to every line, the formula, input or fixed amount it came from and the names it read.
* `check-rules <dir>` loads every rule pack (`.sfl` expression plus `.json` description) under a directory and
  runs each pack's own tests. A pack that declares `reference_tables` (an authority's printed table as a CSV beside
  it) has the table read, checked for gaps and overlaps, and its formula compared with every row within the pack's
  own tolerance; rows the pack lists as known differences are shown but do not fail. A pack with no tests fails; a `.sfl` file without a description is reported as
  pending.

Warnings about a structure (an input or constant that nothing reads, a rule that can never be reached) are
printed to standard error. The command line reads JSON numbers exactly as written.

| Exit status | Meaning |
|---|---|
| 0 | Every person was calculated (or every rule pack passed). |
| 2 | At least one person, input line or rule pack failed; the others were still processed. |
| 1 | A fatal error: a bad argument, an unreadable file, or a structure that does not compile. |

## The Swift payroll family

| Piece | What it is |
|---|---|
| [`swift_payroll_core`](https://crates.io/crates/swift_payroll_core) | The calculation library behind this command line. Embed it in your own Rust service. |
| [`swift_payroll_expr`](https://crates.io/crates/swift_payroll_expr) | **SFL, the Swift Formula Language**: the small exact-decimal formula language that rules are written in. |
| [`swift_tax_rules`](https://github.com/Dawdaborje/swift_tax_rules) | Tax and contribution rule packs as data, each with its source, a `verified` flag and test cases. Open source under AGPL-3.0. |
| Python and JS/TS bindings | In the [repository](https://github.com/Dawdaborje/swift_payroll_engine/tree/main/bindings); not published to PyPI or npm yet. |

## Honest limits

The engine calculates **one pay period for one person, with no memory of other periods**. It does not keep
year-to-date figures, know pay calendars, handle several currencies in one structure, or re-run past periods
(you pass year-to-date amounts in as inputs, and run again with corrected inputs). It ships no country's law as
part of the engine: rule packs live in their own repository and most are still marked unverified, and the
engine refuses an unverified pack unless you explicitly allow it.

**It is not legal or tax advice.** Whoever configures a structure is responsible for it matching the law that
applies.

## Learn more

- [Data format](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/docs/data-format.md): structures, inputs, payslips and decision tables.
- [Design notes](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/docs/design.md): why decimals, why a language of our own.
- [Project README](https://github.com/Dawdaborje/swift_payroll_engine#readme) and [changelog](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/CHANGELOG.md).

## License

MIT. See [LICENSE](https://github.com/Dawdaborje/swift_payroll_engine/blob/main/LICENSE).
