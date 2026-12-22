// AURA UI overlay shader (M3): rounded shapes and text on top of the glass layers.
// Coordinates arrive as physical pixels; the CPU already applied the DPI scale.

struct Screen {
    size: vec4<f32>, // xy = target size px
};

@group(0) @binding(0) var<uniform> screen: Screen;

fn to_clip(px: vec2<f32>) -> vec4<f32> {
    let s = max(screen.size.xy, vec2<f32>(1.0));
    let ndc = vec2<f32>(px.x / s.x * 2.0 - 1.0, 1.0 - px.y / s.y * 2.0);
    return vec4<f32>(ndc, 0.0, 1.0);
}

// ---- Rounded shapes ----

struct ShapeIn {
    @location(0) pos: vec2<f32>,
    @location(1) local: vec2<f32>,
    @location(2) size: vec2<f32>,
    @location(3) radius: f32,
    @location(4) color: vec4<f32>,
};

struct ShapeOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) radius: f32,
    @location(3) color: vec4<f32>,
};

@vertex
fn vs_shape(input: ShapeIn) -> ShapeOut {
    var out: ShapeOut;
    out.clip = to_clip(input.pos);
    out.local = input.local;
    out.size = input.size;
    out.radius = input.radius;
    out.color = input.color;
    return out;
}

@fragment
fn fs_shape(input: ShapeOut) -> @location(0) vec4<f32> {
    let p = input.local * input.size;
    let half_size = input.size * 0.5;
    let q = abs(p - half_size) - half_size + vec2<f32>(input.radius, input.radius);
    let dist = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - input.radius;
    let aa = 1.0 - smoothstep(-0.6, 0.6, dist);
    return vec4<f32>(input.color.rgb, input.color.a * aa);
}

// ---- Text (glyph atlas coverage) ----

@group(1) @binding(0) var atlas_tex: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;

struct TextIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct TextOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_text(input: TextIn) -> TextOut {
    var out: TextOut;
    out.clip = to_clip(input.pos);
    out.uv = input.uv;
    out.color = input.color;
    return out;
}

@fragment
fn fs_text(input: TextOut) -> @location(0) vec4<f32> {
    let coverage = textureSample(atlas_tex, atlas_sampler, input.uv).r;
    return vec4<f32>(input.color.rgb, input.color.a * coverage);
}
