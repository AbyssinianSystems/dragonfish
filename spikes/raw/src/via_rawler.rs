// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fills a `RawFrame` through rawler.

use crate::frame::{Area, RawFrame, Samples, green_one};
use rawler::decoders::RawDecodeParams;
use rawler::imgop::xyz::Illuminant;
use rawler::rawimage::{RawImageData, RawPhotometricInterpretation as Ph};
use rawler::rawsource::RawSource;
use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn decode(buf: &[u8]) -> Result<RawFrame, String> {
    // rawler panics on some files instead of returning an error.
    catch_unwind(AssertUnwindSafe(|| inner(buf))).unwrap_or_else(|p| {
        let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
        Err(format!("PANIC {}", msg.unwrap_or_default()))
    })
}

fn inner(buf: &[u8]) -> Result<RawFrame, String> {
    let source = RawSource::new_from_slice(buf);
    let params = RawDecodeParams::default();
    let decoder = rawler::get_decoder(&source).map_err(|e| e.to_string())?;
    let img = decoder.raw_image(&source, &params, false).map_err(|e| e.to_string())?;
    // The image's own orientation is 1 for every NEF and RAF tried, whatever the file says.
    let turned = decoder.raw_metadata(&source, &params).ok().and_then(|m| m.exif.orientation);
    let area = |r: rawler::imgop::Rect| Area { x: r.p.x, y: r.p.y, w: r.d.w, h: r.d.h };
    let active = img.active_area.map(area).unwrap_or(Area { x: 0, y: 0, w: img.width, h: img.height });
    let bl = &img.blacklevel;
    let levels = bl.as_vec();
    let (pattern, pat_w, pat_h, black, kind) = match &img.photometric {
        Ph::Cfa(c) => {
            let (pw, ph) = (c.cfa.width, c.cfa.height);
            let mut pattern = Vec::new();
            let mut black = Vec::new();
            for y in 0..ph {
                for x in 0..pw {
                    // rawler's pattern starts at the readout's corner; ours at the active area's.
                    pattern.push(c.cfa.color_at(active.y + y, active.x + x));
                    black.push(levels[(y % bl.height) * bl.width + x % bl.width]);
                }
            }
            (pattern, pw, ph, black, "cfa")
        }
        Ph::LinearRaw => (vec![], 1, 1, (0..img.cpp).map(|i| levels[i % levels.len()]).collect(), "linear"),
        Ph::BlackIsZero => (vec![], 1, 1, vec![levels[0]; img.cpp], "mono"),
    };
    let white = img.whitelevel.as_vec();
    // rawler keeps the matrices in a hash map, whose order changes from run to run: sort by name.
    let mut illuminants: Vec<_> = img.color_matrix.keys().collect();
    illuminants.sort_by_key(|i| format!("{i:?}"));
    // D65 where the file or camera table has it, else the first one.
    let matrix = img.color_matrix.get(&Illuminant::D65).or_else(|| img.color_matrix.get(*illuminants.first()?));
    Ok(RawFrame {
        make: img.clean_make.clone(),
        model: img.clean_model.clone(),
        w: img.width,
        h: img.height,
        cpp: img.cpp,
        active,
        crop: img.crop_area.map(area),
        pattern,
        pat_w,
        pat_h,
        black,
        white: [0, 1, 2].map(|i| white[i % white.len()]),
        wb: green_one([img.wb_coeffs[0], img.wb_coeffs[1], img.wb_coeffs[2]]),
        xyz_to_cam: matrix.filter(|m| m.len() >= 9).map(|m| [[m[0], m[1], m[2]], [m[3], m[4], m[5]], [m[6], m[7], m[8]]]),
        orientation: turned.filter(|o| *o > 0).unwrap_or(img.orientation.to_u16()),
        rotated: img.fuji_rotation_width.is_some(),
        note: format!("{kind} {illuminants:?} bps={}", img.bps),
        samples: match img.data {
            RawImageData::Integer(v) => Samples::U16(v),
            RawImageData::Float(v) => Samples::F32(v),
        },
    })
}
