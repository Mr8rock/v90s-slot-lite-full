/*
 * boot-splash for slot-lite-v90s — "cartridge insert" transition
 *
 * Draws a 640x480 animated frame on /dev/fb0 while Slot Lite R31 starts.
 * Handles the V90S 640x960 virtual (double-buffered) framebuffer by writing
 * both buffers on every frame, so there is no flicker or half-updated frame.
 *
 * Build: zig cc -target aarch64-linux-gnu -static -O2 v90s-boot-splash.c -o boot-splash
 */
#include <fcntl.h>
#include <linux/fb.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

#define W 640
#define H 480
#define DURATION_MS 3600

/* fbdev reports rgba 8/16,8/8,8/0,8/24 -> memory bytes are [B, G, R, A] */
static inline uint32_t RGB(int r, int g, int b) {
    return 0xff000000u | ((uint32_t)(r & 255) << 16) |
           ((uint32_t)(g & 255) << 8) | (uint32_t)(b & 255);
}

static int g_stride = W;
static int g_yoff = 0;   /* back buffer offset: 0 or 480 */
static uint32_t *g_fb = NULL;

static inline void px(int x, int y, uint32_t c) {
    if (x < 0 || x >= W || y < 0 || y >= H) return;
    /* NEVER write the currently displayed buffer: draw off-screen only. */
    g_fb[(y + g_yoff) * g_stride + x] = c;
}

static inline void blend(int x, int y, uint32_t c, int a) {
    if (a <= 0) return;
    if (a >= 256) { px(x, y, c); return; }
    if (x < 0 || x >= W || y < 0 || y >= H) return;
    uint32_t d = g_fb[(y + g_yoff) * g_stride + x];
    int dr = (d >> 16) & 255, dg = (d >> 8) & 255, db = d & 255;
    int sr = (c >> 16) & 255, sg = (c >> 8) & 255, sb = c & 255;
    int nr = dr + ((sr - dr) * a >> 8);
    int ng = dg + ((sg - dg) * a >> 8);
    int nb = db + ((sb - db) * a >> 8);
    px(x, y, RGB(nr, ng, nb));
}

/* 5x7 bitmap font: uppercase A-Z, digits, and a few symbols */
static const unsigned char FONT[][7] = {
    ['A'] = {0x0E,0x11,0x11,0x1F,0x11,0x11,0x11},
    ['B'] = {0x1E,0x11,0x11,0x1E,0x11,0x11,0x1E},
    ['C'] = {0x0E,0x11,0x10,0x10,0x10,0x11,0x0E},
    ['D'] = {0x1E,0x11,0x11,0x11,0x11,0x11,0x1E},
    ['E'] = {0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F},
    ['F'] = {0x1F,0x10,0x10,0x1E,0x10,0x10,0x10},
    ['G'] = {0x0E,0x11,0x10,0x17,0x11,0x11,0x0F},
    ['H'] = {0x11,0x11,0x11,0x1F,0x11,0x11,0x11},
    ['I'] = {0x0E,0x04,0x04,0x04,0x04,0x04,0x0E},
    ['J'] = {0x07,0x02,0x02,0x02,0x12,0x12,0x0C},
    ['K'] = {0x11,0x12,0x14,0x18,0x14,0x12,0x11},
    ['L'] = {0x10,0x10,0x10,0x10,0x10,0x10,0x1F},
    ['M'] = {0x11,0x1B,0x15,0x15,0x11,0x11,0x11},
    ['N'] = {0x11,0x19,0x15,0x13,0x11,0x11,0x11},
    ['O'] = {0x0E,0x11,0x11,0x11,0x11,0x11,0x0E},
    ['P'] = {0x1E,0x11,0x11,0x1E,0x10,0x10,0x10},
    ['Q'] = {0x0E,0x11,0x11,0x11,0x15,0x12,0x0D},
    ['R'] = {0x1E,0x11,0x11,0x1E,0x14,0x12,0x11},
    ['S'] = {0x0F,0x10,0x10,0x0E,0x01,0x01,0x1E},
    ['T'] = {0x1F,0x04,0x04,0x04,0x04,0x04,0x04},
    ['U'] = {0x11,0x11,0x11,0x11,0x11,0x11,0x0E},
    ['V'] = {0x11,0x11,0x11,0x11,0x11,0x0A,0x04},
    ['W'] = {0x11,0x11,0x11,0x15,0x15,0x1B,0x11},
    ['X'] = {0x11,0x11,0x0A,0x04,0x0A,0x11,0x11},
    ['Y'] = {0x11,0x11,0x0A,0x04,0x04,0x04,0x04},
    ['Z'] = {0x1F,0x01,0x02,0x04,0x08,0x10,0x1F},
    ['0'] = {0x0E,0x11,0x13,0x15,0x19,0x11,0x0E},
    ['1'] = {0x04,0x0C,0x04,0x04,0x04,0x04,0x0E},
    ['2'] = {0x0E,0x11,0x01,0x06,0x08,0x10,0x1F},
    ['3'] = {0x1E,0x01,0x01,0x0E,0x01,0x01,0x1E},
    ['4'] = {0x02,0x06,0x0A,0x12,0x1F,0x02,0x02},
    ['5'] = {0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E},
    ['6'] = {0x0E,0x10,0x10,0x1E,0x11,0x11,0x0E},
    ['7'] = {0x1F,0x01,0x02,0x04,0x08,0x08,0x08},
    ['8'] = {0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E},
    ['9'] = {0x0E,0x11,0x11,0x0F,0x01,0x01,0x0E},
    ['-'] = {0x00,0x00,0x00,0x1F,0x00,0x00,0x00},
    ['>'] = {0x10,0x08,0x04,0x02,0x04,0x08,0x10},
    ['.'] = {0x00,0x00,0x00,0x00,0x00,0x0C,0x0C},
    [' '] = {0},
};

static void text(const char *s, int x, int y, int scale, uint32_t c, int alpha) {
    int cx = x;
    for (; *s; s++) {
        unsigned char ch = (unsigned char)*s;
        if (ch >= 'a' && ch <= 'z') ch -= 32;
        const unsigned char *g = (ch < sizeof(FONT) / sizeof(FONT[0])) ? FONT[ch] : FONT[' '];
        for (int r = 0; r < 7; r++)
            for (int col = 0; col < 5; col++)
                if (g[r] & (1 << (4 - col)))
                    for (int sy = 0; sy < scale; sy++)
                        for (int sx = 0; sx < scale; sx++)
                            blend(cx + col * scale + sx, y + r * scale + sy, c, alpha);
        cx += 6 * scale;
    }
}

static int in_round_rect(int x, int y, int x0, int y0, int w, int h, int rad) {
    if (x < x0 || x >= x0 + w || y < y0 || y >= y0 + h) return 0;
    int dx = 0, dy = 0;
    if (x < x0 + rad) dx = x0 + rad - x;
    else if (x >= x0 + w - rad) dx = x - (x0 + w - rad - 1);
    if (y < y0 + rad) dy = y0 + rad - y;
    else if (y >= y0 + h - rad) dy = y - (y0 + h - rad - 1);
    if (dx && dy) return dx * dx + dy * dy <= rad * rad;
    return 1;
}

static void round_rect(int x0, int y0, int w, int h, int rad, uint32_t c, int alpha) {
    for (int y = y0; y < y0 + h; y++)
        for (int x = x0; x < x0 + w; x++)
            if (in_round_rect(x, y, x0, y0, w, h, rad)) blend(x, y, c, alpha);
}

static void round_border(int x0, int y0, int w, int h, int rad, int thick,
                         uint32_t c, int alpha) {
    for (int y = y0; y < y0 + h; y++)
        for (int x = x0; x < x0 + w; x++)
            if (in_round_rect(x, y, x0, y0, w, h, rad) &&
                !in_round_rect(x, y, x0 + thick, y0 + thick,
                               w - 2 * thick, h - 2 * thick, rad > thick ? rad - thick : 0))
                blend(x, y, c, alpha);
}

static void circle(int cx, int cy, int r, uint32_t c, int alpha) {
    int r2 = r * r;
    for (int y = cy - r; y <= cy + r; y++)
        for (int x = cx - r; x <= cx + r; x++) {
            int dx = x - cx, dy = y - cy;
            if (dx * dx + dy * dy <= r2) blend(x, y, c, alpha);
        }
}

static void ring(int cx, int cy, int r, int thick, uint32_t c, int alpha) {
    int r2 = r * r, ri2 = (r - thick) * (r - thick);
    for (int y = cy - r; y <= cy + r; y++)
        for (int x = cx - r; x <= cx + r; x++) {
            int d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            if (d2 <= r2 && d2 >= ri2) blend(x, y, c, alpha);
        }
}

static int ease_out(int t) {
    /* t in 0..256 -> 0..256, cubic ease-out */
    int u = 256 - t;
    return 256 - (u * u * u >> 16);
}

static void background(int ms) {
    uint32_t deep = RGB(11, 18, 15);
    uint32_t glow = RGB(36, 84, 60);
    int pulse = 210 + ((ms * 3 / 20) % 46); /* gentle breathing */

    for (int y = 0; y < H; y++) {
        int dy = y - 216;
        for (int x = 0; x < W; x++) {
            int dx = x - 320;
            /* elliptical soft radial glow, integer only */
            int d2 = (dx * dx >> 1) + (dy * dy * 3 >> 2);
            int a = (d2 < 170000) ? (170000 - d2) * pulse / 170000 / 5 : 0;
            if (a > 82) a = 82;
            uint32_t c = RGB(
                (deep & 255) + (((glow & 255) - (deep & 255)) * a >> 7),
                ((deep >> 8) & 255) + ((((glow >> 8) & 255) - ((deep >> 8) & 255)) * a >> 7),
                ((deep >> 16) & 255) + ((((glow >> 16) & 255) - ((deep >> 16) & 255)) * a >> 7));
            /* subtle scanlines */
            if ((y & 3) == 0) {
                c = RGB(((c >> 16) & 255) * 15 / 16, ((c >> 8) & 255) * 15 / 16,
                        (c & 255) * 15 / 16);
            }
            px(x, y, c);
        }
    }

    /* ambient drifting motes */
    uint32_t mote = RGB(84, 226, 152);
    for (int i = 0; i < 18; i++) {
        int mx = (i * 73 + 29 + (ms * (i % 3 + 1)) / 90) % W;
        int my = (i * 47 + 61 + ms / 40 + (i % 5) * 19) % H;
        blend(mx, my, mote, 50 + (i % 4) * 20);
        blend(mx + 1, my, mote, 30);
    }
}

static void cartridge(int ms) {
    /* 0..480ms slide-in with cubic ease-out */
    int t = ms < 480 ? ms * 256 / 480 : 256;
    int dy = 180 - (ease_out(t) * 180 >> 8);
    float alpha_f = ms < 220 ? (float)ms / 220.0f : 1.0f;
    int ca = (int)(alpha_f * 256);

    int cx = 320, cy = 196 + dy;
    int cw = 268, ch = 184;
    int x0 = cx - cw / 2, y0 = cy - ch / 2;

    uint32_t emerald = RGB(52, 214, 132);
    uint32_t emerald_hi = RGB(138, 255, 196);
    uint32_t body = RGB(27, 36, 32);
    uint32_t body_top = RGB(38, 50, 44);
    uint32_t outline = RGB(86, 118, 100);
    uint32_t paper = RGB(234, 232, 218);
    uint32_t ink = RGB(22, 40, 32);

    /* halo behind cartridge */
    for (int r = 150; r > 70; r -= 6) {
        ring(cx, cy, r, 6, emerald, 6 + (r < 110 ? 6 : 0));
    }

    /* subtle drop shadow */
    round_rect(x0 + 6, y0 + 10, cw, ch, 14, RGB(2, 6, 5), ca * 2 / 3);

    /* cartridge shell + two-tone top band */
    round_rect(x0, y0, cw, ch, 14, body, ca);
    round_rect(x0 + 2, y0 + 2, cw - 4, 34, 12, body_top, ca);
    round_border(x0, y0, cw, ch, 14, 2, outline, ca);
    round_border(x0 + 1, y0 + 1, cw - 2, ch - 2, 13, 1, emerald, ca / 3);

    /* shoulder notch along top edge */
    round_rect(x0 + 92, y0 - 5, cw - 184, 10, 4, body_top, ca);
    round_border(x0 + 92, y0 - 5, cw - 184, 10, 4, 1, outline, ca * 2 / 3);

    /* corner screws */
    for (int i = 0; i < 4; i++) {
        int sx = (i & 1) ? x0 + cw - 14 : x0 + 14;
        int sy = (i & 2) ? y0 + ch - 14 : y0 + 14;
        circle(sx, sy, 3, outline, ca);
        px(sx, sy, ink);
    }

    /* label sticker */
    int lx = x0 + 24, ly = y0 + 44, lw = cw - 48, lh = 84;
    round_rect(lx - 2, ly - 2, lw + 4, lh + 4, 7, emerald, ca * 3 / 4);
    round_rect(lx, ly, lw, lh, 6, paper, ca);
    round_rect(lx, ly, lw, 14, 6, emerald, ca);
    round_rect(lx, ly + 8, lw, 6, 0, emerald, ca);

    /* "SLOT" wordmark fades in with a sweep between 420ms and 900ms */
    int wa = ms < 420 ? 0 : (ms > 900 ? 256 : (ms - 420) * 256 / 480);
    if (wa > 0) {
        text("SLOT", lx + 50, ly + 24, 5, ink, ca * wa / 256);
        if (wa < 256) {
            int sweep = lx + 50 + (wa * 120 >> 8);
            for (int y = ly + 22; y < ly + 62; y++)
                for (int k = 0; k < 6; k++)
                    blend(sweep + k, y, emerald_hi, (6 - k) * 12);
        }
    }
    /* small subtitle on the label */
    if (ms > 700) {
        int a = (ms - 700) * 256 / 350;
        if (a > 256) a = 256;
        text("V90S", lx + 24, ly + 65, 2, RGB(48, 96, 74), ca * a / 256);
        text("GBA GBC GB", lx + lw - 72, ly + 68, 1, RGB(90, 120, 104), ca * a / 256);
    }

    /* twin reel hubs */
    for (int i = 0; i < 2; i++) {
        int rx = cx + (i ? 62 : -62);
        int ry = y0 + 146;
        int spin = (ms / 90 + i * 3) % 8;
        circle(rx, ry, 16, RGB(18, 26, 22), ca);
        ring(rx, ry, 16, 2, outline, ca);
        circle(rx, ry, 7, RGB(60, 82, 70), ca);
        static const int CX6[6] = { 6, 3, -3, -6, -3, 3 };
        static const int CY6[6] = { 0, 5,  5,  0, -5, -5 };
        for (int k = 0; k < 6; k++) {
            int idx = (k + spin) % 6;
            circle(rx + CX6[idx], ry + CY6[idx], 1, emerald_hi, ca * 3 / 4);
        }
    }

    /* gold contact fingers at the bottom, sliding in with the shell */
    for (int i = 0; i < 19; i++) {
        int gx = x0 + 34 + i * 11;
        round_rect(gx, y0 + ch - 9, 6, 12, 2, RGB(186, 152, 74), ca * 3 / 4);
    }

    /* thin emerald status glint running across the top band */
    int glint = (ms * 90 / 1000) % (cw + 80) - 40;
    for (int k = 0; k < 40; k++)
        blend(x0 + glint + k, y0 + 18, emerald_hi, (40 - k) * 2);
}

static void progress(int ms) {
    int bx0 = 150, bx1 = 490, by0 = 404, bh = 6;
    int w = bx1 - bx0;
    /* ease-in-out over 300ms..2350ms */
    int t = ms < 300 ? 0 : (ms > 2350 ? 256 : (ms - 300) * 256 / 2050);
    int prog = (t * t + 128) >> 9; /* smoothstep-ish */
    int fill = w * prog / 256;

    uint32_t slot_bg = RGB(28, 42, 36);
    uint32_t emerald = RGB(52, 214, 132);
    uint32_t hi = RGB(150, 255, 202);

    round_rect(bx0 - 1, by0 - 1, w + 2, bh + 2, 4, slot_bg, 220);
    round_rect(bx0, by0, fill > 0 ? fill : 2, bh, 3, emerald, 255);
    if (fill > 8) round_rect(bx0, by0, fill - 4, 2, 1, hi, 120);

    /* glowing leading dot */
    int hx = bx0 + fill;
    circle(hx, by0 + bh / 2, 6, emerald, 70);
    circle(hx, by0 + bh / 2, 3, hi, 230);

    /* caption below */
    int a = ms < 480 ? 0 : (ms > 800 ? 256 : (ms - 480) * 256 / 320);
    text("POWKIDDY V90S  -  KNULLI > SLOT", 172, 433, 2, RGB(118, 178, 148), a * 3 / 4);

    /* three subtle step pips above the bar */
    for (int i = 0; i < 3; i++) {
        int on = prog > i * 85;
        circle(310 + i * 10, 388, 2, on ? hi : slot_bg, on ? 220 : 180);
    }
}

int main(int argc, char **argv) {
    int single_ms = -1;
    if (argc >= 3 && strcmp(argv[1], "--frame") == 0) single_ms = atoi(argv[2]);
    int fd = open("/dev/fb0", O_RDWR);
    if (fd < 0) return 1;

    struct fb_var_screeninfo vi;
    struct fb_fix_screeninfo fi;
    if (ioctl(fd, FBIOGET_VSCREENINFO, &vi) || ioctl(fd, FBIOGET_FSCREENINFO, &fi)) {
        close(fd); return 2;
    }
    if (vi.bits_per_pixel != 32 || vi.xres < W || vi.yres < H) {
        close(fd); return 3;
    }
    size_t mapsize = fi.smem_len;
    uint8_t *mem = mmap(NULL, mapsize, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (mem == MAP_FAILED) { close(fd); return 4; }

    g_fb = (uint32_t *)mem;
    g_stride = fi.line_length / 4;
    int dual = (vi.yres_virtual >= H * 2 &&
                mapsize >= (size_t)(H * 2) * fi.line_length) ? 1 : 0;

    /* Pick the buffer that is NOT currently on screen, draw there, then
     * atomically flip with FBIOPAN_DISPLAY. This removes tearing/flicker. */
    if (dual) {
        struct fb_var_screeninfo cur;
        if (ioctl(fd, FBIOGET_VSCREENINFO, &cur) == 0)
            g_yoff = (cur.yoffset == 0) ? H : 0;
        else
            g_yoff = H;
    }

    /* Single-frame mode: paint both buffers identically once, then exit.
     * No loop, no pan, no further writes -> zero flicker by construction. */
    if (single_ms >= 0) {
        g_yoff = 0;
        background(single_ms);
        cartridge(single_ms);
        progress(single_ms);
        if (dual) {
            g_yoff = H;
            background(single_ms);
            cartridge(single_ms);
            progress(single_ms);
        }
        munmap(mem, mapsize);
        close(fd);
        return 0;
    }

    struct timespec t0;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    for (;;) {
        struct timespec now;
        clock_gettime(CLOCK_MONOTONIC, &now);
        long ms = (now.tv_sec - t0.tv_sec) * 1000 + (now.tv_nsec - t0.tv_nsec) / 1000000;
        if (ms > DURATION_MS) break;

        if (dual) {
            struct fb_var_screeninfo cur;
            if (ioctl(fd, FBIOGET_VSCREENINFO, &cur) == 0)
                g_yoff = (cur.yoffset == 0) ? H : 0;
            else
                g_yoff = (g_yoff == 0) ? H : 0;
        }
        background(ms);
        cartridge(ms);
        progress(ms);
        if (dual) {
            vi.yoffset = g_yoff;
            ioctl(fd, FBIOPAN_DISPLAY, &vi);
        }
        usleep(33000);
    }

    munmap(mem, mapsize);
    close(fd);
    return 0;
}
