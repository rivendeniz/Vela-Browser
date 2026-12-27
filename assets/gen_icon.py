import math, os, struct, zlib

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
os.makedirs(OUT_DIR, exist_ok=True)

def clamp(x, a=0.0, b=1.0):
    return a if x < a else (b if x > b else x)

def mix(a, b, t):
    return a + (b - a) * t

def mix_rgb(c1, c2, t):
    return (
        mix(c1[0], c2[0], t),
        mix(c1[1], c2[1], t),
        mix(c1[2], c2[2], t),
    )

def sdf_round_rect(px, py, cx, cy, hw, hh, r):
    qx = abs(px - cx) - hw + r
    qy = abs(py - cy) - hh + r
    return math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - r

def point_in_poly(x, y, poly):
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / ((yj - yi) + 1e-12) + xi):
            inside = not inside
        j = i
    return inside

def dist_to_poly_edge(x, y, poly):
    best = 1e9
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        dx, dy = x2 - x1, y2 - y1
        l2 = dx * dx + dy * dy + 1e-12
        t = clamp(((x - x1) * dx + (y - y1) * dy) / l2)
        px, py = x1 + t * dx, y1 + t * dy
        d = math.hypot(x - px, y - py)
        if d < best:
            best = d
    return best

def blend(dst, src_rgb, src_a):
    sa = clamp(src_a)
    da = dst[3]
    out_a = sa + da * (1.0 - sa)
    if out_a < 1e-6:
        return (0.0, 0.0, 0.0, 0.0)
    return (
        (src_rgb[0] * sa + dst[0] * da * (1.0 - sa)) / out_a,
        (src_rgb[1] * sa + dst[1] * da * (1.0 - sa)) / out_a,
        (src_rgb[2] * sa + dst[2] * da * (1.0 - sa)) / out_a,
        out_a,
    )

# Sculptural VELA twin-wing "V" emblem polygons (512x512 coordinate space)
SAIL_L = [(108, 134), (196, 134), (268, 358), (224, 398)]
SAIL_R = [(404, 134), (316, 134), (244, 358), (288, 398)]
INNER_V = [(256, 218), (294, 134), (328, 134), (256, 312), (184, 134), (218, 134)]

def sample_pixel(x, y):
    d_bg = sdf_round_rect(x, y, 256, 256, 236, 236, 116)
    alpha_bg = clamp(0.5 - d_bg * 0.55)
    col = (0.0, 0.0, 0.0, 0.0)
    if alpha_bg > 0:
        t_bg = clamp((x + y) / 1024.0)
        bg_rgb = mix_rgb((14, 21, 40), (5, 6, 13), t_bg)
        dist_g = math.hypot(x - 256, y - 248)
        glow_t = math.exp(-(dist_g * dist_g) / (2 * 145 * 145))
        bg_rgb = mix_rgb(bg_rgb, (99, 102, 241), glow_t * 0.28)
        col = blend(col, bg_rgb, alpha_bg)

        d_rim = abs(d_bg + 3.0) - 3.0
        rim_a = clamp(1.0 - d_rim * 0.65)
        if rim_a > 0:
            rt = clamp((x + y) / 1024.0)
            rim_rgb = mix_rgb((56, 189, 248), (168, 85, 247), rt)
            col = blend(col, rim_rgb, rim_a * 0.68 * alpha_bg)

    for poly in (SAIL_L, SAIL_R):
        d = dist_to_poly_edge(x, y, poly)
        if d < 30:
            ga = math.exp(-(d * d) / (2 * 11 * 11)) * 0.20
            col = blend(col, (56, 189, 248), ga * alpha_bg)

    inside = point_in_poly(x, y, SAIL_L)
    d = dist_to_poly_edge(x, y, SAIL_L)
    a = clamp(0.5 + (d if inside else -d) * 0.85)
    if a > 0:
        t = clamp((y - 134) / 264.0)
        col = blend(col, mix_rgb((56, 189, 248), (139, 92, 246), t), a)

    inside = point_in_poly(x, y, SAIL_R)
    d = dist_to_poly_edge(x, y, SAIL_R)
    a = clamp(0.5 + (d if inside else -d) * 0.85)
    if a > 0:
        t = clamp((y - 134) / 264.0)
        col = blend(col, mix_rgb((168, 85, 247), (34, 211, 238), t), a)

    inside = point_in_poly(x, y, INNER_V)
    d = dist_to_poly_edge(x, y, INNER_V)
    a = clamp(0.5 + (d if inside else -d) * 0.9)
    if a > 0:
        t = clamp((y - 134) / 178.0)
        col = blend(col, mix_rgb((255, 255, 255), (219, 234, 254), t * 0.5), a)

    return col

def render_rgba(size):
    out = bytearray(size * size * 4)
    scale = 512.0 / size
    offsets = (0.25, 0.75)
    idx = 0
    for py in range(size):
        for px in range(size):
            r = g = b = a = 0.0
            for oy in offsets:
                for ox in offsets:
                    sr, sg, sb, sa = sample_pixel((px + ox) * scale, (py + oy) * scale)
                    r += sr * sa
                    g += sg * sa
                    b += sb * sa
                    a += sa
            a /= 4.0
            if a > 1e-6:
                r = r / (4.0 * a)
                g = g / (4.0 * a)
                b = b / (4.0 * a)
            out[idx] = int(clamp(r, 0, 255))
            out[idx + 1] = int(clamp(g, 0, 255))
            out[idx + 2] = int(clamp(b, 0, 255))
            out[idx + 3] = int(clamp(a * 255, 0, 255))
            idx += 4
    return bytes(out)

def png_chunk(chunk_type, data):
    c = chunk_type + data
    return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)

def encode_png(size, rgba):
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw.extend(rgba[y * stride:(y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", idat) + png_chunk(b"IEND", b"")

def write_ico(path, sizes=(16, 32, 48, 64, 128, 256)):
    entries = []
    blobs = []
    offset = 6 + 16 * len(sizes)
    for s in sizes:
        rgba = render_rgba(s)
        blob = encode_png(s, rgba)
        if s == 256:
            with open(os.path.join(OUT_DIR, "vela.png"), "wb") as f:
                f.write(blob)
        w = 0 if s >= 256 else s
        h = 0 if s >= 256 else s
        entries.append(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(blob), offset))
        blobs.append(blob)
        offset += len(blob)
    header = struct.pack("<HHH", 0, 1, len(sizes))
    with open(path, "wb") as f:
        f.write(header)
        for e in entries:
            f.write(e)
        for b in blobs:
            f.write(b)

if __name__ == "__main__":
    write_ico(os.path.join(OUT_DIR, "vela.ico"))
    print("OK: vela.png and vela.ico created in", OUT_DIR)
