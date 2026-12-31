// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small develop step of our own: levels, white balance, demosaic, exposure, colour, crop.
//!
//! Written from published sources, not from any RAW library's code:
//! - Bayer: Malvar, He, Cutler, "High-quality linear interpolation for demosaicing of
//!   Bayer-patterned color images", ICASSP 2004 (the 5x5 filters of figure 2).
//! - X-Trans: normalised convolution of green, then of the colour differences. A placeholder.
//! - Colour: XYZ-to-camera matrix composed with the sRGB primaries, rows scaled so that white
//!   stays white, inverted.
//! - Colour temperature: CIE daylight locus (CIE 15), and Kim et al. 2002 below 4000 K.

use crate::frame::{Area, RawFrame};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug)]
pub enum Wb {
    AsShot,
    Kelvin(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub ev: f32,
    pub wb: Wb,
    /// Fractions of the default crop: left, top, right, bottom.
    pub crop: [f32; 4],
}

pub struct Picture {
    pub w: usize,
    pub h: usize,
    /// Linear sRGB, interleaved.
    pub rgb: Vec<f32>,
}

const XYZ_FROM_SRGB: [[f32; 3]; 3] =
    [[0.412_456_4, 0.357_576_1, 0.180_437_5], [0.212_672_9, 0.715_152_2, 0.072_175], [0.019_333_9, 0.119_192, 0.950_304_1]];

fn mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum()))
}

fn invert(m: &[[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let co = |r: usize, c: usize| {
        let (a, b) = ((r + 1) % 3, (r + 2) % 3);
        let (d, e) = ((c + 1) % 3, (c + 2) % 3);
        m[a][d] * m[b][e] - m[a][e] * m[b][d]
    };
    let det: f32 = (0..3).map(|c| m[0][c] * co(0, c)).sum();
    (det.abs() > 1e-9).then(|| std::array::from_fn(|r| std::array::from_fn(|c| co(c, r) / det)))
}

/// Camera multipliers that make light of this colour temperature neutral.
pub fn wb_for_kelvin(k: f32, xyz_to_cam: &[[f32; 3]; 3]) -> [f32; 3] {
    let k = k.clamp(1667.0, 25_000.0);
    let (a, b, c) = (1e9 / (k * k * k), 1e6 / (k * k), 1e3 / k);
    let (x, y);
    if k >= 4000.0 {
        x = if k <= 7000.0 { -4.607 * a + 2.9678 * b + 0.09911 * c + 0.244_063 } else { -2.0064 * a + 1.9018 * b + 0.24748 * c + 0.23704 };
        y = -3.0 * x * x + 2.87 * x - 0.275;
    } else {
        x = -0.266_123_9 * a - 0.234_358 * b + 0.877_695_6 * c + 0.179_91;
        y = if k < 2222.0 {
            -1.106_381_4 * x * x * x - 1.348_110_2 * x * x + 2.185_558_3 * x - 0.202_196_83
        } else {
            -0.954_947_6 * x * x * x - 1.374_185_9 * x * x + 2.091_37 * x - 0.167_488_67
        };
    }
    let xyz = [x / y, 1.0, (1.0 - x - y) / y];
    let cam: [f32; 3] = std::array::from_fn(|r| (0..3).map(|c| xyz_to_cam[r][c] * xyz[c]).sum());
    [cam[1] / cam[0], 1.0, cam[1] / cam[2]]
}

/// Active area with levels and white balance applied, clipped at 1.
fn prepare(f: &RawFrame, wb: [f32; 3]) -> Vec<f32> {
    let low = wb.iter().copied().fold(f32::MAX, f32::min);
    let gain = wb.map(|v| v / low);
    let (a, cpp) = (f.active, f.cpp);
    let mut out = vec![0.0f32; a.w * a.h * cpp];
    out.par_chunks_exact_mut(a.w * cpp).enumerate().for_each(|(y, row)| {
        let base = ((a.y + y) * f.w + a.x) * cpp;
        for (i, v) in row.iter_mut().enumerate() {
            let (cell, colour) = if f.pattern.is_empty() {
                (i % cpp, if cpp == 1 { 1 } else { i % cpp })
            } else {
                let cell = (y % f.pat_h) * f.pat_w + i % f.pat_w;
                (cell, f.pattern[cell])
            };
            let black = f.black[cell];
            let level = (f.samples.at(base + i) - black) / (f.white[colour] - black);
            *v = (level * gain[colour]).clamp(0.0, 1.0);
        }
    });
    out
}

fn mirror(i: isize, n: usize) -> usize {
    let n = n as isize;
    (if i < 0 {
        -i
    } else if i >= n {
        2 * n - 2 - i
    } else {
        i
    }) as usize
}

fn bayer(f: &RawFrame, m: &[f32]) -> Vec<f32> {
    let (w, h) = (f.active.w, f.active.h);
    let colour = |y: usize, x: usize| f.pattern[(y % 2) * 2 + x % 2];
    let mut out = vec![0.0f32; w * h * 3];
    out.par_chunks_exact_mut(w * 3).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let at = |dy: isize, dx: isize| m[mirror(y as isize + dy, h) * w + mirror(x as isize + dx, w)];
            let here = at(0, 0);
            let cross = at(-1, 0) + at(1, 0) + at(0, -1) + at(0, 1);
            let far_v = at(-2, 0) + at(2, 0);
            let far_h = at(0, -2) + at(0, 2);
            let diag = at(-1, -1) + at(-1, 1) + at(1, -1) + at(1, 1);
            let px = &mut row[x * 3..x * 3 + 3];
            let c = colour(y, x);
            px[c] = here;
            if c == 1 {
                // The neighbours left and right hold one colour, those above and below the other.
                let side = colour(y, x + 1);
                let lr = (5.0 * here + 4.0 * (at(0, -1) + at(0, 1)) - diag - far_h + 0.5 * far_v) / 8.0;
                let ud = (5.0 * here + 4.0 * (at(-1, 0) + at(1, 0)) - diag - far_v + 0.5 * far_h) / 8.0;
                px[side] = lr.clamp(0.0, 1.0);
                px[2 - side] = ud.clamp(0.0, 1.0);
            } else {
                let far = far_v + far_h;
                px[1] = ((4.0 * here + 2.0 * cross - far) / 8.0).clamp(0.0, 1.0);
                px[2 - c] = ((6.0 * here + 2.0 * diag - 1.5 * far) / 8.0).clamp(0.0, 1.0);
            }
        }
    });
    out
}

fn any_pattern(f: &RawFrame, m: &[f32]) -> Vec<f32> {
    let (w, h) = (f.active.w, f.active.h);
    let colour = |y: usize, x: usize| f.pattern[(y % f.pat_h) * f.pat_w + x % f.pat_w];
    const R: isize = 2;
    let weight = |dy: isize, dx: isize| 1.0 / (1.0 + (dy * dy + dx * dx) as f32).powi(2);
    let blend = |y: usize, x: usize, want: usize, value: &dyn Fn(usize) -> f32| {
        let (mut sum, mut total) = (0.0, 0.0);
        for dy in -R..=R {
            for dx in -R..=R {
                let (yy, xx) = (mirror(y as isize + dy, h), mirror(x as isize + dx, w));
                if colour(yy, xx) == want {
                    let k = weight(dy, dx);
                    sum += k * value(yy * w + xx);
                    total += k;
                }
            }
        }
        if total > 0.0 { sum / total } else { 0.0 }
    };
    let mut green = vec![0.0f32; w * h];
    green.par_chunks_exact_mut(w).enumerate().for_each(|(y, row)| {
        for (x, g) in row.iter_mut().enumerate() {
            *g = if colour(y, x) == 1 { m[y * w + x] } else { blend(y, x, 1, &|i| m[i]) };
        }
    });
    let mut out = vec![0.0f32; w * h * 3];
    out.par_chunks_exact_mut(w * 3).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let g = green[y * w + x];
            for c in [0, 2] {
                row[x * 3 + c] = if colour(y, x) == c { m[y * w + x] } else { (g + blend(y, x, c, &|i| m[i] - green[i])).clamp(0.0, 1.0) };
            }
            row[x * 3 + 1] = g;
        }
    });
    out
}

/// The whole active area in linear sRGB, before exposure and crop.
pub fn develop_active(f: &RawFrame, wb: Wb) -> Result<Picture, String> {
    if f.rotated {
        return Err("45 degree sensor grid not handled".into());
    }
    if f.pattern.iter().any(|c| *c > 2) {
        return Err("four-colour sensor not handled".into());
    }
    let linear = f.pattern.is_empty();
    let gains = match wb {
        Wb::AsShot => f.wb.unwrap_or([1.0; 3]),
        Wb::Kelvin(k) => wb_for_kelvin(k, f.xyz_to_cam.as_ref().ok_or("no colour matrix")?),
    };
    let m = prepare(f, gains);
    let mut rgb = if linear && f.cpp == 3 {
        m
    } else if linear && f.cpp == 1 {
        m.iter().flat_map(|v| [*v; 3]).collect()
    } else if f.pat_w == 2 && f.pat_h == 2 {
        bayer(f, &m)
    } else {
        any_pattern(f, &m)
    };
    if let Some(cam) = &f.xyz_to_cam {
        let mut from_rgb = mul(cam, &XYZ_FROM_SRGB);
        for row in &mut from_rgb {
            let sum: f32 = row.iter().sum();
            row.iter_mut().for_each(|v| *v /= sum);
        }
        let to_rgb = invert(&from_rgb).ok_or("colour matrix has no inverse")?;
        rgb.par_chunks_exact_mut(3).for_each(|px| {
            let c = [px[0], px[1], px[2]];
            for (v, r) in px.iter_mut().zip(&to_rgb) {
                *v = r[0] * c[0] + r[1] * c[1] + r[2] * c[2];
            }
        });
    }
    Ok(Picture { w: f.active.w, h: f.active.h, rgb })
}

pub fn develop(f: &RawFrame, s: &Settings) -> Result<Picture, String> {
    let full = develop_active(f, s.wb)?;
    let d = f.crop.unwrap_or(f.active);
    // The default crop, relative to the active area and held inside it.
    let x0 = d.x.saturating_sub(f.active.x).min(full.w - 1);
    let y0 = d.y.saturating_sub(f.active.y).min(full.h - 1);
    let (dw, dh) = (d.w.min(full.w - x0) as f32, d.h.min(full.h - y0) as f32);
    let x = x0 + (s.crop[0] * dw) as usize;
    let y = y0 + (s.crop[1] * dh) as usize;
    let w = ((s.crop[2] - s.crop[0]) * dw) as usize;
    let h = ((s.crop[3] - s.crop[1]) * dh) as usize;
    if w == 0 || h == 0 {
        return Err("empty crop".into());
    }
    let gain = s.ev.exp2();
    let cut = Area { x, y, w, h };
    let mut rgb = Vec::with_capacity(w * h * 3);
    for row in cut.y..cut.y + cut.h {
        let start = (row * full.w + cut.x) * 3;
        rgb.extend(full.rgb[start..start + cut.w * 3].iter().map(|v| v * gain));
    }
    Ok(turn(Picture { w, h, rgb }, f.orientation))
}

fn turn(p: Picture, orientation: u16) -> Picture {
    let (w, h) = match orientation {
        5..=8 => (p.h, p.w),
        _ => (p.w, p.h),
    };
    if orientation <= 1 || orientation > 8 {
        return p;
    }
    let mut rgb = Vec::with_capacity(p.rgb.len());
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = match orientation {
                2 => (p.w - 1 - x, y),
                3 => (p.w - 1 - x, p.h - 1 - y),
                4 => (x, p.h - 1 - y),
                5 => (y, x),
                6 => (y, p.h - 1 - x),
                7 => (p.w - 1 - y, p.h - 1 - x),
                _ => (p.w - 1 - y, x),
            };
            let i = (sy * p.w + sx) * 3;
            rgb.extend_from_slice(&p.rgb[i..i + 3]);
        }
    }
    Picture { w, h, rgb }
}

pub fn encode_srgb(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let e = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (e * 255.0 + 0.5) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::Samples;

    fn flat(pattern: Vec<usize>, side: usize, cam: [f32; 3]) -> RawFrame {
        let n = 24;
        let v = (0..n * n).map(|i| (100.0 + 1000.0 * cam[pattern[(i / n % side) * side + i % n % side]]) as u16).collect();
        RawFrame {
            make: String::new(),
            model: String::new(),
            w: n,
            h: n,
            cpp: 1,
            samples: Samples::U16(v),
            active: Area { x: 0, y: 0, w: n, h: n },
            crop: None,
            black: vec![100.0; pattern.len()],
            pattern,
            pat_w: side,
            pat_h: side,
            white: [1100.0; 3],
            wb: Some([2.0, 1.0, 1.6]),
            xyz_to_cam: Some([[0.9, -0.3, -0.1], [-0.4, 1.2, 0.2], [-0.1, 0.2, 0.6]]),
            orientation: 1,
            rotated: false,
            note: String::new(),
        }
    }

    const XTRANS: &str = "GBGGRGRGRBGBGBGGRGGRGGBGBGBRGRGRGGBG";

    #[test]
    fn a_grey_card_comes_out_grey_on_both_patterns() {
        let xtrans = XTRANS.chars().map(|c| "RGB".find(c).unwrap()).collect();
        for f in [flat(vec![0, 1, 1, 2], 2, [0.2, 0.4, 0.25]), flat(xtrans, 6, [0.2, 0.4, 0.25])] {
            let s = Settings { ev: 0.0, wb: Wb::AsShot, crop: [0.0, 0.0, 1.0, 1.0] };
            let p = develop(&f, &s).unwrap();
            assert!(p.rgb.iter().all(|v| (v - 0.4).abs() < 1e-3), "{:?}", &p.rgb[..3]);
        }
    }

    #[test]
    fn exposure_and_crop_do_what_they_say() {
        let mut f = flat(vec![0, 1, 1, 2], 2, [0.2, 0.4, 0.25]);
        f.orientation = 6;
        let s = Settings { ev: 1.0, wb: Wb::AsShot, crop: [0.0, 0.0, 0.5, 1.0] };
        let p = develop(&f, &s).unwrap();
        assert_eq!((p.w, p.h), (24, 12));
        assert!((p.rgb[0] - 0.8).abs() < 2e-3);
    }

    #[test]
    fn daylight_is_neutral_at_its_own_temperature() {
        // D65 is 6504 K: the multipliers must undo the camera's response to D65 white.
        let m = [[0.9, -0.3, -0.1], [-0.4, 1.2, 0.2], [-0.1, 0.2, 0.6]];
        let wb = wb_for_kelvin(6504.0, &m);
        let white = [0.950_47, 1.0, 1.088_83];
        let cam: [f32; 3] = std::array::from_fn(|r| (0..3).map(|c| m[r][c] * white[c]).sum());
        assert!((cam[0] * wb[0] / cam[1] - 1.0).abs() < 0.01);
        assert!((cam[2] * wb[2] / cam[1] - 1.0).abs() < 0.01);
    }
}
