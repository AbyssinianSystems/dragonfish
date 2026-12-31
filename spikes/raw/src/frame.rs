// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! The one structure both libraries fill. The develop step sees only this.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub enum Samples {
    U16(Vec<u16>),
    F32(Vec<f32>),
}

impl Samples {
    pub fn at(&self, i: usize) -> f32 {
        match self {
            Samples::U16(v) => f32::from(v[i]),
            Samples::F32(v) => v[i],
        }
    }
}

pub struct RawFrame {
    pub make: String,
    pub model: String,
    /// The whole sensor readout, `w * h * cpp` samples.
    pub w: usize,
    pub h: usize,
    pub cpp: usize,
    pub samples: Samples,
    /// The part of the readout that saw light.
    pub active: Area,
    /// The part the maker recommends showing, in readout coordinates.
    pub crop: Option<Area>,
    /// Colour of each cell of the filter pattern (0 red, 1 green, 2 blue), starting at the active
    /// area's corner. Empty when every pixel has all colours.
    pub pattern: Vec<usize>,
    pub pat_w: usize,
    pub pat_h: usize,
    /// Black level per pattern cell, or one per colour when there is no pattern.
    pub black: Vec<f32>,
    pub white: [f32; 3],
    /// White balance as shot, red, green, blue, with green 1.
    pub wb: Option<[f32; 3]>,
    /// CIE XYZ (D65) to camera colour.
    pub xyz_to_cam: Option<[[f32; 3]; 3]>,
    /// EXIF orientation, 1 to 8.
    pub orientation: u16,
    /// The sensor's grid stands at 45 degrees (older Fujifilm).
    pub rotated: bool,
    pub note: String,
}

pub fn green_one(wb: [f32; 3]) -> Option<[f32; 3]> {
    let ok = wb.iter().all(|v| v.is_finite() && *v > 0.0);
    ok.then(|| [wb[0] / wb[1], 1.0, wb[2] / wb[1]])
}
