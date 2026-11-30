# Veinte

Open tooling for Ecuador's real-time payments standard: the scheme's vocabulary and its ISO 20022 messages, in Rust. Built by the team behind [Veinte](https://veinte.ec).

> Independent project. Not affiliated with, nor endorsed by, the Banco Central del Ecuador.

## What is here

| Crate | What it does |
|---|---|
| [`veinte-types`](crates/types) | The Catálogo Operacional's vocabulary as validated types: amounts in USD, BICs, payment ids (Tabla 14), payment states, the Tabla 12 reason codes, llave types and their values (Tabla 1), and the business calendar |
| [`veinte-iso20022`](crates/iso20022) | Encoding and decoding of `head.001.001.04`, `pacs.008.001.08` and `pacs.002.001.10`, and the link profile an integrante speaks with its red: signature, correlation, stage limits, and which Tabla 12 codes it may send |
| [`veinte-cli`](crates/cli) | The `veinte` command: validate and pretty-print a message, explain a Tabla 12 code, and check a payment id, a llave type, or a llave value |
| [`veinte-tck`](crates/tck) | The conformance kit: it drives any integrante through the link profile and writes a Spanish report |

## Command line

```bash
cargo install --path crates/cli
```

```bash
veinte validar mensaje.xml
veinte explicar AC04
veinte id revisar BALFECEQ10102026093000A1B2C3
```

The message profile is ours, marked **[assumption]**, until the BCE publishes the catálogo técnico. Every rule cites the catálogo section it comes from. Llave messages named in §11.1 (`acmt.998`) are between a red and the SIP; their fields are unpublished, so this link does not carry them. The 60 seconds of §5 regla 3 are the customer's window to confirm after the llave is resolved, before any order exists. The 20 seconds of §5 regla 4 are the ceiling of the payment itself. The other stage limits are parameters.

`veinte-tck` writes a Spanish report of the scenarios. Hand that report to your red.

## Use it

```bash
cargo test --workspace
```

Requires the Rust toolchain pinned in `rust-toolchain.toml`.

## Contributing

Contributions are welcome under the Developer Certificate of Origin: sign off every commit with `git commit -s`. See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).

## License

[Apache-2.0](LICENSE).
