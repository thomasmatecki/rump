# Ownership

## Owner

rump is owned by **Thomas P Matecki**, who holds the copyright in:

- the source code, the grammars (`*.lalrpop`), the tests and the benchmarks;
- the documentation in this repository (`README.md`, `docs/`) and in the
  project wiki (`rump.wiki/`).

Contact: thomas.matecki@gmail.com

## Licensing

rump is licensed under the Business Source License 1.1. See [LICENSE](LICENSE)
for the exact terms. In short:

- You may copy, modify and redistribute rump, and use it in production, except
  in or as part of a product or service that you sell.
- That use requires a separate **commercial license** from the owner. Contact
  the address above.
- Each version becomes available under the Apache License 2.0 on its Change
  Date (2030-11-06), or four years after its first public release, whichever
  comes first.

The owner may also license rump to anyone under other terms.

## Contributions

rump doesn't accept outside contributions for now: no pull requests or
patches. All of its code and documentation is written by the owner, which
keeps the owner free to license it commercially as well as under the BSL.

Bug reports and suggestions in GitHub issues are welcome. Please describe the
problem or idea rather than including code you'd like merged.

## Third-party components

rump depends on crates it does not own. Each is used under its own license and
is not part of the Licensed Work:

| Crate | Used for | License |
|---|---|---|
| clap | command-line arguments | MIT OR Apache-2.0 |
| foldhash | the index's hash maps | Zlib |
| lalrpop, lalrpop-util | generating and running the parsers | Apache-2.0 OR MIT |
| lazy_static | test fixtures | MIT OR Apache-2.0 |
| rkyv | the wire format | MIT |
| rustyline | the console's line editor | MIT |
| criterion, proptest, test-case | benchmarks and tests only | MIT and/or Apache-2.0 |

None of their source is copied into this repository. The parsers that LALRPOP
generates at build time are produced from rump's own grammars.

The text of the Business Source License is copyright MariaDB Corporation Ab and
is used under the permission stated in it.

## Name

"rump" and the rump logo (the block-letter wordmark at the top of the
README) are trademarks of Thomas P Matecki. [LICENSE](LICENSE) grants no rights
in them.

- **Forks and modified versions** must use a different name and logo, and
  must not suggest they are rump or are endorsed by its owner.
- **Referring to rump** by name is fine when it's accurate and doesn't imply
  endorsement, e.g. "works with rump" or "a fork of rump".
- **Anything else,** such as naming a product, service, package or domain
  after rump, needs the owner's written permission.

To ask about using the name, contact thomas.matecki@gmail.com.
