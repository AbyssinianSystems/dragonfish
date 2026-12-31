<!--
SPDX-FileCopyrightText: 2026 Abyssinian Systems
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# RAW spike, file by file

What `raw-spike probe` said for each test file on 2026-12-31. Findings and method: [raw-spike.md](raw-spike.md).

"Sensor data" compares rawler with LibRaw 0.22.3. Pairs of values are rawler / LibRaw. Rotation is not listed: the spike already reads it from the metadata.

| File | rawler 0.8.0 | LibRaw 0.22.3 | LibRaw 202611 | Sensor data and differences |
| --- | --- | --- | --- | --- |
| ARW_24751420.ARW | opened | opened | opened | 31.5570% identical; white 15360.0 / 16383.0; LibRaw has no crop |
| CANON_a.CR3 | opened | opened | opened | identical; white 12735.0 / 16383.0 |
| CANON_b.CR3 | opened | opened | opened | identical; white 11062.0 / 16383.0 |
| FIVEK_a0001.dng | opened | opened | opened | 20.2646% identical |
| NIKON_7408.NEF | opened | opened | opened | 25.0181% identical; white 15520.0 / 16383.0; LibRaw has no crop |
| PHONE360.dng | opened | opened | opened | identical |
| PIXEL_HDRPLUS_merged.dng | opened | opened | opened | identical |
| PIXEL_PXL.dng | opened | opened | opened | identical |
| RAW_CANON_POWERSHOT_SX130IS_CHDK.DNG | opened | opened | opened | identical |
| RAW_FUIJI_X-E2.RAF | opened | opened | opened | identical |
| RAW_FUJIFILM_HS20EXR.RAF | opened | opened | opened | identical; white 3900.0 / 4095.0 |
| RAW_FUJI_S5PRO_V106.RAF | opened | opened | opened | 0.0065% identical; white 16383.0 / 15872.0; LibRaw has no crop |
| RAW_FUJI_X-A2.RAF | opened | opened | opened | identical; white 4094.0 / 4095.0 |
| RAW_FUJI_X-T10.RAF | opened | opened | opened | identical |
| RAW_NIKON_D70.NEF | opened | opened | opened | 23.5933% identical; LibRaw has no crop |
| RAW_NIKON_D750.NEF | opened | opened | opened | 26.2768% identical; white 15520.0 / 16383.0; LibRaw has no crop |
| RAW_NIKON_D800_12bit_FX_LOSSY.NEF | opened | opened | opened | 32.5400% identical; white 3880.0 / 4095.0; LibRaw has no crop |
| RAW_NOKIA_LUMIA_1020.DNG | opened | opened | opened | identical; LibRaw has no crop |
| RAW_ONEPLUS_ONE-A0001.DNG | opened | opened | opened | identical |
| RAW_SONY_A900.ARW | opened | opened | opened | identical; white 3840.0 / 4095.0; LibRaw has no crop |
| RAW_SONY_ILCE-7M2.ARW | opened | opened | opened | 32.3060% identical; white 15360.0 / 16383.0; LibRaw has no crop |
| RAW_SONY_ILCE-7RM2.ARW | refused | opened | opened |  |
| SCANNER_NIKON_LS5000.DNG | opened | opened | opened | identical |
| SONY_123MB.ARW | opened | opened | opened | identical; white 15360.0 / 16383.0 |
| SONY_71MB.ARW | opened | opened | opened | 29.3723% identical; white 15360.0 / 16380.0 |
| v1_Apple-iPhone-12-Pro.DNG | opened | opened | opened | 2.4671% identical |
| v1_Canon-5D-Mark-IV.CR2 | opened | opened | opened | identical; white 14008.0 / 16383.0 |
| v1_Canon-EOS-D60.CRW | opened | opened | opened | identical |
| v1_Canon-EOS-R.CR3 | opened | opened | opened | identical; white 14008.0 / 16383.0 |
| v1_DJI-Mavic-3-Pro.DNG | opened | opened | opened | identical |
| v1_Fujifilm-X-T4.RAF | opened | opened | opened | identical |
| v1_Nikon-Coolpix-P1000.NRW | opened | opened | opened | identical; LibRaw has no crop |
| v1_Nikon-Z6III.NEF | opened | opened | opened | 25.0475% identical; white 15892.0 / 16383.0 |
| v1_OM-System-OM-1.ORF | opened | opened | opened | identical; white 4000.0 / 4095.0 |
| v1_Panasonic-G9.RW2 | opened | opened | opened | 99.9807% identical |
| v1_Ricoh-GR-III.DNG | opened | opened | opened | identical |
| v1_Sony-DSC-F828.SRF | opened | opened | opened | identical; white 16383.0 / 16368.0; LibRaw has no crop |
| v1_Sony-DSC-R1.SR2 | opened | opened | opened | identical; LibRaw has no crop |
| v1_Sony-a7III.ARW | opened | opened | opened | 30.2386% identical; white 15360.0 / 16383.0 |
| v2_Canon-EOS-R5-Mark-II-C-RAW.CR3 | opened | opened | opened | identical; white 14888.0 / 16383.0 |
| v2_Canon-EOS-R5-Mark-II-RAW.CR3 | opened | opened | opened | identical; white 14888.0 / 16383.0 |
| v2_Canon-EOS-R5-Mark-II.CR3 | opened | opened | opened | identical; white 14888.0 / 16383.0 |
| v2_Canon-EOS-R50.CR3 | opened | opened | opened | identical; white 12735.0 / 16383.0 |
| v2_Canon-EOS-R8.CR3 | opened | opened | opened | identical; white 12735.0 / 16383.0 |
| v2_Fujifilm-X-T6-Compressed.RAF | refused | opened | opened |  |
| v2_Fujifilm-X-T6-Lossless.RAF | refused | opened | opened |  |
| v2_Fujifilm-X-T6-Uncompressed.RAF | refused | opened | opened |  |
| v2_Fujifilm-X100VI.RAF | opened | opened | opened | identical |
| v2_Nikon-Z8-HE-Star.NEF | refused | refused | opened |  |
| v2_Nikon-Z8-HE.NEF | refused | refused | opened |  |
| v2_Nikon-Z8-Lossless.NEF | opened | opened | opened | 27.4516% identical; white 15892.0 / 16383.0 |
| v2_Sony-a6700.ARW | opened | opened | opened | identical; white 15360.0 / 16383.0 |
| v2_Sony-a7IV-Compressed.ARW | opened | opened | opened | 30.4474% identical; white 15360.0 / 16383.0 |
| v2_Sony-a7IV-Lossless.ARW | opened | opened | opened | identical; white 15360.0 / 16383.0 |
| v2_Sony-a7IV-Uncompressed.ARW | opened | opened | opened | identical; white 15360.0 / 16383.0 |
| v2_Sony-a7RV.ARW | opened | opened | opened | identical; white 15360.0 / 16383.0 |
