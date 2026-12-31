<!--
SPDX-FileCopyrightText: 2026 Abyssinian Systems
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# RAW spike

Throwaway code for issue #2. Results: `docs/raw-spike.md`.

Get LibRaw 0.22.3 from `https://www.libraw.org/data/LibRaw-0.22.3.tar.gz`
(SHA-256 `789f3c33466210a1a0907f747a97c715d21bbf4af712f257fcbbd90111b227e4`), unpack it, and point the build at it:

```sh
export LIBRAW_SRC=/path/to/LibRaw-0.22.3
cargo test --release
cargo run --release -- probe FILE...       # what each library says, and whether the pixels agree
cargo run --release -- time FILE...        # median of 5
cargo run --release -- reference FILE...   # our develop step against LibRaw's
cargo run --release -- develop FILE OUT.png [--engine rawler|libraw] [--ev 0.7] [--kelvin 5200] [--crop 0.1,0.1,0.9,0.9]
```

Without `--engine`, `develop` tries rawler and then LibRaw. The snapshot results used LibRaw commit `b2065d21f2fa40c732d7b2eccb04ddf097366659`.

`run-ci WORK_DIR` does it all with 8 CC0 samples, about 230 MB, and compares the result with `expected-probe.txt`.
