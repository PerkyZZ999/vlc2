//! Pixel comparison for the pixel-perfect rule (R-001): every pixel of a VLC v2
//! screenshot is compared with the Figma export using CIEDE2000.
//!
//! A pixel fails when ΔE00 > `--max-delta-e` (2.3 ≈ just-noticeable difference);
//! the check fails when more than `--max-fail-ratio` of the unmasked pixels fail.
//! Transparent pixels are composited onto `--background` first.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::Parser;
use image::{Rgb, RgbImage, RgbaImage};
use palette::color_difference::Ciede2000;
use palette::{IntoColor, Lab, Srgb};

#[derive(Debug, Parser)]
#[command(about = "Compare a screenshot with its Figma reference (CIEDE2000)")]
struct Args {
    /// Reference image (Figma export).
    expected: PathBuf,
    /// Image to check (`vlc2 --scene … --screenshot`).
    actual: PathBuf,
    /// Ignore a rectangle `x,y,w,h` (dynamic content such as video frames). Repeatable.
    #[arg(long = "mask", value_parser = parse_rect)]
    masks: Vec<Rect>,
    /// Per-pixel ΔE00 above which a pixel counts as different.
    #[arg(long, default_value_t = 2.3)]
    max_delta_e: f32,
    /// Allowed share of differing pixels (0.005 = 0.5 %).
    #[arg(long, default_value_t = 0.005)]
    max_fail_ratio: f64,
    /// Colour transparent pixels are composited onto, as `RRGGBB`.
    #[arg(long, default_value = "000000", value_parser = parse_hex)]
    background: [u8; 3],
    /// Gaussian blur (σ, px) applied to both images first. Absorbs rasteriser
    /// anti-aliasing differences (Qt vs Figma text) while a 1 px shift still fails.
    #[arg(long, default_value_t = 0.0)]
    blur: f32,
    /// Write a heat map: grey = equal, yellow→red = ΔE over the limit, blue = masked.
    #[arg(long)]
    diff: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

impl Rect {
    fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

fn parse_rect(s: &str) -> Result<Rect, String> {
    let v: Vec<u32> =
        s.split(',').map(|n| n.trim().parse().map_err(|_| format!("bad number in {s}"))).collect::<Result<_, _>>()?;
    match v[..] {
        [x, y, w, h] => Ok(Rect { x, y, w, h }),
        _ => Err("expected x,y,w,h".into()),
    }
}

fn parse_hex(s: &str) -> Result<[u8; 3], String> {
    let s = s.trim_start_matches('#');
    let n = u32::from_str_radix(s, 16).map_err(|e| e.to_string())?;
    if s.len() != 6 {
        return Err("expected RRGGBB".into());
    }
    Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[derive(Debug, Default, PartialEq)]
struct Report {
    compared: u64,
    failed: u64,
    max_delta_e: f32,
    mean_delta_e: f64,
}

impl Report {
    fn fail_ratio(&self) -> f64 {
        if self.compared == 0 { 0.0 } else { self.failed as f64 / self.compared as f64 }
    }
}

fn flatten(img: &RgbaImage, bg: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y).0;
        let a = p[3] as u32;
        let mix = |c: u8, b: u8| ((c as u32 * a + b as u32 * (255 - a) + 127) / 255) as u8;
        Rgb([mix(p[0], bg[0]), mix(p[1], bg[1]), mix(p[2], bg[2])])
    })
}

fn lab(p: &Rgb<u8>) -> Lab {
    Srgb::new(p[0], p[1], p[2]).into_format::<f32>().into_linear().into_color()
}

fn compare(
    expected: &RgbImage,
    actual: &RgbImage,
    masks: &[Rect],
    limit: f32,
    mut heat: Option<&mut RgbImage>,
) -> Report {
    let mut report = Report::default();
    let mut sum = 0.0f64;
    for (x, y, e) in expected.enumerate_pixels() {
        if masks.iter().any(|m| m.contains(x, y)) {
            if let Some(h) = heat.as_deref_mut() {
                h.put_pixel(x, y, Rgb([40, 70, 160]));
            }
            continue;
        }
        let a = actual.get_pixel(x, y);
        let de = if e == a { 0.0 } else { lab(e).difference(lab(a)) };
        report.compared += 1;
        sum += de as f64;
        report.max_delta_e = report.max_delta_e.max(de);
        let failed = de > limit;
        report.failed += failed as u64;
        if let Some(h) = heat.as_deref_mut() {
            let px = if failed {
                let t = ((de - limit) / 20.0).clamp(0.0, 1.0);
                Rgb([255, (220.0 * (1.0 - t)) as u8, 0])
            } else {
                let g = (30 + (e[0] as u32 + e[1] as u32 + e[2] as u32) / 6) as u8;
                Rgb([g, g, g])
            };
            h.put_pixel(x, y, px);
        }
    }
    report.mean_delta_e = if report.compared == 0 { 0.0 } else { sum / report.compared as f64 };
    report
}

fn run(args: &Args) -> Result<bool> {
    let load = |p: &PathBuf| -> Result<RgbImage> {
        Ok(flatten(
            &image::open(p).with_context(|| format!("cannot read {}", p.display()))?.to_rgba8(),
            args.background,
        ))
    };
    let mut expected = load(&args.expected)?;
    let mut actual = load(&args.actual)?;
    if args.blur > 0.0 {
        expected = image::imageops::blur(&expected, args.blur);
        actual = image::imageops::blur(&actual, args.blur);
    }
    if expected.dimensions() != actual.dimensions() {
        bail!("size differs: expected {:?}, actual {:?}", expected.dimensions(), actual.dimensions());
    }
    let mut heat = args.diff.as_ref().map(|_| RgbImage::new(expected.width(), expected.height()));
    let report = compare(&expected, &actual, &args.masks, args.max_delta_e, heat.as_mut());
    if let (Some(path), Some(heat)) = (&args.diff, heat) {
        heat.save(path).with_context(|| format!("cannot write {}", path.display()))?;
    }
    let pass = report.fail_ratio() <= args.max_fail_ratio;
    println!(
        "{} {}x{}: {} of {} pixels over ΔE00 {} ({:.3}% , limit {:.3}%), max ΔE00 {:.2}, mean {:.3}",
        if pass { "PASS" } else { "FAIL" },
        expected.width(),
        expected.height(),
        report.failed,
        report.compared,
        args.max_delta_e,
        report.fail_ratio() * 100.0,
        args.max_fail_ratio * 100.0,
        report.max_delta_e,
        report.mean_delta_e,
    );
    Ok(pass)
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(err) => {
            eprintln!("visual-diff: {err:#}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, c: [u8; 3]) -> RgbImage {
        RgbImage::from_pixel(w, h, Rgb(c))
    }

    #[test]
    fn identical_images_pass() {
        let img = solid(4, 4, [0xD3, 0x79, 0x18]);
        let r = compare(&img, &img, &[], 2.3, None);
        assert_eq!((r.compared, r.failed), (16, 0));
    }

    #[test]
    fn one_step_grey_is_below_jnd() {
        let r = compare(&solid(2, 2, [0x19; 3]), &solid(2, 2, [0x1A; 3]), &[], 2.3, None);
        assert_eq!(r.failed, 0);
        assert!(r.max_delta_e > 0.0);
    }

    #[test]
    fn accent_versus_dim_fails_unless_masked() {
        let e = solid(2, 2, [0xD3, 0x79, 0x18]);
        let a = solid(2, 2, [0xAB, 0x63, 0x14]);
        assert_eq!(compare(&e, &a, &[], 2.3, None).failed, 4);
        let mask = Rect { x: 0, y: 0, w: 2, h: 1 };
        let r = compare(&e, &a, &[mask], 2.3, None);
        assert_eq!((r.compared, r.failed), (2, 2));
    }

    #[test]
    fn transparency_is_composited() {
        let img = RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 0]));
        assert_eq!(flatten(&img, [9, 9, 9]).get_pixel(0, 0), &Rgb([9, 9, 9]));
    }

    #[test]
    fn parses_cli_values() {
        assert_eq!(parse_hex("#090909").unwrap(), [9, 9, 9]);
        let r = parse_rect("1,2,3,4").unwrap();
        assert!(r.contains(1, 2) && !r.contains(4, 2));
    }
}
