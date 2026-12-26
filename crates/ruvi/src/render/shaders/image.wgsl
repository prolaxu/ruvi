// One instanced quad per picture: the texture inside a rounded rect, with an
// optional rounded clip rect, like boxes.

struct Globals {
    screen_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    // u0, v0, u1, v1: the part of the picture shown.
    @location(1) uv: vec4<f32>,
    // x, y, w, h; w == 0 means no clip
    @location(2) clip: vec4<f32>,
    // corner radius, clip radius, opacity, a bit for each round corner
    @location(3) style: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) clip: vec4<f32>,
    @location(4) style: vec4<f32>,
};

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@vertex
fn vs_main(@builtin(vertex_index) v_idx: u32, inst: Instance) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let c = corners[v_idx];
    let size = inst.rect.zw;
    let world = inst.rect.xy + c * size;
    var out: VertexOut;
    out.clip_pos = vec4<f32>(
        (world.x / globals.screen_size.x) * 2.0 - 1.0,
        1.0 - (world.y / globals.screen_size.y) * 2.0,
        0.0,
        1.0,
    );
    let center = inst.rect.xy + size * 0.5;
    out.local_pos = world - center;
    out.half_size = size * 0.5;
    out.uv = mix(inst.uv.xy, inst.uv.zw, c);
    out.clip = vec4<f32>(inst.clip.xy + inst.clip.zw * 0.5 - center, inst.clip.zw * 0.5);
    out.style = inst.style;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(tex, samp, in.uv);
    let side = select(0u, 1u, in.local_pos.x > 0.0);
    let corner = select(side, 3u - side, in.local_pos.y > 0.0);
    let round = ((u32(in.style.w + 0.5) >> corner) & 1u) == 1u;
    let radius = select(0.0, min(in.style.x, min(in.half_size.x, in.half_size.y)), round);
    var mask = 1.0 - smoothstep(-0.5, 0.5, sd_rounded_box(in.local_pos, in.half_size, radius));
    if (in.clip.z > 0.0) {
        let half = in.clip.zw;
        let d = sd_rounded_box(in.local_pos - in.clip.xy, half, min(in.style.y, min(half.x, half.y)));
        mask = mask * (1.0 - smoothstep(-0.5, 0.5, d));
    }
    return vec4<f32>(color.rgb, color.a * mask * in.style.z);
}
