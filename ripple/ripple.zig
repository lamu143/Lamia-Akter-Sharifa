//! A small pond. Heights live in two grids that take turns: each step spreads
//! the older one into the newer one, then loses a little energy.

const w = 288;
const h = 112;
const cells = w * h;

var a: [cells]f32 = @splat(0);
var b: [cells]f32 = @splat(0);
var now: *[cells]f32 = &a;
var last: *[cells]f32 = &b;
var pixels: [cells * 4]u8 = @splat(0);

const Color = [3]f32;
var far: Color = .{ 0, 0, 0 };
var near: Color = .{ 0, 0, 0 };
var shine: Color = .{ 0, 0, 0 };
var shade: Color = .{ 0, 0, 0 };

export fn width() u32 {
    return w;
}

export fn height() u32 {
    return h;
}

export fn frame() [*]u8 {
    return &pixels;
}

/// Colors arrive as 0xRRGGBB, so the water can follow the light and dark themes.
export fn tint(top: u32, bottom: u32, lit: u32, dim: u32) void {
    far = split(top);
    near = split(bottom);
    shine = split(lit);
    shade = split(dim);
}

fn split(rgb: u32) Color {
    return .{
        @floatFromInt((rgb >> 16) & 255),
        @floatFromInt((rgb >> 8) & 255),
        @floatFromInt(rgb & 255),
    };
}

/// Push the water down in a soft round spot.
export fn drop(x: f32, y: f32, force: f32) void {
    const r: f32 = 7;
    for (0..h) |j| {
        for (0..w) |i| {
            const dx = @as(f32, @floatFromInt(i)) - x;
            const dy = @as(f32, @floatFromInt(j)) - y;
            const near_by = 1 - (dx * dx + dy * dy) / (r * r);
            if (near_by > 0) now[j * w + i] -= force * near_by * near_by;
        }
    }
}

/// How high the water stands at a point, so that things can float on it.
export fn level(x: f32, y: f32) f32 {
    const i: usize = @intFromFloat(@min(w - 1, @max(0, x)));
    const j: usize = @intFromFloat(@min(h - 1, @max(0, y)));
    return now[j * w + i];
}

export fn step() void {
    for (1..h - 1) |j| {
        for (1..w - 1) |i| {
            const k = j * w + i;
            const around = now[k - 1] + now[k + 1] + now[k - w] + now[k + w];
            last[k] = (around / 2 - last[k]) * 0.988;
        }
    }
    const spare = now;
    now = last;
    last = spare;
    paint();
}

/// Slopes facing the light shine, slopes facing away fall into shade.
fn paint() void {
    for (0..h) |j| {
        const down = @as(f32, @floatFromInt(j)) / h;
        for (0..w) |i| {
            const k = j * w + i;
            const left = if (i > 0) now[k - 1] else 0;
            const up = if (j > 0) now[k - w] else 0;
            const slope = (now[k] - left) + (now[k] - up);
            const across = @as(f32, @floatFromInt(i)) / w;
            const depth = down * 0.7 + across * 0.3;
            const mix = @min(0.85, @abs(slope) * 0.13);
            const toward = if (slope > 0) shine else shade;
            for (0..3) |c| {
                const base = far[c] + (near[c] - far[c]) * depth;
                pixels[k * 4 + c] = @intFromFloat(base + (toward[c] - base) * mix);
            }
            pixels[k * 4 + 3] = 255;
        }
    }
}
