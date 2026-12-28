//! cs_grow cs_5_0
//! cs_skin cs_5_0
// Two substances that feed on each other and wander at different speeds: that is how zebras, corals and thoughts get their
// patterns (Turing 1952; Gray and Scott 1984). It never stops, and every living surface in the game wears it.
cbuffer Each : register(b1) { float4 A0, A1, A2, A3; };   // A1: time, 1 begin again
Texture2D<float2> Was : register(t1);
RWTexture2D<float2> Is : register(u0);
RWTexture2D<float4> Skin : register(u1);
static const int N = 511;

float hash(uint2 p) { p = p * 1664525u + 1013904223u; p.x += p.y * 1664525u; p.y += p.x * 1664525u; p ^= p >> 16u; p.x += p.y * 1664525u; return float(p.x >> 8) / 16777216.0; }
[numthreads(8, 8, 1)]
void cs_grow(uint3 id : SV_DispatchThreadID) {
    int2 q = id.xy;
    if (A1.y > 0.5) {
        float s = hash(id.xy / 6 + 3) > 0.80 ? 1.0 : 0.0;
        Is[q] = float2(1.0 - 0.5 * s, 0.28 * s + 0.02 * hash(id.xy));
        return;
    }
    float2 c = Was[q], l = 0;
    l += 0.2 * (Was[(q + int2(1, 0)) & N] + Was[(q + int2(-1, 0)) & N] + Was[(q + int2(0, 1)) & N] + Was[(q + int2(0, -1)) & N]);
    l += 0.05 * (Was[(q + int2(1, 1)) & N] + Was[(q + int2(-1, 1)) & N] + Was[(q + int2(1, -1)) & N] + Was[(q + int2(-1, -1)) & N]);
    l -= c;
    // the climate changes slowly, and is not the same everywhere: here worms, there spots, and they move on
    float2 u = 6.2831853 * float2(q) / 512.0;
    float w = 0.5 + 0.5 * sin(u.x + 1.3 * sin(u.y + A1.x * 0.021) + A1.x * 0.013) * cos(u.y - A1.x * 0.017);
    // a slow current carries it along and tears it, so it never comes to rest
    float2 v = 0.045 * float2(sin(u.y * 2.0 + A1.x * 0.05) + cos(u.x + u.y), sin(u.x * 3.0 - A1.x * 0.037) + cos(u.y * 2.0 - u.x));
    float2 dx = Was[(q + int2(1, 0)) & N] - Was[(q + int2(-1, 0)) & N], dy = Was[(q + int2(0, 1)) & N] - Was[(q + int2(0, -1)) & N];
    float feed = lerp(0.0370, 0.0560, w), kill = lerp(0.0605, 0.0625, w);
    float r = c.x * c.y * c.y;
    c -= 0.5 * (v.x * dx + v.y * dy);
    c += float2(1.0 * l.x - r + feed * (1.0 - c.x), 0.5 * l.y + r - (kill + feed) * c.y);
    // it must never die out
    c.y += 0.00002 * hash(uint2(q) + uint(A1.x * 60.0));
    Is[q] = saturate(c);
}
// what the places read: x how high, yz which way it slopes, w how lively it is just there
[numthreads(8, 8, 1)]
void cs_skin(uint3 id : SV_DispatchThreadID) {
    int2 q = id.xy;
    float h[9];
    [unroll] for (int i = 0; i < 9; i++) h[i] = smoothstep(0.08, 0.32, Was[(q + int2(i % 3 - 1, i / 3 - 1)) & N].y);
    float gx = (h[2] + 2.0 * h[5] + h[8] - h[0] - 2.0 * h[3] - h[6]) * 0.125, gy = (h[6] + 2.0 * h[7] + h[8] - h[0] - 2.0 * h[1] - h[2]) * 0.125;
    float m = (h[4] * 4.0 + 2.0 * (h[1] + h[3] + h[5] + h[7]) + h[0] + h[2] + h[6] + h[8]) / 16.0;
    Skin[q] = float4(m, gx, gy, Was[q].x);
}
