# Security

pq-exposure reads public chain data: it creates no keys and signs nothing.
CI fails a change that adds signing code to `src/`, and the crate forbids
`unsafe` code. A flaw can still mislead a holder who relies on it, for
example:

- a script reported as less exposed than it is,
- coins left out of a report, or
- a request that tells a server more than the scan needs.

Please report such a flaw privately, through GitHub's
[private vulnerability reporting](https://github.com/hunterinvariants/bitcoin-pq-exposure/security/advisories/new),
not in a public issue. You will get an answer within seven days. A fix is
released before the flaw is described in public.
