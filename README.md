<p align="center">
  <a href="https://github.com/tabularium-orbis">
    <picture>
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/tabularium-orbis/.github/main/brand/banners/choros-rs-light.png">
      <img src="https://raw.githubusercontent.com/tabularium-orbis/.github/main/brand/banners/choros-rs-dark.png" width="100%" alt="Choros for Rust, by Tabularium Orbis">
    </picture>
  </a>
</p>

<h1 align="center">Choros for Rust</h1>

An experimental Rust implementation using a pinned Choros data export. This
first slice provides offline country and currency lookups with no runtime
dependencies.

## Example

```rust
use choros::{by_alpha2, by_currency_code};

let brazil = by_alpha2("br").unwrap();
assert_eq!(brazil.name, "Brazil");
assert_eq!(brazil.numeric, "076");

let usd = by_currency_code("usd").unwrap();
assert_eq!(usd.name, "US Dollar");
```

Countries cover ISO 3166-1 plus Kosovo, under its user-assigned code `XK`. Kosovo
has no ISO numeric code, so its `numeric` is empty. `DATA_VERSION` is the Choros
release that the data comes from.

## Data generation

The files in `data/` come from a [Choros](https://github.com/tabularium-orbis/choros)
release. `data/choros-data.sha256` pins the release archive by checksum, and
`data/manifest.json` records the checksum of each file and the upstream sources.
To move to another release and rebuild the tables, run from the repository root:

```sh
scripts/update-data.sh v1.20261228.2
cargo run -p choros-gen
```

Without a version, `scripts/update-data.sh` downloads the pinned release again
and checks it. The generator itself works offline.

The generator in `generator/` is not published. Generated tables are checked in,
so the `choros` crate has no dependencies and builds without network access.
`cargo run -p choros-gen -- --check` fails if the tables are out of date.

## Licensing

Choros-authored Rust code and data are licensed under Apache-2.0. The
generated country and currency tables derive from `iso-codes` and are licensed
under LGPL-2.1-or-later. The export files in `data/` also contain Unicode CLDR
data under Unicode-3.0. The package metadata declares all three licenses. See
`LICENSES/`, `data/data-licenses.md` and `data/manifest.json` for license and
provenance details.
