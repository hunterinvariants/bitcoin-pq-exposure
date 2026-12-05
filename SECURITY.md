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
