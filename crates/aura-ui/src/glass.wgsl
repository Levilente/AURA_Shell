// AURA Glass material shader (M2).
//
// One fullscreen triangle draws the procedural wallpaper and up to two glass
// layers (a frosted main panel and a soft-acrylic dock). Backdrop blur is a
// multi-tap golden-angle disc sample of the wallpaper function. The tap count,
// blur radius, shadow and tint strength come from the CPU side (theme + profile).

struct Params {
    resolution: vec4<f32>, // xy = target size px, z = time s, w = dpi scale
    base: vec4<f32>,       // rgb = wallpaper base (target color space)
    accent: vec4<f32>,     // rgb = wallpaper accent
    glass_tint: vec4<f32>, // rgb = frosted tint, a = tint strength
    glass_rect: vec4<f32>, // xy = panel center uv, zw = half size in y units
    dock_rect: vec4<f32>,  // xy = dock center uv, zw = half size in y units
    fx: vec4<f32>,         // x = blur radius, y = shadow strength, z = border strength, w = reveal 0..1
    misc: vec4<f32>,       // x = dark flag, y = reduced transparency, z = blur taps, w = dock tint strength
};

@group(0) @binding(0) var<uniform> p: Params;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    return vec4<f32>(corners[idx], 0.0, 1.0);
}

fn wallpaper(uv: vec2<f32>) -> vec3<f32> {
    let aspect = p.resolution.x / max(p.resolution.y, 1.0);
    let q = vec2<f32>(uv.x * aspect, uv.y);
    let c1 = vec2<f32>(0.30 * aspect, 0.28);
    let c2 = vec2<f32>(0.80 * aspect, 0.74);
    let glow1 = smoothstep(0.55, 0.0, distance(q, c1));
    let glow2 = smoothstep(0.62, 0.0, distance(q, c2));
    var col = p.base.rgb;
    col = col + p.accent.rgb * glow1 * 0.42;
    col = col + p.accent.rgb * vec3<f32>(0.65, 0.85, 1.0) * glow2 * 0.30;
    let wave = sin(q.x * 46.0 + p.resolution.z * 0.35) * sin(q.y * 46.0 - p.resolution.z * 0.22);
    col = col + vec3<f32>(0.035, 0.04, 0.05) * wave;
    let vig = 1.0 - 0.30 * distance(uv, vec2<f32>(0.5, 0.5));
    return max(col * vig, vec3<f32>(0.0));
}

fn sd_round_box(pt: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(pt) - half_size + vec2<f32>(radius, radius);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

fn glass_layer(
    under: vec3<f32>,
    uv: vec2<f32>,
    aspect: f32,
    rect: vec4<f32>,
    tint: vec3<f32>,
    tint_strength: f32,
    blur_radius: f32,
    shadow: f32,
    border: f32
) -> vec3<f32> {
    let centered = vec2<f32>((uv.x - rect.x) * aspect, uv.y - rect.y);
    let half_size = vec2<f32>(rect.z * aspect, rect.w);
    let radius = min(half_size.x, half_size.y) * 0.22;
    let d = sd_round_box(centered, half_size, radius);

    // Soft drop shadow under the layer.
    let shadow_d = sd_round_box(centered - vec2<f32>(0.0, 0.014), half_size, radius);
    let shadow_a = smoothstep(0.06, -0.004, shadow_d) * shadow * 0.55;
    var col = under * (1.0 - shadow_a);

    if (d < 0.004) {
        let inside = smoothstep(0.004, 0.0, d);
        var sampled = wallpaper(uv);
        let taps = u32(max(p.misc.z, 1.0));
        if (p.misc.y < 0.5 && blur_radius > 0.0001 && taps > 1u) {
            var acc = vec3<f32>(0.0);
            for (var i: u32 = 0u; i < taps; i = i + 1u) {
                let ang = f32(i) * 2.39996323;
                let r = blur_radius * sqrt((f32(i) + 0.5) / f32(taps));
                let off = vec2<f32>(cos(ang), sin(ang)) * r;
                acc = acc + wallpaper(uv + off);
            }
            sampled = acc / f32(taps);
        }
        var glass = mix(sampled, tint, clamp(tint_strength, 0.0, 1.0));
        let rim = smoothstep(-0.014, 0.0, d);
        glass = glass + vec3<f32>(1.0, 1.0, 1.0) * rim * 0.16 * border;
        col = mix(col, glass, inside);
    }
    return col;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(p.resolution.xy, vec2<f32>(1.0));
    let uv = pos.xy / res;
    let aspect = res.x / res.y;

    var col = wallpaper(uv);

    // Reveal: panel slides up and fades in with fx.w (0..1).
    let reveal = clamp(p.fx.w, 0.0, 1.0);
    let slide = (1.0 - reveal) * 0.10;

    var panel = p.glass_rect;
    panel.y = panel.y + slide;
    col = glass_layer(col, uv, aspect, panel, p.glass_tint.rgb, p.glass_tint.a * reveal, p.fx.x, p.fx.y, p.fx.z);

    var dock = p.dock_rect;
    dock.y = dock.y + slide * 0.5;
    let dock_tint = mix(p.glass_tint.rgb, p.base.rgb, 0.35);
    col = glass_layer(col, uv, aspect, dock, dock_tint, p.misc.w * reveal, p.fx.x * 0.6, p.fx.y * 0.8, p.fx.z);

    return vec4<f32>(col, 1.0);
}
