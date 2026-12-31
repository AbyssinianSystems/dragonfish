// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! RAW spike for dragonfish#2. Commands: see README.md.

mod develop;
mod frame;
mod via_libraw;
mod via_rawler;

use develop::{Picture, Settings, Wb};
use frame::RawFrame;
use std::path::{Path, PathBuf};
use std::time::Instant;

type Decode = fn(&[u8]) -> Result<RawFrame, String>;
const ENGINES: [(&str, Decode); 2] = [("rawler", via_rawler::decode), ("libraw", via_libraw::decode)];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let run = match args.first().map(String::as_str) {
        Some("probe") => probe(&files(&args[1..])),
        Some("time") => time(&files(&args[1..])),
        Some("reference") => reference(&files(&args[1..])),
        Some("develop") => develop_file(&args[1..]),
        _ => {
            Err("usage: raw-spike probe|time|reference FILE... | develop FILE OUT.png [--engine E] [--ev N] [--kelvin K] [--crop l,t,r,b]"
                .into())
        }
    };
    if let Err(e) = run {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn files(args: &[String]) -> Vec<PathBuf> {
    args.iter().map(PathBuf::from).collect()
}

fn name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn read(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn describe(f: &RawFrame) -> String {
    let show = |v: &Option<[f32; 3]>| v.map_or("none".into(), |v| format!("{:.3}/{:.3}", v[0], v[2]));
    let a = f.active;
    format!(
        "{} {} | readout {}x{}x{} active {},{} {}x{} crop {} | pattern {} | black {:?} white {:?} | wb {} | matrix {} | orient {}{} | {}",
        f.make,
        f.model,
        f.w,
        f.h,
        f.cpp,
        a.x,
        a.y,
        a.w,
        a.h,
        f.crop.map_or("none".into(), |c| format!("{},{} {}x{}", c.x, c.y, c.w, c.h)),
        f.pattern.iter().take(12).map(|c| "RGB?".chars().nth((*c).min(3)).unwrap()).collect::<String>(),
        &f.black[..f.black.len().min(4)],
        f.white,
        show(&f.wb),
        f.xyz_to_cam.map_or("none".into(), |m| format!("{:.4} {:.4} {:.4}", m[0][0], m[1][1], m[2][2])),
        f.orientation,
        if f.rotated { " ROTATED" } else { "" },
        f.note,
    )
}

/// How much of the sensor data is the same in both, at the best small shift.
fn agreement(a: &RawFrame, b: &RawFrame) -> String {
    if a.cpp != b.cpp {
        return format!("samples per pixel differ: {} and {}", a.cpp, b.cpp);
    }
    let (w, h) = (a.w.min(b.w), a.h.min(b.h));
    let score = |dx: isize, dy: isize, step: usize| {
        let (mut same, mut n, mut worst) = (0usize, 0usize, 0.0f32);
        for y in (16..h.saturating_sub(16)).step_by(step) {
            for x in (16..w.saturating_sub(16)).step_by(step) {
                let (bx, by) = ((x as isize + dx) as usize, (y as isize + dy) as usize);
                if bx >= b.w || by >= b.h {
                    continue;
                }
                for c in 0..a.cpp {
                    let d = (a.samples.at((y * a.w + x) * a.cpp + c) - b.samples.at((by * b.w + bx) * b.cpp + c)).abs();
                    same += usize::from(d == 0.0);
                    worst = worst.max(d);
                    n += 1;
                }
            }
        }
        (same as f64 / n.max(1) as f64, worst)
    };
    let mut best = (0, 0, score(0, 0, 37));
    if best.2.0 < 0.98 {
        let near = b.active.x as isize - a.active.x as isize;
        let down = b.active.y as isize - a.active.y as isize;
        for (cx, cy) in [(0, 0), (near, down)] {
            for dy in cy - 8..=cy + 8 {
                for dx in cx - 8..=cx + 8 {
                    if dx >= -16 && dy >= -16 {
                        let s = score(dx, dy, 37);
                        if s.0 > best.2.0 {
                            best = (dx, dy, s);
                        }
                    }
                }
            }
        }
    }
    let (same, worst) = score(best.0, best.1, 1);
    format!("{:.4}% identical, largest difference {worst}, shift {},{}", same * 100.0, best.0, best.1)
}

/// Percentiles of the difference, and where the first large one is.
fn spread(a: &RawFrame, b: &RawFrame) -> String {
    let n = a.w * a.h * a.cpp;
    let mut d: Vec<f32> = (0..n).map(|i| a.samples.at(i) - b.samples.at(i)).collect();
    let big = d.iter().filter(|v| v.abs() > 64.0).count();
    let first = d.iter().position(|v| v.abs() > 64.0).map(|i| {
        let px = i / a.cpp;
        format!(" first at {},{}: {} and {}", px % a.w, px / a.w, a.samples.at(i), b.samples.at(i))
    });
    let mean = d.iter().map(|v| f64::from(*v)).sum::<f64>() / n as f64;
    d.sort_by(f32::total_cmp);
    let at = |q: f64| d[((n - 1) as f64 * q) as usize];
    format!("difference: 1% {} median {} 99% {} mean {mean:.3}, {big} above 64{}", at(0.01), at(0.5), at(0.99), first.unwrap_or_default())
}

/// The highest value in the active area, and how many pixels sit at it.
fn peak(f: &RawFrame) -> String {
    let (mut top, mut count) = (0.0f32, 0usize);
    for y in f.active.y..f.active.y + f.active.h {
        for i in (y * f.w + f.active.x) * f.cpp..(y * f.w + f.active.x + f.active.w) * f.cpp {
            let v = f.samples.at(i);
            if v > top {
                (top, count) = (v, 0);
            }
            count += usize::from(v == top);
        }
    }
    format!("{top} x{count}")
}

fn probe(files: &[PathBuf]) -> Result<(), String> {
    println!("LibRaw {}", via_libraw::version());
    for p in files {
        let buf = read(p)?;
        println!("== {}", name(p));
        let got = ENGINES.map(|(engine, decode)| {
            let r = decode(&buf);
            match &r {
                Ok(f) => println!("  {engine}: {} | peak {}", describe(f), if f.rotated { "-".into() } else { peak(f) }),
                Err(e) => println!("  {engine}: REFUSED {e}"),
            }
            r
        });
        if let [Ok(a), Ok(b)] = &got {
            println!("  sensor data: {}", agreement(a, b));
            if a.w == b.w && a.h == b.h && a.cpp == b.cpp {
                println!("  {}", spread(a, b));
            }
        }
    }
    Ok(())
}

fn time(files: &[PathBuf]) -> Result<(), String> {
    println!("file,megapixels,rawler_ms,libraw_ms,develop_ms");
    for p in files {
        let buf = read(p)?;
        let median = |f: &dyn Fn()| {
            let mut t: Vec<f64> = (0..5)
                .map(|_| {
                    let s = Instant::now();
                    f();
                    s.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            t.sort_by(f64::total_cmp);
            t[2]
        };
        let mut mp = 0.0;
        let mut cells = Vec::new();
        let mut frame = None;
        for (_, decode) in ENGINES {
            match decode(&buf) {
                Ok(f) => {
                    mp = (f.active.w * f.active.h) as f64 / 1e6;
                    frame.get_or_insert(f);
                    cells.push(format!("{:.0}", median(&|| drop(decode(&buf)))));
                }
                Err(_) => cells.push("refused".into()),
            }
        }
        cells.push(frame.map_or("".into(), |f| {
            if develop::develop_active(&f, Wb::AsShot).is_err() {
                return "refused".into();
            }
            format!("{:.0}", median(&|| drop(develop::develop_active(&f, Wb::AsShot))))
        }));
        println!("{},{mp:.1},{}", name(p), cells.join(","));
    }
    Ok(())
}

/// Average over 8x8 blocks, so that the demosaic method hardly matters and colour does.
fn shrink(w: usize, h: usize, rgb: &[f32]) -> Vec<f32> {
    let (bw, bh) = (w / 8, h / 8);
    let mut out = vec![0.0; bw * bh * 3];
    for y in 0..bh * 8 {
        for x in 0..bw * 8 {
            for c in 0..3 {
                out[((y / 8) * bw + x / 8) * 3 + c] += rgb[(y * w + x) * 3 + c].clamp(0.0, 1.0) / 64.0;
            }
        }
    }
    out
}

fn psnr(a: &[f32], b: &[f32]) -> f64 {
    let sum: f64 = a.iter().zip(b).map(|(x, y)| f64::from(x.clamp(0.0, 1.0) - y.clamp(0.0, 1.0)).powi(2)).sum();
    -10.0 * (sum / a.len() as f64).max(1e-12).log10()
}

/// Our develop step on each library's data, against LibRaw's own rendering in linear sRGB.
fn reference(files: &[PathBuf]) -> Result<(), String> {
    for p in files {
        let buf = read(p)?;
        println!("== {}", name(p));
        let (rw, rh, want) = match via_libraw::reference(&buf) {
            Ok(r) => r,
            Err(e) => {
                println!("  no reference: {e}");
                continue;
            }
        };
        for (engine, decode) in ENGINES {
            let made = decode(&buf).and_then(|f| develop::develop_active(&f, Wb::AsShot).map(|pic| (f, pic)));
            let (f, pic) = match made {
                Ok(v) => v,
                Err(e) => {
                    println!("  {engine}: {e}");
                    continue;
                }
            };
            // Line the two active areas up; LibRaw's reference covers LibRaw's active area.
            let lib = via_libraw::decode(&buf)?.active;
            let (x0, y0) = (lib.x.max(f.active.x), lib.y.max(f.active.y));
            let w = (lib.x + rw).min(f.active.x + pic.w).saturating_sub(x0);
            let h = (lib.y + rh).min(f.active.y + pic.h).saturating_sub(y0);
            let cut = |src: &[f32], sw: usize, ax: usize, ay: usize| {
                let mut v = Vec::with_capacity(w * h * 3);
                for y in y0 - ay..y0 - ay + h {
                    let i = (y * sw + x0 - ax) * 3;
                    v.extend_from_slice(&src[i..i + w * 3]);
                }
                v
            };
            let a = cut(&pic.rgb, pic.w, f.active.x, f.active.y);
            let b = cut(&want, rw, lib.x, lib.y);
            let (sa, sb) = (shrink(w, h, &a), shrink(w, h, &b));
            let mean = |v: &[f32], c: usize| v.iter().skip(c).step_by(3).map(|x| f64::from(*x)).sum::<f64>();
            let ratio = [0, 1, 2].map(|c| format!("{:.3}", mean(&sa, c) / mean(&sb, c).max(1e-9)));
            println!(
                "  {engine}: {w}x{h} full {:.1} dB, 8x8 averages {:.1} dB, mean ratio {}",
                psnr(&a, &b),
                psnr(&sa, &sb),
                ratio.join(" ")
            );
        }
    }
    Ok(())
}

fn develop_file(args: &[String]) -> Result<(), String> {
    let [input, output, rest @ ..] = args else {
        return Err("develop FILE OUT.png [options]".into());
    };
    let mut s = Settings { ev: 0.0, wb: Wb::AsShot, crop: [0.0, 0.0, 1.0, 1.0] };
    let mut only = None;
    for pair in rest.chunks(2) {
        let [key, value] = pair else {
            return Err(format!("{} needs a value", pair[0]));
        };
        let number = |v: &str| v.parse::<f32>().map_err(|e| format!("{v}: {e}"));
        match key.as_str() {
            "--engine" => only = Some(value.clone()),
            "--ev" => s.ev = number(value)?,
            "--kelvin" => s.wb = Wb::Kelvin(number(value)?),
            "--crop" => {
                let v = value.split(',').map(number).collect::<Result<Vec<_>, _>>()?;
                s.crop = v.try_into().map_err(|_| "--crop takes four numbers")?;
            }
            _ => return Err(format!("unknown option {key}")),
        }
    }
    let buf = read(Path::new(input))?;
    let mut refused = Vec::new();
    for (engine, decode) in ENGINES.iter().filter(|(e, _)| only.as_deref().is_none_or(|o| o == *e)) {
        match decode(&buf) {
            Ok(f) => {
                let pic = develop::develop(&f, &s)?;
                write_png(Path::new(output), &pic)?;
                println!("{engine}: {}x{} -> {output}", pic.w, pic.h);
                return Ok(());
            }
            Err(e) => refused.push(format!("{engine}: {e}")),
        }
    }
    Err(refused.join("\n"))
}

fn write_png(path: &Path, p: &Picture) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), p.w as u32, p.h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = p.rgb.iter().map(|v| develop::encode_srgb(*v)).collect();
    enc.write_header().and_then(|mut w| w.write_image_data(&bytes)).map_err(|e| e.to_string())
}
