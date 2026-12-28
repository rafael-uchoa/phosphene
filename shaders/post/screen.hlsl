//! vs_screen vs_5_0
//! ps_drift ps_5_0
//! ps_used ps_5_0
//! ps_trip ps_5_0
//! ps_first ps_5_0
//! ps_down ps_5_0
//! ps_up ps_5_0
//! ps_final ps_5_0
//! ps_copy ps_5_0
// Everything that happens to the finished picture: it melts while one stares at it, shines, and becomes colours of the screen.
#include "lib/math.hlsli"

Texture2D<float4> A : register(t1);
Texture2D<float4> B : register(t2);
Texture2D<float4> C : register(t3);
Texture2D<float4> D : register(t4);

struct V { float4 p : SV_Position; float2 uv : UV; };
V vs_screen(uint i : SV_VertexID) {
    V v;
    v.uv = float2((i << 1) & 2, i & 2);
    v.p = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
// ---- how far each spot has flowed since one began to stare. A: how far until now, B: the picture, small
// A1: strength, how much of it stays (one looks away: none)
float4 ps_drift(V v) : SV_Target0 {
    float2 uv = v.uv, px = 1.0 / A2.xy;
    float2 q = (uv - 0.5) * aspect();
    float3 n = noise4(float3(q * 2.6, Now * 0.21)).xyz, m = noise4(float3(q * 7.0 + 31.0, Now * 0.21 + 9.0)).xyz;
    // along the edges of what is there, never across them: that is what keeps it from becoming mud
    float l = luma(B.SampleLevel(Clamp, uv - float2(px.x, 0), 0).rgb), r = luma(B.SampleLevel(Clamp, uv + float2(px.x, 0), 0).rgb);
    float u = luma(B.SampleLevel(Clamp, uv - float2(0, px.y), 0).rgb), d = luma(B.SampleLevel(Clamp, uv + float2(0, px.y), 0).rgb);
    float2 g = float2(r - l, d - u);
    float2 along = float2(-g.y, g.x) / (0.05 + length(g));
    float2 flow = (n.xy + 0.5 * m.xy) * 0.8 + along * (0.35 + 0.9 * n.z);
    flow += q * 0.35 * sin(Now * 0.7);
    float2 vel = flow * A1.x / aspect();
    float2 was = A.SampleLevel(Clamp, uv - vel * Dt, 0).xy;
    float2 o = (was - vel * Dt) * A1.y;
    // and never very far
    float len = length(o * aspect());
    o *= min(1.0, A1.z / max(len, 1e-5));
    return float4(o, 0, 0);
}
// ---- what the eye gets used to. A: until now, B: the picture, small
float4 ps_used(V v) : SV_Target0 { return float4(lerp(A.SampleLevel(Clamp, v.uv, 0).rgb, min(B.SampleLevel(Clamp, v.uv, 0).rgb, 4.0), A1.x), 1); }
// ---- the picture, moved by that. C: what the eye has got used to
float4 ps_trip(V v) : SV_Target0 {
    float2 o = melted(v.uv, B.SampleLevel(Clamp, v.uv, 0).xy);
    float2 uv = v.uv + o;
    float3 c = A.SampleLevel(Clamp, uv, 0).rgb;
    float amt = length(o * aspect());
    if (amt > 0.0004) {
        float2 k = o * 0.16 * Trip;
        c = float3(A.SampleLevel(Clamp, uv + k, 0).r, c.g, A.SampleLevel(Clamp, uv - k, 0).b);
    }
    // the dark remembers what was bright, in the opposite colour
    if (A1.x > 0.0) {
        float3 used = C.SampleLevel(Clamp, v.uv, 0).rgb;
        float l = luma(used);
        float3 anti = max(l * 1.15 - used, 0.0) + max(used - 0.6, 0.0) * 0.12;
        c += anti * A1.x * exp(-luma(c) * 14.0);
    }
    return float4(c, 1);
}
// ---- light that spreads in the eye
float3 thirteen(float2 uv, float2 t) {
    float3 a = A.SampleLevel(Clamp, uv, 0).rgb * 0.125, b = 0, c = 0, d = 0;
    b += A.SampleLevel(Clamp, uv + t * float2(-1, -1), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(1, -1), 0).rgb;
    b += A.SampleLevel(Clamp, uv + t * float2(-1, 1), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(1, 1), 0).rgb;
    c += A.SampleLevel(Clamp, uv + t * float2(-2, 0), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(2, 0), 0).rgb;
    c += A.SampleLevel(Clamp, uv + t * float2(0, -2), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(0, 2), 0).rgb;
    d += A.SampleLevel(Clamp, uv + t * float2(-2, -2), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(2, -2), 0).rgb;
    d += A.SampleLevel(Clamp, uv + t * float2(-2, 2), 0).rgb + A.SampleLevel(Clamp, uv + t * float2(2, 2), 0).rgb;
    return a + b * 0.125 + c * 0.0625 + d * 0.03125;
}
float4 ps_first(V v) : SV_Target0 {
    float3 c = thirteen(v.uv, A2.xy);
    // a single spark must not light up the whole picture
    return float4(min(c, 24.0) / (1.0 + max3(c) * 0.02), 1);
}
float4 ps_down(V v) : SV_Target0 { return float4(thirteen(v.uv, A2.xy), 1); }
float4 ps_up(V v) : SV_Target0 {
    float3 c = 0;
    float2 t = A2.xy;
    c += A.SampleLevel(Clamp, v.uv, 0).rgb * 4.0;
    c += (A.SampleLevel(Clamp, v.uv + float2(t.x, 0), 0).rgb + A.SampleLevel(Clamp, v.uv - float2(t.x, 0), 0).rgb + A.SampleLevel(Clamp, v.uv + float2(0, t.y), 0).rgb + A.SampleLevel(Clamp, v.uv - float2(0, t.y), 0).rgb) * 2.0;
    c += A.SampleLevel(Clamp, v.uv + t, 0).rgb + A.SampleLevel(Clamp, v.uv - t, 0).rgb + A.SampleLevel(Clamp, v.uv + float2(t.x, -t.y), 0).rgb + A.SampleLevel(Clamp, v.uv + float2(-t.x, t.y), 0).rgb;
    return float4(c / 16.0 * A1.x, 1);
}
float4 ps_copy(V v) : SV_Target0 { return A.SampleLevel(Clamp, v.uv, 0); }

// ---- from light to picture. Bright colours stay the colour they are and only turn white when they are blinding
float3 tone(float3 c) {
    float p = max(max3(c), 1e-5);
    float knee = 0.62, q = p < knee ? p : knee + (1.0 - knee) * (1.0 - exp(-(p - knee) / (1.0 - knee)));
    float white = 1.0 - exp(-max(p - 1.2, 0.0) * 0.16);
    return lerp(c / p, 1.0, white) * q;
}
float3 srgb(float3 c) { return c < 0.0031308 ? c * 12.92 : 1.055 * pow(max(c, 1e-5), 1.0 / 2.4) - 0.055; }
// A: the picture, B: its shine, C: only what is large in it. A1: how much shine, exposure, sharpness, lids 0..1   A2: a colour over everything, how much of it
// A3.x: one looks at something nearer, so that everything is out of focus
float4 ps_final(V v) : SV_Target0 {
    float2 uv = v.uv, t = 1.0 / Res;
    float3 c = A.SampleLevel(Point, uv, 0).rgb;
    if (A1.z > 0.0) {
        float3 a = A.SampleLevel(Clamp, uv - float2(t.x, 0), 0).rgb, b = A.SampleLevel(Clamp, uv + float2(t.x, 0), 0).rgb;
        float3 d = A.SampleLevel(Clamp, uv - float2(0, t.y), 0).rgb, e = A.SampleLevel(Clamp, uv + float2(0, t.y), 0).rgb;
        float3 lo = min(c, min(min(a, b), min(d, e))), hi = max(c, max(max(a, b), max(d, e)));
        float3 w = sqrt(saturate(min(lo, 1.2 - hi) / max(hi, 1e-4))) * -0.19 * A1.z;
        float k = min3(w);
        c = clamp((c + (a + b + d + e) * k) / (1.0 + 4.0 * k), lo, hi);
    }
    c = lerp(c, B.SampleLevel(Clamp, uv, 0).rgb, A1.x);
    if (A3.x > 0.0) {
        float2 s = float2(4.0, -4.0) * t.x;
        float3 far_ = C.SampleLevel(Clamp, uv + s.xx, 0).rgb + C.SampleLevel(Clamp, uv + s.xy, 0).rgb + C.SampleLevel(Clamp, uv + s.yx, 0).rgb + C.SampleLevel(Clamp, uv + s.yy, 0).rgb;
        c = lerp(c, far_ * (0.25 / 4.3), A3.x);
    }
    float2 q = (uv - 0.5) * aspect();
    c *= A1.y * (1.0 - 0.22 * ease(0.35, 1.15, length(q)));
    // eyelids: two soft arcs, and the glow of the day through the skin
    if (A1.w > 0.0) {
        float x = q.x / aspect().x, gap = (1.0 - A1.w) * 0.95 - 0.32 * x * x - 0.12;
        float in_ = ease(-0.05, 0.12, gap - abs(q.y + 0.03 * A1.w));
        c = lerp(float3(0.0065, 0.0060, 0.0085), c, in_);
    }
    c = lerp(c, A2.rgb, A2.a);
    c = srgb(tone(max(c, 0.0)));
    // finer than a step of the screen, so that soft gradients have no steps either
    float2 px = v.p.xy;
    float r = ign(px) + ign(px + 47.7) - 1.0;
    return float4(c + r * (1.0 / 255.0), 1);
}
