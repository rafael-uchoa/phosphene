// A being made of nothing but light: what one sees with closed eyes, awake. It has no body; it is a pattern that looks back.
#include "lib/math.hlsli"

// q: place in it, 1 is its rim   h: hue   mood: 0 calm .. 1 beside itself with joy   voice: how loudly it sings   seed: which one
float3 being(float2 q, float h, float mood, float voice, float seed, float t) {
    float r = length(q), a = atan2(q.y, q.x);
    if (r > 1.0) return 0;
    float edge = sq(1.0 - r * r);
    float breath = 1.0 + 0.10 * sin(t * 1.7 + seed) + 0.35 * voice;
    // the number of its petals changes when nobody expects it: one pattern melts into the next, and every second one turns the other way
    float beat = t * 0.13 + seed * 0.37, k = floor(beat), f = ease(0.7, 1.0, frac(beat));
    float2 n = 5.0 + floor(float2(hash11((int)k + (int)(seed * 17.0)), hash11((int)k + 1 + (int)(seed * 17.0))) * 5.0);
    float2 s = ((int)k & 1) ? float2(-1, 1) : float2(1, -1), v = s > 0.0 ? 1.0 : 0.7;
    // (time times something that changes would be a wild turn after an hour. Whoever wants it to turn faster turns `q`)
    float turn_ = t * 0.35 + 0.6 * sin(t * 0.31 + seed), tw = (1.6 + 1.2 * sin(t * 0.23 + seed)) * r;
    float2 p = cos(n * (a + s * (v * turn_ + tw))), p2 = cos(2.0 * n * (a - s * (v * turn_ * 1.3 - tw * 0.5)));
    float pet = lerp(p.x, p.y, f), pet2 = lerp(p2.x, p2.y, f);
    // petals, a second wreath between them, a veil of fine rings
    float R = (0.40 + 0.13 * pet + 0.05 * mood * sin(t * 5.0)) * breath;
    float w = 0.018 + 0.03 * r;
    float rim = exp(-sq((r - R) / w)) + 0.35 * exp(-abs(r - R) / 0.07);
    float R2 = (0.24 + 0.05 * pet2) * breath;
    float rim2 = exp(-sq((r - R2) / 0.013)) * 0.8;
    float thread = pow(saturate(0.5 + 0.5 * pet2), 24.0) * exp(-r * 4.2) * smoothstep(0.12, 0.3, r) * (0.8 + voice);
    float veil = (0.5 + 0.5 * sin(r * 70.0 - t * 5.0 + pet * 2.0)) * exp(-r * 5.5) * 0.35;
    float core = exp(-r * r * 260.0) * 7.0 + exp(-r * r * 40.0) * 1.1;
    float ph = h + r * 0.55 + 0.06 * pet;
    float3 c = lch(0.82, 0.16, ph) * (rim * 1.5 + thread * 1.3);
    c += lch(0.88, 0.12, ph + 0.33) * rim2;
    c += lch(0.75, 0.17, h - 0.15 + r) * veil;
    c += lerp(lch(0.9, 0.08, h), 1.0, 0.6) * core;
    c += lch(0.7, 0.16, h) * exp(-r * 3.6) * 0.22;
    return c * edge * (0.75 + 0.5 * voice);
}
// When it is everywhere: petals within petals, always unfolding outwards from a middle that never runs out
float3 mandala(float2 q, float h, float mood, float voice, float t) {
    float r = max(length(q), 1e-3), a = atan2(q.y, q.x), u = log(r) * 1.55;
    float3 c = 0, under = lch(0.42, 0.14, h + 0.05 + 0.10 * r);
    [unroll] for (int i = 0; i < 3; i++) {
        float n = i == 0 ? 8.0 : i == 1 ? 13.0 : 5.0, s = i == 1 ? -1.0 : 1.0;
        float p = abs(cos((a + s * t * (0.050 + 0.015 * i) + 0.5 * i) * n * 0.5));
        // pointed petals: the further out in the ring, the narrower
        float v = u - t * (0.085 + 0.02 * i) + 0.42 * pow(p, 0.8) + i * 0.33, k = floor(v), f = v - k;
        float w = (pixel() / r) * n * 0.35;
        float rim = exp(-sq((f - 0.93) / (0.045 + w))) , vein = pow(p, 40.0) * f;
        float hu = h + k * 0.085 + i * 0.19 + 0.10 * f;
        float3 leaf = lch(0.36 + 0.36 * f * f, 0.17, hu);
        float cover = (i == 0 ? 1.0 : 0.55) * ease(0.0, 0.25, f);
        under = lerp(under, leaf, cover * 0.75);
        c += lch(0.88, 0.13, hu + 0.12) * rim * (0.9 + 0.8 * voice) * (i == 0 ? 1.0 : 0.6) + lch(0.85, 0.12, hu + 0.3) * vein * 0.35;
    }
    float3 heart = lch(0.96, 0.06, h + 0.3) * (exp(-r * r * 90.0) * 1.2 + exp(-r * 7.0) * 0.3);
    return under * (0.70 + 0.30 * mood) + c * 0.60 * ease(0.02, 0.3, r) + heart;
}
// the same, seen along a ray through any kind of space: how close does it pass?
float3 beingAlong(float3 o, float3 d, float far, float3 at, float size, float h, float mood, float voice, float seed, float3 up) {
    float3 m = at - o;
    float t = dot(m, d);
    if (t < 0.02 || t > far) return 0;
    float3 off = o + d * t - at;
    if (dot(off, off) > size * size) return 0;
    float3 x = normalize(cross(up, d) + float3(1e-4, 0, 0)), y = cross(d, x);
    return being(float2(dot(off, x), dot(off, y)) / size, h, mood, voice, seed, Now);
}
