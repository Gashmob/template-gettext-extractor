# Template Gettext Extractor

[![License: GPL-2.0-or-later](https://img.shields.io/github/license/gashmob/template-gettext-extractor)](https://spdx.org/licenses/GPL-2.0-or-later.html)
![Version](https://img.shields.io/github/v/release/gashmob/template-gettext-extractor?include_prereleases)

A small utility tool to extract gettext usages in template files (mustache) into a .pot file

## Installation

The package is published on [crates.io](https://crates.io/crates/template-gettext-extractor). So you can install it
directly with cargo:

```shell
cargo install template-gettext-extractor
```

The binary is also available as a nix flake directly under default or tge exports.

In last resort, you can clone the repository and build it:

```shell
# Directly with cargo
cargo install --path .
# Or with nix
nix build .#tge
```

## Usage

The distributed binary is called `tge`. It comes with some option, you can retrieve them all with `tge --help`.

To extract gettext strings from your mustache files, just call tge with the path to your files (it can take multiple
files at once). It will then write into `template_messages.pot`.

You can change the output file with the `--output-file` option.

By default, it will extract all strings without domain. If you want to extract a specific domain specify it with
`--domain`.

## Security

Please read [SECURITY.md](SECURITY.md).
