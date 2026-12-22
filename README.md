<p align="center">
  <a href="https://github.com/tabularium-orbis">
    <img src="https://raw.githubusercontent.com/tabularium-orbis/.github/main/brand/tabularium-orbis.svg" width="80" alt="Tabularium Orbis">
  </a>
</p>

<h1 align="center">Choros for Rust</h1>

An experimental Rust implementation using Choros's pinned ISO snapshots. This
first slice provides offline country and currency lookups with no runtime
dependencies.

## Example

    use choros::{by_alpha2, by_currency_code};

    let brazil = by_alpha2("br").unwrap();
    assert_eq!(brazil.name, "Brazil");
    assert_eq!(brazil.numeric, "076");

    let usd = by_currency_code("usd").unwrap();
    assert_eq!(usd.name, "US Dollar");

## Data generation

The generated tables are built from the pinned ISO JSON snapshots in `data/`.
`data/MANIFEST.json` records the upstream commit, source URLs, and SHA-256
checksums. From the repository root, run:

    python3 generate.py
    python3 generate.py --check

Generated tables are checked in, so building the crate does not need Python or
network access.

## Licensing

Choros-authored Rust code is MIT-licensed. The bundled ISO snapshots and the
generated country and currency tables derive from iso-codes and are licensed
under LGPL-2.1-or-later. The Cargo package declares both licenses. See
`LICENSES/` and `data/MANIFEST.json` for license and provenance details.
