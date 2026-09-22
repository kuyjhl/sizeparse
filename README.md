# sizeparse

Small Rust CLI for normalizing size strings such as `10MiB`, `2GB`, or `512KiB` to a requested unit. It was built for quick checks while comparing DNS zone export sizes and record payload estimates.

## Behaviour
- Accepts an integer value followed by a unit, with no space required: `10MiB`.
- Supports bytes, decimal units (`KB`, `MB`, `GB`, `TB`), and binary units (`KiB`, `MiB`, `GiB`, `TiB`).
- `--to` accepts either a short unit (`mib`) or a long alias (`bytes`).
- Output is an integer when the conversion is exact and up to three decimal places otherwise.
- Missing or unknown units, empty input, and arithmetic overflow return a non-zero exit code.
- Unit matching is case-insensitive; whitespace around the value and unit is ignored.

## Usage
```sh
cargo run -- 10MiB --to bytes
# 10485760 B

cargo run -- 1GiB --to mib
# 1024 MiB

cargo run -- 2GB --to bytes
# 2000000000 B
```

## Notes and limits
- The parser stores sizes as `u128` bytes, so fractional values are not accepted on input.
- Decimal units use powers of 1000; binary units use powers of 1024.
- Output conversion uses floating point for non-exact values and is intended for display, not billing.
- This is a single-purpose utility; it does not read files or emit JSON.

## Tests
```sh
cargo test
```
