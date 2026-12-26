// The edges of a box: rounded rect, vertical gradient, border, soft drop
// shadow, and an optional rounded clip rect (used by ripples). Four quads
// around its middle, which `middle.wgsl` fills, or all of a box without one.

struct Globals {
    screen_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> globals: Globals;

// Whether this is for boxes that are arcs, lines, or have a gradient that isn't
// from top to bottom, some corners that aren't round, or a dashed border. Few
// are, and without all that the others are cheaper.
override FANCY: bool;

struct BoxInstance {
    @location(0) rect: vec4<f32>,
    @location(1) bg_start: vec4<f32>,
    @location(2) bg_end: vec4<f32>,
    @location(3) shadow_color: vec4<f32>,
    // radius, shadow blur, shadow x, shadow y
    @location(4) style: vec4<f32>,
    @location(5) border_color: vec4<f32>,
    // x, y, w, h; w == 0 means no clip
    @location(6) clip: vec4<f32>,
    // border width, clip radius, arc start and length in turns (0: no arc;
    // 2 to 5: a line across the box, see `sd_line`; 6 to 8: a gradient to
    // the right, the bottom right and the bottom left; from 9 on 8 and a bit
    // for each round corner, 16 to 48 for such a gradient, 64 or 128 for a
    // dashed or dotted border)
    @location(7) extra: vec4<f32>,
    // left, top, right, bottom of the part to leave out
    @location(8) middle: vec4<f32>,
};

// Only the place differs within a box. The rest is `flat`: what isn't, a GPU
// works out for each pixel.
struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) @interpolate(flat) half_size: vec2<f32>,
    @location(2) @interpolate(flat) bg_start: vec4<f32>,
    @location(3) @interpolate(flat) bg_end: vec4<f32>,
    @location(4) @interpolate(flat) shadow_color: vec4<f32>,
    @location(5) @interpolate(flat) style: vec4<f32>,
    @location(6) @interpolate(flat) border_color: vec4<f32>,
    // Clip rect relative to the box center: center xy, half size zw.
    @location(7) @interpolate(flat) clip: vec4<f32>,
    // Border width, clip radius.
    @location(8) @interpolate(flat) extra: vec2<f32>,
    // Arc start and length, 16 bits each: GPUs pass on 31 numbers at most.
    // Without a length it is `extra.w`, if that is more than a line's.
    @location(9) @interpolate(flat) arc: u32,
};

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// How far `p` is outside a stroke `width` wide along a circle of radius `r`,
// from `start`, `turns` long, clockwise from the top, with round ends.
fn sd_arc(p: vec2<f32>, r: f32, width: f32, start: f32, turns: f32) -> f32 {
    let tau = 6.2831853;
    let at = fract(atan2(p.x, -p.y) / tau - start);
    if (turns >= 1.0 || at <= turns) {
        return abs(length(p) - r) - width * 0.5;
    }
    let a = start * tau;
    let b = (start + turns) * tau;
    let ends = min(distance(p, r * vec2<f32>(sin(a), -cos(a))), distance(p, r * vec2<f32>(sin(b), -cos(b))));
    return ends - width * 0.5;
}

// How far `p` is from the middle of a line across a box: from its top left
// (`kind` 2, 4) or bottom left (3, 5) to the other end, straight or (4, 5)
// curved, leaving and arriving level.
fn sd_line(p: vec2<f32>, half: vec2<f32>, kind: f32) -> f32 {
    let up = select(1.0, -1.0, kind == 3.0 || kind == 5.0);
    let a = vec2<f32>(-half.x, -half.y * up);
    if (kind < 3.5) {
        let along = clamp(dot(p - a, -2.0 * a) / max(dot(2.0 * a, 2.0 * a), 0.0001), 0.0, 1.0);
        return distance(p, a - 2.0 * a * along);
    }
    // A Bezier curve whose middle points are half way across, in short lines.
    var best = 1e9;
    var last = a;
    for (var i = 1; i <= 24; i++) {
        let t = f32(i) / 24.0;
        let s = 1.0 - t;
        let next = vec2<f32>(half.x * (t * t * t - s * s * s), a.y * (s * s * s + 3.0 * s * s * t - 3.0 * s * t * t - t * t * t));
        let d = next - last;
        let along = clamp(dot(p - last, d) / max(dot(d, d), 0.0001), 0.0, 1.0);
        best = min(best, distance(p, last + d * along));
        last = next;
    }
    return best;
}

// Whether `p`, on the border of a box, is on a dash (1) or between two (0). They
// are as long as makes both ends of a side a dash.
fn dash(p: vec2<f32>, half: vec2<f32>, border: f32, dots: bool) -> f32 {
    let far = half - abs(p);
    let across = far.y < far.x;
    let long = 2.0 * select(half.y, half.x, across);
    let at = select(p.y, p.x, across) + long * 0.5;
    let one = border * select(3.0, 1.0, dots);
    let step = (long - one) / max(round((long - one) / (border * select(5.0, 2.0, dots))), 1.0);
    let off = abs(at - one * 0.5 - step * round((at - one * 0.5) / max(step, 0.001)));
    return 1.0 - smoothstep(-0.5, 0.5, off - one * 0.5);
}

// Two numbers from 0 to 1 in one, and back. WGSL has functions for it, but
// OpenGL only since 4.2, and older computers have 3.3.
fn in_one(v: vec2<f32>) -> u32 {
    let n = vec2<u32>(floor(clamp(v, vec2<f32>(0.0), vec2<f32>(1.0)) * 65535.0 + 0.5));
    return n.x | (n.y << 16u);
}

fn two_of(n: u32) -> vec2<f32> {
    return vec2<f32>(f32(n & 0xffffu), f32(n >> 16u)) / 65535.0;
}

fn premul(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

@vertex
fn vs_main(@builtin(vertex_index) v_idx: u32, inst: BoxInstance) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let uv = corners[v_idx % 6u];

    // No more pixels than can show something: the box and its soft edge, its
    // shadow if it has one, and of those what the clip leaves.
    let size = inst.rect.zw;
    var low = inst.rect.xy - vec2<f32>(1.0);
    var high = inst.rect.xy + size + vec2<f32>(1.0);
    if (inst.shadow_color.a > 0.0) {
        let blur = inst.style.y + 1.0;
        low = min(low, inst.rect.xy + inst.style.zw - vec2<f32>(blur));
        high = max(high, inst.rect.xy + size + inst.style.zw + vec2<f32>(blur));
    }
    if (inst.clip.z > 0.0) {
        low = max(low, inst.clip.xy - vec2<f32>(1.0));
        high = max(low, min(high, inst.clip.xy + inst.clip.zw + vec2<f32>(1.0)));
    }
    // Above the middle, below it, left and right of it. Without one, all is
    // below.
    var hole = inst.middle;
    if (hole.z <= hole.x) {
        hole = vec4<f32>(low, low);
    }
    let part = v_idx / 6u;
    if (part == 0u) {
        high.y = hole.y;
    } else if (part == 1u) {
        low.y = hole.w;
    } else {
        low.y = hole.y;
        high.y = hole.w;
        if (part == 2u) {
            high.x = hole.x;
        } else {
            low.x = hole.z;
        }
    }
    let world_pos = mix(low, high, uv);

    let ndc = vec2<f32>(
        (world_pos.x / globals.screen_size.x) * 2.0 - 1.0,
        1.0 - (world_pos.y / globals.screen_size.y) * 2.0
    );

    var out: VertexOut;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local_pos = world_pos - (inst.rect.xy + size * 0.5);
    out.half_size = size * 0.5;
    out.bg_start = inst.bg_start;
    out.bg_end = inst.bg_end;
    out.shadow_color = inst.shadow_color;
    out.style = inst.style;
    out.border_color = inst.border_color;
    out.clip = vec4<f32>(inst.clip.xy + inst.clip.zw * 0.5 - (inst.rect.xy + size * 0.5), inst.clip.zw * 0.5);
    out.extra = inst.extra.xy;
    // A line has no arc and no corners: its kind goes in the radius.
    let line = inst.extra.w > 1.5 && inst.extra.w < 5.5;
    out.arc = select(in_one(inst.extra.zw), 0u, line || inst.extra.w == 0.0);
    // Nor has a gradient or the like, whose kind goes there instead.
    if (inst.extra.w > 5.5) {
        out.arc = u32(inst.extra.w + 0.5);
    }
    out.style.x = select(inst.style.x, -inst.extra.w, line);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var radius = min(max(in.style.x, 0.0), min(in.half_size.x, in.half_size.y));
    let border = in.extra.x;
    // A gradient (1 to 3), and from 4 on dashes (4) or dots (8).
    var kind = 0u;
    if (FANCY && in.arc > 5u && in.arc < 0x10000u) {
        kind = in.arc - 5u;
        if (in.arc > 8u) {
            kind = (in.arc - 8u) >> 4u;
            let low = select(0u, 2u, in.local_pos.y > 0.0);
            let side = select(0u, 1u, in.local_pos.x > 0.0);
            // From the top left, clockwise.
            let corner = select(side, 3u - side, low > 0u);
            radius = select(0.0, radius, (((in.arc - 8u) >> corner) & 1u) == 1u);
        }
    }

    let d_box = sd_rounded_box(in.local_pos, in.half_size, radius);
    let box_alpha = 1.0 - smoothstep(-0.5, 0.5, d_box);

    var arc = vec2<f32>(0.0);
    if (FANCY) {
        arc = two_of(in.arc);
    }
    let at = clamp((in.local_pos + in.half_size) / (in.half_size * 2.0), vec2<f32>(0.0), vec2<f32>(1.0));
    var t = at.y;
    if (FANCY && (kind & 3u) > 0u) {
        if ((kind & 3u) == 1u) {
            t = at.x;
        } else if ((kind & 3u) == 2u) {
            t = (at.x + at.y) * 0.5;
        } else {
            t = (1.0 - at.x + at.y) * 0.5;
        }
    }
    var fill = premul(mix(in.bg_start, in.bg_end, t));
    if (FANCY && in.style.x < -1.5) {
        let d_line = sd_line(in.local_pos, in.half_size - vec2<f32>(border), round(-in.style.x));
        fill = premul(in.border_color) * (1.0 - smoothstep(-0.5, 0.5, d_line - border * 0.5));
    } else if (FANCY && arc.y > 0.0) {
        let r = min(in.half_size.x, in.half_size.y) - border * 0.5;
        let d_arc = sd_arc(in.local_pos, r, border, arc.x, arc.y);
        let drawn = select(1.0, 0.0, arc.y < 0.001);
        let stroke = premul(in.border_color) * (1.0 - smoothstep(-0.5, 0.5, d_arc)) * drawn;
        fill = stroke + fill * (1.0 - stroke.a);
    } else if (border > 0.0) {
        var inside = 1.0 - smoothstep(-0.5, 0.5, d_box + border);
        if (FANCY && kind > 3u) {
            inside = 1.0 - (1.0 - inside) * dash(in.local_pos, in.half_size, border, kind > 7u);
        }
        fill = mix(premul(in.border_color), fill, inside);
    }
    fill = fill * box_alpha;

    // Box over its own shadow, both premultiplied.
    var out = fill;
    if (in.shadow_color.a > 0.0 && fill.a < 1.0) {
        let blur = max(in.style.y, 0.001);
        let d_shadow = sd_rounded_box(in.local_pos - in.style.zw, in.half_size, radius);
        let shadow = premul(in.shadow_color) * (1.0 - smoothstep(-blur, blur, d_shadow));
        out = out + shadow * (1.0 - fill.a);
    }

    if (in.clip.z > 0.0) {
        let half = in.clip.zw;
        let d_clip = sd_rounded_box(in.local_pos - in.clip.xy, half, min(in.extra.y, min(half.x, half.y)));
        out = out * (1.0 - smoothstep(-0.5, 0.5, d_clip));
    }

    return vec4<f32>(out.rgb / max(out.a, 0.0001), out.a);
}
