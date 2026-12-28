//! cs_player cs_5_0
//! ps_world ps_5_0
// THE WORLDLINE. Night, and in it everything one has done, all at once. The threads are bands of light (light.hlsl); this is the dark
// around them, and the pearls: moments that were kept.
//
// W0: how far away one is held, whether the way in is open, how many pearls, how far it has begun   W1: the beginning
// W2: from where one sees it best, how strongly one is taken there
// W8..: pearls: middle, radius    W24..: page of the album, hue
#define NO_CONE
#include "lib/seen.hlsli"
#define FAR 400.0
// (only the pearls are in anybody's way. They are glass, and one slides around them)
float map(float3 p) {
    float d = 1e3;
    [loop] for (int i = min((int)FrameNo, 0); i < (int)W[0].z; i++) if (W[8 + i].w > 0.02) d = min(d, length(p - W[8 + i].xyz) - W[8 + i].w);
    return d;
}
#include "lib/march.hlsli"
#define FLOW
float3 flow(Player m) {
    // one is taken back a little, until all of it can be seen; and in the end towards the beginning
    float3 p = m.pos.xyz, seat = W[2].xyz * W[0].x - p;
    float3 v = seat * min(1.0, 3.0 / max(length(seat), 1e-3)) * W[2].w * (1.0 - W[0].y);
    float3 to = W[1].xyz - p; float d = length(to);
    v += to / max(d, 1e-3) * W[1].w * min(3.2, d * 0.5 + 0.6);
    // past a pearl, not into it
    [loop] for (int i = min((int)FrameNo, 0); i < (int)W[0].z; i++) {
        float3 q = p - W[8 + i].xyz;
        float l = max(length(q), 1e-3), in_ = -dot(v, q) / l;
        if (W[8 + i].w < 0.02 || in_ <= 0.0) continue;
        float3 side = v + q / l * in_;
        v += (q / l + safe(side + 0.1 * cross(q / l, float3(0, 1, 0)))) * in_ * ease(3.5, 0.8, l - W[8 + i].w);
    }
    return v;
}
float3 dark(float3 d) {
    // (at the change of place one is set level. A sky that is the same everywhere does not show it: above and below begin with the line)
    float3 c = mixlab(lch(0.10, 0.07, 0.80), lch(0.20, 0.12, 0.70), 0.5 + 0.5 * d.y * W[0].w) * 0.6;
    float n = fbm(d * 2.1 + 3.0) * 0.5 + 0.5;
    return c * lerp(1.0, 0.45 + 1.2 * n * n, W[0].w);
}
float3 photo(float2 uv, float page) {
    float3 s = Album.SampleLevel(Clamp, float3(uv, page), 0).rgb;
    s *= s;
    return s / max(1.0 - 0.35 * max3(s), 0.2);
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    s.dist = 1e4;
    float3 c = dark(r.d);
    s.was = skyWas(r.d);
    float best = min(to, 1e6);
    if (to < 1e8) { s.left = 1; c = 0; }
    int which = -1;
    [loop] for (int i = 0; i < (int)W[0].z; i++) {
        float4 B = W[8 + i];
        float3 q = r.o - B.xyz;
        float b = dot(q, r.d), h = b * b - dot(q, q) + B.w * B.w;
        if (B.w < 0.02) continue;
        // a shine around it. (Whoever has it behind him is still in it, if he is near enough)
        float e = sqrt(max(dot(q, q) - sq(min(b, 0.0)), 0.0)) / B.w;
        c += lch(0.72, 0.13, W[24 + i].y) * exp(-sq(max(e - 0.8, 0.0) / 0.55)) * 0.09 * ease(-0.5, 0.95, -b / max(length(q), 1e-3));
        if (h <= 0.0) continue;
        float t = -b - sqrt(h);
        if (t > 0.02 && t < best) { best = t; which = i; }
    }
    if (which >= 0) {
        float4 B = W[8 + which];
        float3 p = r.o + r.d * best, n = (p - B.xyz) / B.w;
        // the picture stands upright in the glass, whoever looks at it from wherever
        float3 f = normalize(B.xyz - r.o), x = normalize(cross(qrot(Me[0].rot, float3(0, 1, 0)), f)), y = cross(f, x);
        float2 q = float2(dot(n, x), dot(n, y));
        float k = dot(q, q), lens = 0.62 + 0.30 * k;
        float2 uv = float2(q.x * lens * 0.5625, -q.y * lens) * 0.92 + 0.5;
        float page = W[24 + which].x;
        float3 in_ = float3(photo(uv + q * 0.006 * float2(1, -1), page).r, photo(uv, page).g, photo(uv - q * 0.006 * float2(1, -1), page).b);
        float co = saturate(-dot(r.d, n)), fr = 0.04 + 0.96 * pow(1.0 - co, 4.0);
        float3 rf = reflect(r.d, n);
        float3 sky = dark(rf) * 2.0 + lch(0.95, 0.04, 0.15) * 3.0 * ease(0.90, 0.985, dot(rf, normalize(float3(0.5, 0.8, 0.4))));
        float rim = saturate((1.0 - sqrt(k)) * B.w / broad(best) * 0.7) * ease(0.02, 0.25, best);
        float3 g = in_ * 1.25 * (1.0 - fr) * ease(1.0, 0.75, k) + (sky + film(0.42 + 0.1 * k, co) * lch(0.7, 0.12, W[24 + which].y) * 0.5) * fr;
        c = lerp(c, g, rim);
        s.dist = best;
        s.left = 0;
        s.was = pointWas(p);
    }
    s.col = c;
    return s;
}
#include "lib/entry.hlsli"
