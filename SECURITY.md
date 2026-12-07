# Security

pq-exposure only reads public chain data and never needs a private key. CI
rejects any change that adds signing code to `src/`, and the crate forbids
`unsafe`.

Bugs can still hurt someone who trusts the report. These matter most:

- a script reported as less exposed than it is,
- coins left out of a report,
- a request that tells a server more than the scan needs.

Please report them privately, through GitHub's
[private vulnerability reporting](https://github.com/hunterinvariants/bitcoin-pq-exposure/security/advisories/new),
not in a public issue. You will get an answer within seven days, and the fix
ships before the problem is described in public.

## Dependencies

The tool takes its dependencies from crates.io only, pinned in `Cargo.lock`.
`deny.toml` lists the licenses it accepts and every advisory it ignores,
with the reason. CI checks the dependencies against the RustSec database
when they change and every week. When an advisory names a crate in
`Cargo.lock` and a fixed version exists, Dependabot opens a pull request
with the update, and CI checks it like any other change, including the
Rust version every crate needs.

Each release from 0.3.0 on has a CycloneDX bill of materials of every crate a
build can contain, `pq-exposure-VERSION.cdx.json`, on its release page.
