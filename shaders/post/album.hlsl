//! cs_keep cs_5_0
// Makes a small photograph of what is on the screen.
#include "lib/math.hlsli"
Texture2D<float4> Half : register(t1);
Texture2D<float4> Whole : register(t2);
RWTexture2DArray<float4> Page : register(u0);
[numthreads(8, 8, 1)]
void cs_keep(uint3 id : SV_DispatchThreadID) {
    float2 uv = (id.xy + 0.5) / float2(640, 360), t = 0.25 / float2(640, 360);
    float3 c = 0;
    c += Whole.SampleLevel(Clamp, uv + t * float2(-1, -1), 0).rgb + Whole.SampleLevel(Clamp, uv + t * float2(1, -1), 0).rgb;
    c += Whole.SampleLevel(Clamp, uv + t * float2(-1, 1), 0).rgb + Whole.SampleLevel(Clamp, uv + t * float2(1, 1), 0).rgb;
    c = lerp(c * 0.25, Half.SampleLevel(Clamp, uv, 0).rgb, 0.08);
    // (a square root keeps the dark parts alive in eight bits)
    c = sqrt(saturate(c / (1.0 + max3(c) * 0.35)));
    Page[uint3(id.xy, 0)] = float4(c, 1);
}
