// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

//! Builds LibRaw from an unpacked source release, so that it needs no autotools or system package.
//! `LIBRAW_SRC` is the folder that holds `libraw/libraw.h`.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("LibRaw source folder") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            sources(&path, out);
        } else if name.ends_with(".cpp") && !name.ends_with("_ph.cpp") {
            // The `_ph` files are placeholders for builds without postprocessing.
            out.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src/shim.cc");
    println!("cargo:rerun-if-env-changed=LIBRAW_SRC");
    let root = PathBuf::from(env::var("LIBRAW_SRC").expect("set LIBRAW_SRC, see README.md"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++14")
        .warnings(false)
        .opt_level(3)
        .define("LIBRAW_NODLL", None)
        .define("USE_ZLIB", None)
        .define("USE_JPEG", None)
        .define("USE_JPEG8", None)
        .include(&root)
        .files(files)
        .file("src/shim.cc");
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        // windows.h and libjpeg both define `boolean`; the lean headers leave it to libjpeg.
        build.define("WIN32_LEAN_AND_MEAN", None).define("NOMINMAX", None).define("_USE_MATH_DEFINES", None);
    }
    for var in ["DEP_Z_INCLUDE", "DEP_JPEG_INCLUDE"] {
        if let Ok(dirs) = env::var(var) {
            for dir in env::split_paths(&dirs) {
                build.include(dir);
            }
        }
    }
    build.compile("raw_shim");
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-lib=ws2_32");
    }
}
