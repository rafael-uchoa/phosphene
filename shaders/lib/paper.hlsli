// The sky over the meadow: marbled paper, and a flower as large as the world. The reef lies below it, and from there one sees it through the water
#include "lib/seen.hlsli"
static const float3 Sun = normalize(float3(0.62, 0.56, 0.42));
// open_: how far the flower is open
float3 paper(float3 d, float open_) {
    float up = d.y;
    float3 c = lerp(lch(0.86, 0.095, 0.09), lch(0.52, 0.165, 0.77), ease(-0.02, 0.60, up));
    c = lerp(c, lch(0.92, 0.075, 0.23), exp(-sq((up - 0.02) / 0.075)) * 0.65);
    // bands that flow around each other
    float3 q = d / (abs(up) + 0.45) * 1.15;
    float2 w = silk4(float3(q.xz * 0.9, Now * 0.02)).xy;
    float m = silk(float3(q.xz * 0.7 + w * 0.9, Now * 0.013 + 3.0)) * 3.6 + Now * 0.03;
    float band = 0.5 + 0.5 * sin(m * TAU), in_ = ease(0.02, 0.4, up);
    c = lerp(c, lch(0.74, 0.165, 0.97 + 0.22 * sin(m * 1.3)), band * band * 0.62 * in_);
    c = lerp(c, lch(0.84, 0.13, 0.52 + 0.2 * sin(m)), exp(-sq(band * 9.0)) * 0.75 * in_);
    // the flower
    if (open_ > 0.001) {
        float3x3 B = basis(normalize(float3(0.0, 0.80, 0.60)));
        float3 l = mul(B, d);
        float an = atan2(l.y, l.x), r = acos(clamp(l.z, -1.0, 1.0));
        float3 f = c;
        [loop] for (int i = 6; i >= 0; i--) {
            float n = 5.0 + 3.0 * ((uint)i % 3u) + (i > 3 ? 4.0 : 0.0), s = (i & 1) ? 1.0 : -1.0;
            float a = an + s * Now * (0.05 - 0.004 * i) + i * 0.37;
            float R = (0.12 + 0.125 * i) * ease(0.0, 1.0, open_ * 1.8 - i * 0.12);
            float pet = pow(abs(cos(a * n * 0.5)), 0.55), rim = R * (0.62 + 0.38 * pet);
            float x = r / max(rim, 1e-3);
            float cover = saturate((1.0 - x) * rim * 90.0);
            float vein = 0.5 + 0.5 * cos(a * n * 3.0);
            float3 pc = lch(0.70 + 0.22 * x, 0.16 - 0.07 * x, 0.90 + 0.11 * i + 0.10 * x + 0.04 * sin(Now * 0.3 + i));
            pc *= 0.86 + 0.2 * x * x + 0.10 * vein * x;
            pc += film(0.25 + 0.4 * x + 0.05 * i, 0.8) * 0.12;
            f = lerp(f * (1.0 - 0.32 * saturate(1.0 - abs(x - 1.0) * rim * 14.0) * (x > 1.0) * (R > 0.02)), pc, cover);
        }
        c = lerp(c, f, saturate(open_ * 2.0));
        c += lch(0.95, 0.06, 0.2) * exp(-r * r * 60.0) * open_ * 1.2;
    }
    c += lch(0.95, 0.05, 0.16) * (pow(saturate(dot(d, Sun)), 600.0) * 6.0 + pow(saturate(dot(d, Sun)), 24.0) * 0.22);
    return c * 0.78;
}
