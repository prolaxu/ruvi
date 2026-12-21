// One instanced quad per box: rounded rect, vertical gradient, border,
// soft drop shadow, and an optional rounded clip rect (used by ripples).

struct Globals {
    screen_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> globals: Globals;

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
    // border width, clip radius, unused, unused
    @location(7) extra: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) bg_start: vec4<f32>,
    @location(3) bg_end: vec4<f32>,
    @location(4) shadow_color: vec4<f32>,
    @location(5) style: vec4<f32>,
    @location(6) border_color: vec4<f32>,
    // Clip rect relative to the box center: center xy, half size zw.
    @location(7) clip: vec4<f32>,
    // Border width, clip radius.
    @location(8) extra: vec2<f32>,
};

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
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
    let uv = corners[v_idx];

    let blur = inst.style.y;
    let margin = blur * 2.0 + abs(inst.style.z) + abs(inst.style.w) + 2.0;
    let size = inst.rect.zw;
    let expanded_pos = inst.rect.xy - vec2<f32>(margin);
    let expanded_size = size + vec2<f32>(margin * 2.0);
    let world_pos = expanded_pos + uv * expanded_size;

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
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let radius = min(in.style.x, min(in.half_size.x, in.half_size.y));
    let blur = max(in.style.y, 0.001);
    let shadow_offset = in.style.zw;
    let border = in.extra.x;

    let d_shadow = sd_rounded_box(in.local_pos - shadow_offset, in.half_size, radius);
    let shadow = premul(in.shadow_color) * (1.0 - smoothstep(-blur, blur, d_shadow));

    let d_box = sd_rounded_box(in.local_pos, in.half_size, radius);
    let box_alpha = 1.0 - smoothstep(-0.5, 0.5, d_box);

    let t = clamp((in.local_pos.y + in.half_size.y) / (in.half_size.y * 2.0), 0.0, 1.0);
    var fill = premul(mix(in.bg_start, in.bg_end, t));
    if (border > 0.0) {
        let inside = 1.0 - smoothstep(-0.5, 0.5, d_box + border);
        fill = mix(premul(in.border_color), fill, inside);
    }
    fill = fill * box_alpha;

    // Box over its own shadow, both premultiplied.
    var out = fill + shadow * (1.0 - fill.a);

    if (in.clip.z > 0.0) {
        let half = in.clip.zw;
        let d_clip = sd_rounded_box(in.local_pos - in.clip.xy, half, min(in.extra.y, min(half.x, half.y)));
        out = out * (1.0 - smoothstep(-0.5, 0.5, d_clip));
    }

    return vec4<f32>(out.rgb / max(out.a, 0.0001), out.a);
}
