# machine-vision-formats

[![Documentation](https://docs.rs/machine-vision-formats/badge.svg)](https://docs.rs/machine-vision-formats/)
[![Crates.io](https://img.shields.io/crates/v/machine-vision-formats.svg)](https://crates.io/crates/machine-vision-formats)

Types and traits for working with raw image data from machine vision cameras.

This crate aims to be a lowest common denominator for working with images
from machine vision cameras from companies such as Basler, FLIR, and AVT.

- Can be compiled without standard library support (`no_std`).
- Includes strongly-typed pixel formats in the `pixel_format` module (e.g.
  `RGB8` and `Mono8`) to ensure correct API use.
- Includes types to efficiently iterate through images respecting strided
  layouts in the [iter] module.
- Includes structs which reference image data in the [image_ref] module.
- Includes struct which owns image data in the [owned] module.

The pixel formats of this crate are packed: an image is a single plane in which
every row holds the same number of bytes, `bits per pixel * width / 8`,
optionally followed by padding up to the stride. The image constructors, their
buffer size checks and the row iterators rely on this. Planar formats are
outside the scope of this crate. The one exception, `NV12`, is deprecated and
only partly supported, as its documentation describes.

This crate is used extensively in [Strand
Camera](https://github.com/strawlab/strand-braid).

## Potential further improvements

The list of pixel formats variants is currently limited rather limited. Please
submit an issue or, better, pull request for any additions needed.

We could also address the question of how endian-ness and bit packing are
handled. Bit packing stores pixels of, for example, 12 bits without padding
them to whole bytes, as `Mono12p` in the GenICam naming does. Currently, these
are not specified. Note that this is another sense of "packed" than the one
above, where it is the opposite of planar.

We should investigate [`rgb`](https://crates.io/crates/rgb) and [`imgref`](https://crates.io/crates/imgref)
and see if this crate is completely redundant with those.

## See also

- [https://github.com/rust-cv/nshare](https://github.com/rust-cv/nshare)

## Test compilation with all feature variants

    cargo build
    cargo build --no-default-features --features "alloc"
    cargo build --no-default-features

## Releases

Releases are made by [release-plz](https://release-plz.dev/). After CI passes
on `main`, release-plz prepares or updates a pull request with the next version
and its `CHANGELOG.md` entry. Once that pull request is merged and CI passes
on the merged commit, release-plz publishes the crate to crates.io and tags
the release.

The version and the changelog are computed from the commit messages, so these
must follow [Conventional Commits](https://www.conventionalcommits.org/):
`feat:` for a new feature, `fix:` for a bug fix, `perf:` for a speedup,
`deprecated:` for a deprecation, `changed:` for another change to what the
crate does or requires and `docs:` for documentation, with `!` after the type
(`feat!:`) for a breaking change. Commits that do not change the published
crate (`ci:`, `test:`, `chore:`, `style:`, `build:`) are left out of the
changelog.

## Code of conduct

Anyone who interacts with this software in any space, including but not limited
to this GitHub repository, must follow our [code of
conduct](code_of_conduct.md).

## License

Licensed under either of these:

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
  https://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  https://opensource.org/licenses/MIT)
