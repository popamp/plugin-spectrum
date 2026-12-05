const BARS = 64.0;
const GAP = 0.1;
// Of a box's side.
const CORNER = 0.25;
const RISE_PER_SECOND = 0.25;
const FADE_PER_SECOND = 2.2;
const LAST_BIN = 511.0;

// The loudest bin of a bar. Hearing is logarithmic, so bars widen with pitch.
fn level_of(bar: f32) -> f32 {
    let first = u32(pow(LAST_BIN, bar / BARS));
    let last = max(first + 1u, u32(pow(LAST_BIN, (bar + 1.0) / BARS)));
    var level = 0.0;
    for (var bin = first; bin < min(last, 512u); bin += 1u) {
        level = max(level, audio.spectrum[bin]);
    }
    return level;
}

// The hue drifts on its own, so even a steady sound never leaves a still picture.
fn colour(uv: vec2f) -> vec3f {
    let hue = uv.x * 0.5 + frame.time * 0.03;
    return 0.5 + 0.5 * cos(6.2832 * (hue + vec3f(0.0, 0.33, 0.67)));
}

// How much of a pixel a solid bar covers: all of it or none.
fn line_cover(uv: vec2f, across: f32, level: f32) -> f32 {
    let in_bar = abs(fract(across) - 0.5) < 0.5 - GAP;
    return select(0.0, 1.0, in_bar && uv.y > 1.0 - level);
}

// A box's side, and the distance from one box to the next up: a box is
// as tall as the bar is wide, the gap above it as wide as the gap between bars.
fn box_size() -> vec2f {
    let column = frame.width / BARS;
    let side = column * (1.0 - 2.0 * GAP);
    return vec2f(side, side + max(column * 2.0 * GAP, 1.0));
}

// How high, in pixels, a bar's boxes go: to the box edge nearest the level.
fn boxes_top(level: f32) -> f32 {
    let pitch = box_size().y;
    return round(level * frame.height / pitch) * pitch;
}

// How much of a pixel the bar's boxes cover, edges smoothed by a pixel.
fn box_cover(pixel: vec2f, across: f32, level: f32) -> f32 {
    let size = box_size();
    let up = frame.height - pixel.y;
    if up >= boxes_top(level) {
        return 0.0;
    }
    let row = floor(up / size.y);
    let centre = vec2f((floor(across) + 0.5) * frame.width / BARS, frame.height - row * size.y - size.x * 0.5);
    let radius = size.x * CORNER;
    let q = abs(pixel - centre) - vec2f(size.x * 0.5 - radius);
    let outside = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - radius;
    return clamp(0.5 - outside, 0.0, 1.0);
}

@fragment fn fs(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let uv = at_pixel(position);
    let across = uv.x * BARS;
    let level = level_of(floor(across));
    let lit = select(line_cover(uv, across, level), box_cover(position.xy, across, level), BOXES);

    let from_below = uv + vec2f(0.0, RISE_PER_SECOND * frame.dt);
    let trail = textureSampleLevel(picture, linear_sampler, from_below, 0.0).rgb * exp(-FADE_PER_SECOND * frame.dt);
    // Below the top box the trail would fill the gaps between boxes.
    let under_boxes = BOXES && frame.height - position.y < boxes_top(level);
    let behind = select(trail, vec3f(0.0), under_boxes);

    return vec4f(mix(behind, colour(uv), lit), 1.0);
}
