/*
    "Accretion" by @XorDev (ported from Shadertoy GLSL to WGSL)

    I discovered an interesting refraction effect
    by adding the raymarch iterator to the turbulence!
    https://x.com/XorDev/status/1936884244128661986
*/

// Shadertoy-style uniforms (only the ones this shader uses).
struct Uniforms {
    iResolution: vec3<f32>, // xy: viewport resolution in pixels, z: pixel aspect ratio
    iTime: f32,             // shader clock in seconds (runs faster while the mouse moves)
    iMouse: vec4<f32>,      // xy: smoothed pointer, -1..1 with +y up; z: motion energy; w: unused
};

// Interaction tuning.
const TILT_YAW: f32 = 0.30;      // radians of camera turn at the left/right edge
const TILT_PITCH: f32 = 0.20;    // radians of camera turn at the top/bottom edge
const TURBULENCE_BOOST: f32 = 0.12; // extra turbulence per unit of energy
const GLOW_RADIUS: f32 = 0.35;   // cursor glow size, as a fraction of screen height
const GLOW_STRENGTH: f32 = 0.9;  // cursor glow brightness boost (before tonemapping)

@group(0) @binding(0) var<uniform> u: Uniforms;

// Fullscreen triangle: covers the whole viewport with 3 vertices, no vertex buffer.
@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    // Shadertoy's fragCoord has its origin at the bottom-left; WGSL's is top-left.
    let I = vec2<f32>(frag_coord.x, u.iResolution.y - frag_coord.y);

    let mouse = u.iMouse.xy;
    let energy = u.iMouse.z;

    // Ray direction, turned towards the pointer (yaw around y, then pitch around x).
    var dir = normalize(vec3<f32>(I + I, 0.0) - u.iResolution.xyx);
    let yaw = mouse.x * TILT_YAW;
    let pitch = mouse.y * TILT_PITCH;
    dir = vec3<f32>(dir.x * cos(yaw) - dir.z * sin(yaw), dir.y, dir.x * sin(yaw) + dir.z * cos(yaw));
    dir = vec3<f32>(dir.x, dir.y * cos(pitch) - dir.z * sin(pitch), dir.y * sin(pitch) + dir.z * cos(pitch));

    // Turbulence gets a little wilder while the mouse is moving.
    let turbulence = 1.0 + TURBULENCE_BOOST * energy;

    var O = vec4<f32>(0.0);
    // Raymarch depth
    var z = 0.0;
    // Step distance
    var d = 0.0;

    // Raymarch 20 steps (GLSL: `for(O*=i; i++<2e1; )` -> i = 1..20 inside the body)
    for (var i = 1.0; i <= 20.0; i += 1.0) {
        // Sample point (from ray direction)
        var p = z * dir + 0.1;

        // Polar coordinates and additional transformations
        p = vec3<f32>(atan2(p.y / 0.2, p.x) * 2.0, p.z / 3.0, length(p.xy) - 5.0 - z * 0.2);

        // Apply turbulence and refraction effect (GLSL: `d++<7.` -> d = 1..7)
        for (var s = 1.0; s <= 7.0; s += 1.0) {
            p += sin(p.yzx * s + u.iTime + 0.3 * i) / s * turbulence;
        }

        // Distance to cylinder and waves with refraction
        d = length(vec4<f32>(0.4 * cos(p) - 0.4, p.z));
        z += d;

        // Coloring and brightness
        O += (1.0 + cos(p.x + i * 0.4 + z + vec4<f32>(6.0, 1.0, 2.0, 0.0))) / d;
    }

    // Light up the disk around the cursor (aspect-correct, in screen-height units).
    let cursor_px = (mouse * 0.5 + 0.5) * u.iResolution.xy;
    let to_cursor = (I - cursor_px) / u.iResolution.y;
    O *= 1.0 + GLOW_STRENGTH * exp(-dot(to_cursor, to_cursor) / (GLOW_RADIUS * GLOW_RADIUS));

    // Tanh tonemap
    O = tanh(O * O / 400.0);
    return vec4<f32>(O.rgb, 1.0);
}
