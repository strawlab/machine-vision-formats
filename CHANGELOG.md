# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.8](https://github.com/strawlab/machine-vision-formats/compare/0.1.7...0.1.8) - 2026-12-30

### Added
- implement ExactSizeIterator and FusedIterator for the row iterators

### Changed
- use the 2024 edition and require Rust 1.85

### Deprecated
- deprecate the NV12 pixel format

### Documentation
- say that the pixel formats are packed
- correct the byte count for Mono32f

### Fixed
- Image constructors now reject strides smaller than one pixel row, including for images with zero or one row. Previously, such images could be constructed but could panic during iteration.
- accept an image without rows in ImageRef and ImageRefMut
- check image sizes and row offsets for overflow
- validate the source layout in `OImage::copy_from`

### Performance
- inline the row iterators and split rows with one bounds check
