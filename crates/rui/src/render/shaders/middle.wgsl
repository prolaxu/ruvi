// The even middle of a box, see `box.wgsl`: a color, or two from top to
// bottom. Most of a window's pixels are these, so nothing is worked out for
// them; a phone's GPU works out both sides of an `if`, so one shader with a
// short way through isn't enough.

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
    // left, top, right, bottom
    @location(8) middle: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) v_idx: u32, inst: BoxInstance) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let at = mix(inst.middle.xy, inst.middle.zw, corners[v_idx]);
    var out: VertexOut;
    out.clip_pos = vec4<f32>(
        (at.x / globals.screen_size.x) * 2.0 - 1.0,
        1.0 - (at.y / globals.screen_size.y) * 2.0,
        0.0,
        1.0,
    );
    let fill = mix(inst.bg_start, inst.bg_end, (at.y - inst.rect.y) / inst.rect.w);
    // Over its own shadow, which is even here.
    let shadow = inst.shadow_color.a * (1.0 - fill.a);
    let alpha = fill.a + shadow;
    let color = fill.rgb * fill.a + inst.shadow_color.rgb * shadow;
    out.color = vec4<f32>(color / max(alpha, 0.0001), alpha);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
