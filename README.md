# Rust NDVI and VARI

How to apply NDVI (Normalized Difference Vegetation Index) in NIR (near-infrared) orthophotos and VARI (Visible Atmospherically Resistant Index) in RGB orthophotos using the **[libvips](https://libvips.github.io/libvips/)** image processing library and its [Rust binding (`libvips`)](https://crates.io/crates/libvips).

## What is NDVI and VARI?

NDVI and VARI are simple graphical indicators that can be used to analyze remote sensing measurements, assessing whether or not the target being observed contains live green vegetation. It is applied using simple algebra with the bands and in each pixel of an input image.

The NDVI is calculated from these individual measurements as follows: `NDVI = (NIR - Red) / (NIR + Red)`

And `VARI = (Green - Red) / (Green + Red - Blue)`

## Technique

This program uses **Contrast Stretching** (specifically *linear contrast stretching* with percentile clipping) to enhance the results.

The calculated index values are normalized to a 0-255 range using the 3rd and 97th percentiles as the minimum and maximum scaling points. This ensures better visualization of the vegetation differences by spreading the values across the available dynamic range and ignoring outliers.

## What is libvips?

libvips is a fast and open source image processing library.

## Prerequisites

Install [libvips](https://libvips.github.io/libvips/install.html) (and `pkg-config` so Cargo can locate the library) and [Rust / Cargo](https://www.rust-lang.org/tools/install). Dependencies are declared in [Cargo.toml](Cargo.toml).

## Run

OK? Run the program:

```sh
cargo run --release -- nir.png NDVI
cargo run --release -- rgb.png VARI
```

_nir.png_ and _rgb.png_ orthophoto thumbnails will be processed and resulting _ndvi.png_ and _vari.png_ will be saved.

OBS: The code was made to process images with "alpha" (transparency) layer/band. JPG? Export to PNG before.

## Results

### RGB → VARI
<img src="https://github.com/dirceu-jr/pyvips-NDVI-and-VARI/blob/master/rgb.png" width="400" valign="middle" /> *→* <img src="https://github.com/dirceu-jr/pyvips-NDVI-and-VARI/blob/master/vari.png" width="400" valign="middle" />

### NIR → NDVI
<img src="https://github.com/dirceu-jr/pyvips-NDVI-and-VARI/blob/master/nir.png" width="400" valign="middle" /> *→* <img src="https://github.com/dirceu-jr/pyvips-NDVI-and-VARI/blob/master/ndvi.png" width="400" valign="middle" />
