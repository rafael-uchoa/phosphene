//! ps_taa ps_5_0
// Many small pictures, each looked at from slightly beside the last one, become one that is larger and calmer than any of them.
// (The fourth number of it: one over how far away things are there. Its edges are as smooth as those of the picture: lights are cut off by them)
#include "lib/math.hlsli"

Texture2D<float4> New  : register(t1);
Texture2D<float2> Move : register(t2);
Texture2D<float>  Far  : register(t3);
Texture2D<float4> Old  : register(t4);

float3 toY(float3 c) { return float3(dot(c, float3(0.25, 0.5, 0.25)), dot(c, float3(0.5, 0, -0.5)), dot(c, float3(-0.25, 0.5, -0.25))); }
float3 fromY(float3 c) { float t = c.x - c.z; return float3(t + c.y, c.x + c.z, t - c.y); }
// bright sparks count less, or they flicker
float3 tame(float3 c) { return c / (1.0 + max3(c)); }
float3 wild(float3 c) { return c / max(1.0 - max3(c), 1e-3); }

// the old picture between its pixels, without getting softer each time
float4 sharp(float2 uv) {
    float2 p = uv * Res, c = floor(p - 0.5) + 0.5, f = p - c;
    float2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f)), w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    float2 w2 = f * (0.5 + f * (2.0 - 1.5 * f)), w3 = f * f * (-0.5 + 0.5 * f);
    float2 w12 = w1 + w2, a = (c - 1.0) / Res, b = (c + w2 / w12) / Res, d = (c + 2.0) / Res;
    float4 most = Old.SampleLevel(Clamp, b, 0), s = float4(most.rgb, 1.0) * w12.x * w12.y;
    s += float4(Old.SampleLevel(Clamp, float2(b.x, a.y), 0).rgb, 1.0) * w12.x * w0.y;
    s += float4(Old.SampleLevel(Clamp, float2(a.x, b.y), 0).rgb, 1.0) * w0.x * w12.y;
    s += float4(Old.SampleLevel(Clamp, float2(d.x, b.y), 0).rgb, 1.0) * w3.x * w12.y;
    s += float4(Old.SampleLevel(Clamp, float2(b.x, d.y), 0).rgb, 1.0) * w12.x * w3.y;
    return float4(max(s.rgb / s.a, 0.0), most.a);
}
// (Not on the compute path: surfaces that are only ever drawn to are kept packed by the chip, and this costs half as much)
float4 ps_taa(float4 sv : SV_Position) : SV_Target0 {
    float2 uv = sv.xy / Res, at = uv * IRes - Jitter;
    int2 mid = (int2)floor(at), top = (int2)IRes - 1;
    float scale = Res.y / IRes.y;
    float3 sum = 0, m1 = 0, m2 = 0, lo = 1e9, hi = -1e9;
    // (as long as nothing is nearer, the pixel itself counts, and not just any of the nine)
    int2 which = clamp(mid, 0, top);
    float ws = 0, best = 0, close = Far[which], away = 0, deep = 0;
    [unroll] for (int y = -1; y <= 1; y++) {
        [unroll] for (int x = -1; x <= 1; x++) {
            int2 q = clamp(mid + int2(x, y), 0, top);
            float3 c = toY(tame(New[q].rgb));
            float2 o = ((float2)(mid + int2(x, y)) + 0.5 - at) * min(scale, 1.6);
            float w = exp(-2.2 * dot(o, o));
            sum += c * w; ws += w; best = max(best, w);
            m1 += c; m2 += c * c;
            lo = min(lo, c); hi = max(hi, c);
            float z = Far[q];
            away += w / max(z, 0.02); deep = max(deep, z);
            if (z < close) { close = z; which = q; }
        }
    }
    float3 now = sum / ws;
    away /= ws;
    m1 /= 9.0; m2 /= 9.0;
    // whatever moves in front takes its edge along
    float2 mv = Move[which], old = uv - mv;
    bool lost = any(old < 0.0) || any(old > 1.0) || mv.x > 5.0 || A1.x > 0.5;
    float3 c = now;
    if (!lost) {
        float4 was = sharp(old);
        float3 h = toY(tame(was.rgb));
        float3 dev = sqrt(max(m2 - m1 * m1, 0.0));
        float speed = length(mv * Res);
        float loose = lerp(1.5, 0.95, saturate(speed * 0.15));
        float3 a = max(m1 - dev * loose, lo), b = min(m1 + dev * loose, hi);
        a = min(a, now); b = max(b, now);
        // pulled towards the middle until it fits
        float3 mdl = (a + b) * 0.5, half_ = (b - a) * 0.5 + 1e-4, v = h - mdl;
        float k = max3(abs(v / half_));
        float3 fit = k > 1.0 ? mdl + v / k : h;
        // fifty thousandths of a second of memory, whatever the number of pictures in them
        float take = clamp(1.0 - exp(-Dt / 0.055), 0.045, 0.3) * lerp(0.35, 1.0, saturate(best * 1.25));
        take = lerp(take, 0.35, saturate((k - 1.0) * 0.25) * 0.5);
        c = lerp(fit, now, take);
        away = lerp(clamp(was.a, 1.0 / max(deep, 0.02), 1.0 / max(close, 0.02)), away, take);
    }
    c = max(wild(max(fromY(c), 0.0)), 0.0);
    return float4(all(isfinite(c)) ? c : 0.0, away);
}
