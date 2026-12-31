// SPDX-FileCopyrightText: 2026 Abyssinian Systems
// SPDX-License-Identifier: GPL-3.0-or-later

// A flat C view of what LibRaw hands back after unpack(). Nothing is developed here, except in
// lr_reference, which makes the picture that our own develop step is compared with.

#include "libraw/libraw.h"
#include <cstring>

extern "C" {

struct LrOut {
  int err, warnings, data_errors;
  unsigned decoder_flags;
  int raw_w, raw_h, left, top, w, h, flip;
  int cpp, stride, is_float;
  int pat_w, pat_h;
  int pattern[36];
  float black[36];
  float white[4];
  float wb[4];
  float xyz_to_cam[12];
  int crop[4];
  int rotated;
  unsigned dng_version;
  char make[64], model[64], decoder[64];
};

static int plane(LibRaw &lr, int c) {
  char d = lr.imgdata.idata.cdesc[c];
  return d == 'R' ? 0 : d == 'G' ? 1 : d == 'B' ? 2 : 3 + c;
}

void *lr_decode(const void *buf, size_t len, LrOut *o) {
  memset(o, 0, sizeof *o);
  LibRaw *lr = new LibRaw();
  o->err = lr->open_buffer((void *)buf, len);
  if (!o->err) {
    libraw_decoder_info_t info;
    if (!lr->get_decoder_info(&info)) {
      o->decoder_flags = info.decoder_flags;
      if (info.decoder_name) strncpy(o->decoder, info.decoder_name, 63);
    }
    strncpy(o->make, lr->imgdata.idata.normalized_make, 63);
    strncpy(o->model, lr->imgdata.idata.normalized_model, 63);
    o->err = lr->unpack();
  }
  o->warnings = lr->imgdata.process_warnings;
  o->data_errors = lr->error_count();
  if (o->err) return lr;

  auto &s = lr->imgdata.sizes;
  auto &c = lr->imgdata.color;
  auto &r = lr->imgdata.rawdata;
  o->raw_w = s.raw_width, o->raw_h = s.raw_height;
  o->left = s.left_margin, o->top = s.top_margin, o->w = s.width, o->h = s.height;
  o->flip = s.flip;
  o->dng_version = lr->imgdata.idata.dng_version;
  o->rotated = lr->is_fuji_rotated();
  int bytes = 2;
  if (r.raw_image) o->cpp = 1;
  else if (r.color3_image) o->cpp = 3;
  else if (r.color4_image) o->cpp = 4;
  else {
    o->is_float = 1, bytes = 4;
    o->cpp = r.float_image ? 1 : r.float3_image ? 3 : r.float4_image ? 4 : 0;
  }
  o->stride = s.raw_pitch / (bytes * (o->cpp ? o->cpp : 1));
  bool xt = lr->imgdata.idata.filters == 9;
  o->pat_w = o->pat_h = xt ? 6 : (o->cpp == 1 && lr->imgdata.idata.filters) ? 2 : 1;
  unsigned bh = c.cblack[4], bw = c.cblack[5];
  for (int y = 0; y < o->pat_h; y++)
    for (int x = 0; x < o->pat_w; x++) {
      int col = lr->COLOR(y, x), i = y * o->pat_w + x;
      if (col > 3) col = 1;
      o->pattern[i] = plane(*lr, col);
      o->black[i] = c.black + c.cblack[col] +
                    (bh && bw ? c.cblack[6 + (y % bh) * bw + x % bw] : 0);
    }
  for (int i = 0; i < 4; i++) {
    o->white[i] = o->is_float ? c.fmaximum : c.maximum;
    o->wb[i] = c.cam_mul[i];
    for (int j = 0; j < 3; j++) o->xyz_to_cam[i * 3 + j] = c.cam_xyz[i][j];
  }
  // LibRaw leaves these two empty for many DNGs and keeps the file's own tags elsewhere.
  if (o->dng_version && !o->xyz_to_cam[0]) {
    int i = c.dng_color[1].illuminant == LIBRAW_WBI_D65 ? 1 : 0;
    for (int n = 0; n < 9; n++) o->xyz_to_cam[n] = c.dng_color[i].colormatrix[n / 3][n % 3];
  }
  if (!(o->wb[0] > 0 && o->wb[1] > 0 && o->wb[2] > 0))
    for (int i = 0; i < 3; i++) {
      float n = c.dng_levels.asshotneutral[i];
      o->wb[i] = n > 0 ? 1 / n : 0;
    }
  auto &k = s.raw_inset_crops[0];
  o->crop[0] = k.cleft, o->crop[1] = k.ctop, o->crop[2] = k.cwidth, o->crop[3] = k.cheight;
  return lr;
}

const void *lr_pixels(void *h) {
  auto &r = ((LibRaw *)h)->imgdata.rawdata;
  if (r.raw_image) return r.raw_image;
  if (r.color3_image) return r.color3_image;
  if (r.color4_image) return r.color4_image;
  if (r.float_image) return r.float_image;
  if (r.float3_image) return r.float3_image;
  return r.float4_image;
}

// LibRaw's own rendering: camera white balance, linear sRGB, 16 bits, no brightening, no rotation.
int lr_reference(void *h, int *w, int *ht, unsigned short **out) {
  LibRaw *lr = (LibRaw *)h;
  auto &p = lr->imgdata.params;
  p.use_camera_wb = 1, p.use_auto_wb = 0, p.no_auto_bright = 1, p.output_bps = 16;
  p.gamm[0] = p.gamm[1] = 1, p.output_color = 1, p.user_flip = 0, p.user_qual = 3;
  p.adjust_maximum_thr = 0, p.highlight = 0;
  int e = lr->dcraw_process();
  if (e) return e;
  libraw_processed_image_t *img = lr->dcraw_make_mem_image(&e);
  if (!img) return e ? e : -1;
  if (img->colors != 3 || img->bits != 16) { LibRaw::dcraw_clear_mem(img); return -8; }
  *w = img->width, *ht = img->height;
  size_t n = (size_t)img->width * img->height * 3;
  *out = new unsigned short[n];
  memcpy(*out, img->data, n * 2);
  LibRaw::dcraw_clear_mem(img);
  return 0;
}
void lr_free_reference(unsigned short *p) { delete[] p; }
void lr_close(void *h) { delete (LibRaw *)h; }
const char *lr_error(int e) { return libraw_strerror(e); }
const char *lr_version() { return LibRaw::version(); }
}
