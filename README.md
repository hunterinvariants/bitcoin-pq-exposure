# Post-quantum exposure scanner

A scanner that classifies Bitcoin outputs by how far their public keys are
exposed to an attacker with a quantum computer. It reads public chain data
only: it creates no keys and signs nothing.

There is no scanner code yet. This repository currently holds the specification
and its test vectors.

## What is here

- [`spec/exposure-taxonomy.md`](spec/exposure-taxonomy.md): exposure classes,
  reason codes, scenarios, migration-target registry, planning rules and
  report fields.
- [`spec/test-vectors/v0.1.json`](spec/test-vectors/v0.1.json): 19 test
  vectors built from public mainnet outputs, pinned to block 978700. The raw
  evidence transactions are in `spec/test-vectors/fixtures/`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
