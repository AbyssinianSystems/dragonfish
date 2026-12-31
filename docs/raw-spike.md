<!--
SPDX-FileCopyrightText: 2026 Abyssinian Systems
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# RAW spike results

Issue #2, run 2026-12-31. Question: does the plan hold, which is rawler first, LibRaw as the fallback, and developing with our own code?

**Yes, with five rules** (below). Between them, rawler 0.8.0 and LibRaw open all 56 test files. The fallback is needed: rawler alone refuses 6 of them, and all 6 are from cameras people buy today or recently.

Code: `spikes/raw`. Decision record: hadal ADR-066 (draft).

## What each library opened

56 different files, 12 file types: CR3, CR2, CRW, NEF, NRW, ARW, SR2, SRF, RAF, ORF, RW2, DNG.

| | rawler 0.8.0 | LibRaw 0.22.3 (release) | LibRaw 0.23 snapshot 202611 |
| --- | --- | --- | --- |
| Opened | 50 | 54 | 56 |
| Fujifilm X-T6, all three compression settings | Refused: unknown camera | Opened, no colour matrix | Opened, no colour matrix |
| Nikon Z8 High Efficiency and High Efficiency* | Refused | Refused | Opened, looks like the lossless frame of the same scene |
| Sony a7R II, compressed | Refused: a tag is missing | Opened, no white balance | Opened, no white balance |

Going by the camera lists only, the gap runs both ways: rawler 0.8.0 lists the Sony a7 V, a7R VI, Nikon Z5 II and Canon R6 Mark III, and LibRaw 0.22.3 does not.

File by file: [raw-spike-files.md](raw-spike-files.md).

## DNG

| Kind | rawler | LibRaw 0.22.3 |
| --- | --- | --- |
| Phone, sensor data (Pixel 8 Pro, Pixel HDR+, OnePlus One, Lumia 1020) | Opened | Opened; no white balance for the Pixel 8 Pro |
| Phone, linear (iPhone 12 Pro ProRAW) | Opened | Opened |
| Linear, scanner (Nikon LS-5000) | Opened | Opened |
| Drone, 360 camera, Ricoh GR III, CHDK, converted NEF | Opened | Opened |
| JPEG XL, sensor data and linear (files we made) | Opened | Refused without Adobe's DNG SDK |
| Deflate, floating point (a file we made) | Refused | Opened |
| Deflate, 16-bit (a file we made) | Refused | Refused |

- The made-up files use one encoder and may not match what real cameras write.
- A lossy JPEG file we made opened in both with different brightness. It lacks the tone data Adobe writes, so it proves nothing about real ones.
- DNG files can carry correction steps ("opcodes"). The Pixel 8 Pro file has four lens shading maps and a lens warp. Our develop step does not apply them. Without them, phone corners stay dark and straight lines bend.

## Where the two disagree

50 files opened in both. The sensor data is identical in 35 of them.

| What | Finding | Who is right |
| --- | --- | --- |
| Rotation | rawler's image says "upright" for the 3 rotated NEF and RAF files. Its metadata call has the right value | LibRaw, and rawler's metadata |
| White level | Differs in 30 files. rawler uses a lower one per camera, LibRaw mostly the format's maximum. Canon, R50: 12735 against 16383. The develop step then comes out up to 30% brighter | Neither always. One R50 file really clips at 16383, so rawler's value throws away highlights there |
| Nikon and Sony compressed | rawler adds noise when it undoes the camera's tone curve. Nikon lossless files come out 1 lower on three quarters of the pixels | LibRaw. Not visible, but not lossless |
| ProRAW, one converted NEF | Small differences of the same kind (1% to 99%: within 20 of 65535) | Not worked out |
| Panasonic G9 | 107 pixels of 20 million differ by more than 64 | Not worked out |
| Several colour matrices | rawler keeps them in a hash map, so their order changes from run to run. Code that takes "the first one" gives random colours | Pick by illuminant, never by order |
| Default crop | LibRaw has none for 12 files where rawler has one. Fujifilm crops differ by a few rows | rawler |
| Colour matrix, a7 IV | The two have different ones | Not worked out |
| Fujifilm S5 Pro (sensor at 45 degrees) | Laid out differently, cannot be compared | Our develop step refuses it |
| Sony F828 (four colours) | Neither gives a white balance | Our develop step refuses it |

## Our own develop step

Levels, white balance, demosaic, exposure, camera colour to sRGB, crop and rotation, about 300 lines, written from published papers. It never knows which library read the file.

- Fed with LibRaw's data, it matches LibRaw's own rendering: 51 to 96 dB on 8x8 averages for the 19 files compared that carry a white balance. 50 dB is about one step in 8 bits.
- Fed with rawler's data, the brightness follows the white level, as above. Where the white levels agree, the match is as good.
- The Fujifilm X-Trans demosaic is a placeholder. It is soft and slow.
- White balance by colour temperature, exposure and crop have unit tests and were checked by eye on one CR3.
- It clips highlights. It has no highlight recovery, tone curve, noise reduction or sharpening.

## Speed

Median of 5, in memory, 4 virtual CPUs at 2.1 GHz. rawler uses all of them. LibRaw was built without OpenMP, except where stated.

| File | Megapixels | rawler | LibRaw | Our develop step |
| --- | --- | --- | --- | --- |
| Canon R5 II CR3 | 45 | 390 ms | 475 ms | 329 ms |
| Canon R5 II C-RAW | 45 | 393 ms | 562 ms | 330 ms |
| Nikon Z8 lossless | 46 | 454 ms | 842 ms | 366 ms |
| Nikon Z8 High Efficiency (snapshot) | 46 | refused | 955 ms, 354 ms with OpenMP | 339 ms |
| Sony a7 IV lossless | 33 | 147 ms | 657 ms | 249 ms |
| Fujifilm X100VI | 40 | 490 ms | 2083 ms, 659 ms with OpenMP | 1303 ms |
| iPhone 12 Pro ProRAW | 12 | 121 ms | 650 ms | 57 ms |

On one CPU, LibRaw is faster on CR3 (481 against 1160 ms) and rawler on the rest.

## Damaged files

30 damaged copies of 5 files (cut short, bytes changed).

- rawler mostly refuses or panics. One file made it ask for 6 TB of memory, which ends the whole process.
- LibRaw opens many of them and reports nothing: 13 copies that rawler had refused or panicked on opened in LibRaw, and its error counter stayed at 0 in 10 of those.
- So a plain fallback turns "this file is damaged" into a broken picture with no warning.

## The five rules

1. **Fall back when rawler refuses, panics, or its process dies.** Name the reason to the user when both fail.
2. **Say so when the fallback opened a file from a camera that rawler does know.** That file may be damaged.
3. **Keep our own list of cameras and formats that go straight to LibRaw.** It is the only way to catch files that rawler opens wrongly. The conformance suite compares both libraries on every sample and fails on a new difference.
4. **Rotation comes from the metadata, and white level, black level, crop and colour matrix from one rule of ours.** Otherwise the same camera changes brightness when the other library reads it.
5. **Run each library in its own process**, with a memory limit.

## Licences (ADR-042)

| Part | Licence, from its own files | Fits |
| --- | --- | --- |
| rawler 0.8.0 | LGPL-2.1. Its other dependencies are permissive | Yes: section 3 allows a newer GPL. `deny.toml` needs an exception for it |
| LibRaw | LGPL-2.1 or CDDL-1.0 | Yes, under the LGPL. Needs a `PROVENANCE.md` row |
| Lensfun 0.3.4 | Header: LGPL-2.0-or-later. Debian's notes say LGPL-3.0 | Yes. The lens data is CC-BY-SA-3.0 and needs attribution (hadal `PROVENANCE.md`) |
| `lensfun` 0.7.0, a Rust port | LGPL-3.0-or-later | Yes. Not run |
| OpenColorIO 2.1 | BSD-3-Clause | Yes |

Nikon High Efficiency is intoPIX's TicoRAW, which [intoPIX calls patented](https://www.businesswire.com/news/home/20211207005357/en). A copyright licence from LibRaw does not cover patents. Nobody has checked this for us.

## Lensfun and OpenColorIO

- **Lensfun: later.** Lens correction is not in Dragonfish 0.1. Run on Linux, it found the lens for all 7 cameras tried, but not the Nikon Z6 III body (the Debian lens data is old). The C library needs GLib, so try the Rust port first.
- **OpenColorIO: ruled out for 0.1, not run.** Exposure, white balance and crop need one matrix, which we have. Export profiles are already handled in hadal (ADR-043). It becomes useful with LUTs or film looks.

## Clean room (hadal ADR-065)

This thread listed rawler's source files, read its public types, and saw single lines of its decoders in searches (NEF, ARW, RAF, CR3, DNG and others). It read LibRaw's headers and changelog and compiled its source. It must not write our own decoders. The develop step was written without opening either library's develop or demosaic code.

## Windows

CI builds the spike on Windows with Microsoft's compiler and runs it on 8 of the files (`spikes/raw/run-ci`). What both libraries report, pixel comparison included, is the same as on Linux. Speed was not measured there.

## Not tested

- macOS.
- Real JPEG XL DNGs, such as newer iPhones write, and real lossy DNGs from Adobe.
- Nikon High Efficiency beyond two Z8 files, pixel shift, dual pixel, medium format, Canon sRAW.
- The sandbox and the port. That is #3.

## Test files

No sample is in the repo. Name, source and SHA-256: `spikes/raw/samples.tsv`.
