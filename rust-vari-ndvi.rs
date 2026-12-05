use std::env;
use std::process;

use libvips::ops::{self, BandFormat, ExtractBandOptions};
use libvips::{VipsApp, VipsImage};

fn bandsplit(image: &VipsImage) -> Result<[VipsImage; 4], String> {
    let n = image.get_bands();
    if n != 4 {
        return Err(format!("expected 4-band RGBA image, found {n} bands"));
    }

    let b0 = ops::extract_band(image, 0).map_err(|e| e.to_string())?;
    let b1 = ops::extract_band(image, 1).map_err(|e| e.to_string())?;
    let b2 = ops::extract_band(image, 2).map_err(|e| e.to_string())?;
    let b3 = ops::extract_band(image, 3).map_err(|e| e.to_string())?;
    Ok([b0, b1, b2, b3])
}

/// Apply image manipulation algebra: VARI = (G - R) / (G + R - B)
fn vari(image: &VipsImage) -> Result<(VipsImage, VipsImage), String> {
    let [r, g, b, alpha] = bandsplit(image)?;
    let num = ops::subtract(&g, &r).map_err(|e| e.to_string())?;
    let g_plus_r = ops::add(&g, &r).map_err(|e| e.to_string())?;
    let denom = ops::subtract(&g_plus_r, &b).map_err(|e| e.to_string())?;
    let index = ops::divide(&num, &denom).map_err(|e| e.to_string())?;
    Ok((alpha, index))
}

/// Apply image manipulation algebra: NDVI = (NIR - R) / (NIR + R)
fn ndvi(image: &VipsImage) -> Result<(VipsImage, VipsImage), String> {
    let [r, _g, nir, alpha] = bandsplit(image)?;
    let num = ops::subtract(&nir, &r).map_err(|e| e.to_string())?;
    let denom = ops::add(&nir, &r).map_err(|e| e.to_string())?;
    let index = ops::divide(&num, &denom).map_err(|e| e.to_string())?;
    Ok((alpha, index))
}

fn linear1(image: &VipsImage, a: f64, b: f64) -> Result<VipsImage, String> {
    ops::linear(image, &mut [a], &mut [b]).map_err(|e| e.to_string())
}

/// Apply index with Contrast Stretching (3rd-97th percentile clipping) and RdYlGn LUT
fn apply_index(input_file: &str, index: &str) -> Result<(), String> {
    let input_path = format!("./{input_file}");
    let image = VipsImage::new_from_file(&input_path).map_err(|e| e.to_string())?;

    let (alpha, mut result) = match index {
        "NDVI" => ndvi(&image)?,
        "VARI" => vari(&image)?,
        _ => return Err(format!("unsupported index '{index}': expected NDVI or VARI")),
    };

    // Find min/max and percentiles
    let min_val = ops::min(&result).map_err(|e| e.to_string())?;
    let max_val = ops::max(&result).map_err(|e| e.to_string())?;

    let (nmin, nmax) = if max_val == min_val {
        (min_val, max_val)
    } else {
        // Scale to 0-65535 to use percent()
        let factor = 65535.0 / (max_val - min_val);
        let shifted = linear1(&result, 1.0, -min_val)?;
        let scaled = linear1(&shifted, factor, 0.0)?;
        let scaled_ushort = ops::cast(&scaled, BandFormat::Ushort).map_err(|e| e.to_string())?;

        let p3 = ops::percent(&scaled_ushort, 3.0).map_err(|e| e.to_string())? as f64;
        let p97 = ops::percent(&scaled_ushort, 97.0).map_err(|e| e.to_string())? as f64;
        (min_val + p3 / factor, min_val + p97 / factor)
    };

    result = if nmax == nmin {
        VipsImage::new_from_image1(&result, 0.0).map_err(|e| e.to_string())?
    } else {
        // Apply image manipulation algebra to 'normalize' results
        // Scale to 0-255 for 8-bit LUT
        let shifted = linear1(&result, 1.0, -nmin)?;
        let normalized = linear1(&shifted, 1.0 / (nmax - nmin), 0.0)?;
        linear1(&normalized, 255.0, 0.0)?
    };

    // Apply Look-Up-Table (LUT)
    let rdylgn_image = VipsImage::new_from_file("./rdylgn.png").map_err(|e| e.to_string())?;
    let rgb = ops::maplut(&result, &rdylgn_image).map_err(|e| e.to_string())?;

    // Save to file
    let rgb_bands = ops::extract_band_with_opts(&rgb, 0, &ExtractBandOptions { n: 3 })
        .map_err(|e| e.to_string())?;
    let out = ops::bandjoin(&mut [rgb_bands, alpha]).map_err(|e| e.to_string())?;
    let output_path = format!("./{}.png", index.to_lowercase());
    out.image_write_to_file(&output_path)
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <input_file> <NDVI|VARI>", args[0]);
        process::exit(1);
    }

    let app = match VipsApp::default(&args[0]) {
        Ok(app) => app,
        Err(err) => {
            eprintln!("Failed to initialize libvips: {err}");
            process::exit(1);
        }
    };

    if let Err(err) = apply_index(&args[1], &args[2]) {
        let vips_err = app.error_buffer().unwrap_or("").trim();
        if vips_err.is_empty() {
            eprintln!("Error: {err}");
        } else {
            eprintln!("Error: {err} ({vips_err})");
            app.error_clear();
        }
        process::exit(1);
    }
}
