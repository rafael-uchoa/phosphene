//! vs_marks vs_5_0
//! ps_marks ps_5_0
// The little there is to read: strokes, boxes, rings, photographs and letters, in pixels of the screen.
#include "lib/math.hlsli"
struct Mark { float2 a, b; float width, soft, kind, more; float4 col; };
StructuredBuffer<Mark> Marks : register(t1);
// what letters are made of: a line (from, to) or a part of a circle (middle, radius, from), then: which of the two, when it is written, (to)
struct Stroke { float4 g, h; };
StructuredBuffer<Stroke> Strokes : register(t2);
struct V { float4 p : SV_Position; nointerpolation uint i : I; };
static const float2 CORNER[6] = { float2(0, 0), float2(1, 0), float2(0, 1), float2(0, 1), float2(1, 0), float2(1, 1) };
V vs_marks(uint v : SV_VertexID, uint i : SV_InstanceID) {
    Mark m = Marks[i];
    float g = m.width + m.soft + 1.5;
    float2 lo, hi;
    if (m.kind > 3.5) { g = m.width + m.soft * 3.0 + 1.5; lo = m.a - float2(0.4, 1.65) * m.b.x - g; hi = m.a + float2(1.55, 0.65) * m.b.x + g; }
    else if (m.kind > 1.5 && m.kind < 2.5) { lo = m.a - m.b.x - g; hi = m.a + m.b.x + g; }
    else { lo = min(m.a, m.b) - g; hi = max(m.a, m.b) + g; }
    V o;
    float2 p = lerp(lo, hi, CORNER[v]);
    o.p = float4(p / Res * float2(2, -2) + float2(-1, 1), 0, 1);
    o.i = i;
    return o;
}
float2 at(float a) { float s, c; sincos(a * TAU, s, c); return float2(c, s); }
// how far it is to a stroke, as far as it is written
float stroke(float2 p, Stroke s, float done) {
    if (done <= s.h.y) return 1e3;
    float u = saturate((done - s.h.y) / max(s.h.z - s.h.y, 1e-4));
    if (s.h.x < 0.5) {
        float2 d = (s.g.zw - s.g.xy) * u, q = p - s.g.xy;
        return length(q - d * saturate(dot(q, d) / max(dot(d, d), 1e-8)));
    }
    float2 q = p - s.g.xy;
    float a = s.g.w, b = lerp(a, s.h.w, u);
    float away = abs(frac(atan2(q.y, q.x) / TAU - (a + b) * 0.5 + 0.5) - 0.5);
    if (away <= abs(b - a) * 0.5) return abs(length(q) - s.g.z);
    return min(length(q - at(a) * s.g.z), length(q - at(b) * s.g.z));
}
float3 screen(float3 c) { return c < 0.0031308 ? c * 12.92 : 1.055 * pow(max(c, 1e-5), 1.0 / 2.4) - 0.055; }
float4 ps_marks(V v) : SV_Target0 {
    Mark m = Marks[v.i];
    float2 p = v.p.xy;
    float d;
    float4 c = m.col;
    if (m.kind > 3.5) {
        float2 q = (p - m.a) / m.b.x;
        q.y = -q.y;
        uint k = (uint)(m.more + 0.5), first = k / 32, n = k % 32;
        d = 1e3;
        [loop] for (uint i = 0; i < n; i++) d = min(d, stroke(q, Strokes[first + i], m.b.y));
        d = d * m.b.x - m.width;
        float in_ = saturate(0.5 - d) * c.a;
        // it shines a little: light on top of whatever is behind
        float shine = m.soft > 0.0 ? 0.30 * exp(-max(d, 0.0) / m.soft * 2.2) * saturate(3.0 - max(d, 0.0) / m.soft) * c.a : 0.0;
        float3 s = screen(c.rgb);
        return float4(s * in_ + s * shine * (1.0 - in_), in_);
    }
    if (m.kind < 0.5) {
        float2 q = p - m.a, s = m.b - m.a;
        d = length(q - s * saturate(dot(q, s) / max(dot(s, s), 1e-6))) - m.width;
    } else if (m.kind < 1.5) {
        d = sdBox2(p - (m.a + m.b) * 0.5, abs(m.b - m.a) * 0.5 - m.more) - m.more;
        // a frame instead of an area
        if (m.width > 0.0) d = abs(d) - m.width;
    } else if (m.kind < 2.5) {
        // a ring, or a part of one: b.y is how much of it
        float2 q = p - m.a;
        float a = frac(atan2(q.x, -q.y) / TAU + 1.0);
        d = abs(length(q) - m.b.x) - m.width;
        if (m.b.y < 0.999) d = max(d, (a - m.b.y) * TAU * m.b.x * (a > 0.5 + m.b.y * 0.5 ? -1.0 : 1.0) * (a > 0.5 + m.b.y * 0.5 ? 0.0 : 1.0));
    } else {
        float2 h = abs(m.b - m.a) * 0.5, o = p - (m.a + m.b) * 0.5;
        // seen through a drop: the middle is wide, the rim bends
        float r = length(o) / h.y;
        d = (r - 1.0) * h.y;
        float2 uv = 0.5 + o / h.y * (0.62 + 0.38 * r * r) * 0.5 * float2(9.0 / 16.0, 1.0);
        float3 a = Album.SampleLevel(Clamp, float3(uv, m.more), 0).rgb;
        c.rgb *= a * a * (1.0 + 0.5 * pow(saturate(r), 8.0));
    }
    float k = saturate(0.5 - d / max(m.soft, 1.0));
    c.a *= k;
    return float4(screen(c.rgb) * c.a, c.a);
}
