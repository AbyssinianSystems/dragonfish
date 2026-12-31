// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fills a `RawFrame` through LibRaw.

#![allow(unsafe_code)]

use crate::frame::{Area, RawFrame, Samples, green_one};
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};

// Linked for LibRaw's lossy and deflate DNG paths.
use libz_sys as _;
use mozjpeg_sys as _;

#[repr(C)]
struct LrOut {
    err: c_int,
    warnings: c_int,
    data_errors: c_int,
    decoder_flags: c_uint,
    raw_w: c_int,
    raw_h: c_int,
    left: c_int,
    top: c_int,
    w: c_int,
    h: c_int,
    flip: c_int,
    cpp: c_int,
    stride: c_int,
    is_float: c_int,
    pat_w: c_int,
    pat_h: c_int,
    pattern: [c_int; 36],
    black: [f32; 36],
    white: [f32; 4],
    wb: [f32; 4],
    xyz_to_cam: [f32; 12],
    crop: [c_int; 4],
    rotated: c_int,
    dng_version: c_uint,
    make: [c_char; 64],
    model: [c_char; 64],
    decoder: [c_char; 64],
}

unsafe extern "C" {
    fn lr_decode(buf: *const c_void, len: usize, out: *mut LrOut) -> *mut c_void;
    fn lr_pixels(h: *mut c_void) -> *const c_void;
    fn lr_reference(h: *mut c_void, w: *mut c_int, ht: *mut c_int, out: *mut *mut u16) -> c_int;
    fn lr_free_reference(p: *mut u16);
    fn lr_close(h: *mut c_void);
    fn lr_error(e: c_int) -> *const c_char;
    fn lr_version() -> *const c_char;
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the pointer came from lr_decode and is closed once.
        unsafe { lr_close(self.0) }
    }
}

fn text(p: *const c_char) -> String {
    // SAFETY: the shim returns null-terminated static or in-struct strings.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

pub fn version() -> String {
    // SAFETY: returns a static string.
    text(unsafe { lr_version() })
}

fn open(buf: &[u8]) -> Result<(Handle, LrOut), String> {
    // SAFETY: LrOut is plain old data that the shim fills; buf outlives the call.
    let (h, out) = unsafe {
        let mut out: LrOut = std::mem::zeroed();
        let h = lr_decode(buf.as_ptr().cast(), buf.len(), &mut out);
        (Handle(h), out)
    };
    if out.err != 0 {
        let decoder = text(out.decoder.as_ptr());
        // SAFETY: returns a static string.
        return Err(format!("{} [{}]", text(unsafe { lr_error(out.err) }), decoder));
    }
    Ok((h, out))
}

pub fn decode(buf: &[u8]) -> Result<RawFrame, String> {
    let (h, o) = open(buf)?;
    let (w, rows, cpp) = (o.raw_w as usize, o.raw_h as usize, o.cpp as usize);
    let stride = o.stride as usize;
    if cpp == 0 || stride < w {
        return Err(format!("no usable pixels (cpp {cpp}, stride {stride}, width {w})"));
    }
    // LibRaw pads three-colour images to four samples; keep the first three.
    let keep = cpp.min(3);
    // SAFETY: lr_pixels points at raw_h rows of `stride` pixels of `cpp` samples each.
    let samples = unsafe {
        let p = lr_pixels(h.0);
        if o.is_float != 0 {
            let all = std::slice::from_raw_parts(p.cast::<f32>(), stride * rows * cpp);
            Samples::F32(pack(all, w, rows, stride, cpp, keep))
        } else {
            let all = std::slice::from_raw_parts(p.cast::<u16>(), stride * rows * cpp);
            Samples::U16(pack(all, w, rows, stride, cpp, keep))
        }
    };
    let (pw, ph) = (o.pat_w as usize, o.pat_h as usize);
    let mosaic = cpp == 1 && pw > 1;
    let m = o.xyz_to_cam;
    let matrix = [[m[0], m[1], m[2]], [m[3], m[4], m[5]], [m[6], m[7], m[8]]];
    let c = o.crop.map(|v| v as usize);
    Ok(RawFrame {
        make: text(o.make.as_ptr()),
        model: text(o.model.as_ptr()),
        w,
        h: rows,
        cpp: keep,
        samples,
        active: Area { x: o.left as usize, y: o.top as usize, w: o.w as usize, h: o.h as usize },
        crop: (c[2] > 0 && c[3] > 0 && c[0] < 65535 && c[1] < 65535).then_some(Area { x: c[0], y: c[1], w: c[2], h: c[3] }),
        pattern: if mosaic { o.pattern[..pw * ph].iter().map(|v| *v as usize).collect() } else { vec![] },
        pat_w: pw,
        pat_h: ph,
        black: if mosaic { o.black[..pw * ph].to_vec() } else { vec![o.black[0]; keep] },
        white: [o.white[0], o.white[1], o.white[2]],
        wb: green_one([o.wb[0], o.wb[1], o.wb[2]]),
        xyz_to_cam: (m[..9].iter().any(|v| *v != 0.0)).then_some(matrix),
        orientation: match o.flip {
            3 => 3,
            5 => 8,
            6 => 6,
            _ => 1,
        },
        rotated: o.rotated != 0,
        note: format!("{} data_errors={} warn={:#x} flags={:#x}", text(o.decoder.as_ptr()), o.data_errors, o.warnings, o.decoder_flags),
    })
}

fn pack<T: Copy>(all: &[T], w: usize, h: usize, stride: usize, cpp: usize, keep: usize) -> Vec<T> {
    let mut out = Vec::with_capacity(w * h * keep);
    for row in all.chunks_exact(stride * cpp).take(h) {
        if keep == cpp {
            out.extend_from_slice(&row[..w * cpp]);
        } else {
            for px in row[..w * cpp].chunks_exact(cpp) {
                out.extend_from_slice(&px[..keep]);
            }
        }
    }
    out
}

/// LibRaw's own linear sRGB rendering, 0 to 1.
pub fn reference(buf: &[u8]) -> Result<(usize, usize, Vec<f32>), String> {
    let (h, _) = open(buf)?;
    let (mut w, mut ht, mut p) = (0, 0, std::ptr::null_mut());
    // SAFETY: on success the shim hands over w * h * 3 samples, freed below.
    unsafe {
        let e = lr_reference(h.0, &mut w, &mut ht, &mut p);
        if e != 0 {
            return Err(text(lr_error(e)));
        }
        let n = w as usize * ht as usize * 3;
        let out = std::slice::from_raw_parts(p, n).iter().map(|v| f32::from(*v) / 65535.0).collect();
        lr_free_reference(p);
        Ok((w as usize, ht as usize, out))
    }
}
