//! vs_mote vs_5_0
//! ps_mote ps_5_0
//! vs_band vs_5_0
//! ps_band ps_5_0
// Light that is not part of any place: pollen, sparks, beings, and the bands they leave behind.
#include "lib/being.hlsli"

struct Mote { float3 at; float size; float3 col; float kind; float seed, mood, voice, turn; };
StructuredBuffer<Mote> Motes : register(t1);
Texture2D<float4> Calm : register(t2);   // the picture, and one over how far away everything in it is
StructuredBuffer<float4> Way : register(t3);
Texture2D<float2> Melt : register(t4);

float4 place(float3 p, out float dist) {
    float3 v = qinv(Me[0].rot, p - Me[0].pos.xyz);
    dist = length(v);
    float w = v.z + Lens * dist;
    return float4(v.xy * (1.0 + Lens) / (aspect() * TanV), w * 0.5, w);
}
// how much of it is in front of everything
float clear_(float4 sv, float dist, float soft) {
    float2 uv = sv.xy / Res;
    // (where walls melt, their edges are elsewhere)
    uv += melted(uv, Melt.SampleLevel(Clamp, uv, 0).xy);
    // here, one to the right, one below, both
    float4 z = Calm.GatherAlpha(Clamp, uv + 0.5 / Res).wzxy;
    // soft where it touches something, and one pixel wide where something ends
    float edge = max(max(abs(z.y - z.x), abs(z.z - z.x)), abs(z.w - z.x));
    float mine = 1.0 / dist;
    return saturate((mine - z.x) / max(max(soft * mine * z.x, edge), 1e-7) + 0.5);
}
// What is behind the eye must not be seen, not even when it is so near that its corners reach to where one looks: they would cover all of it
float ahead(float3 p) { float dist; return ease(0.05, 0.3, place(p, dist).w / max(dist, 1e-4)); }
static const float2 CORNER[6] = { float2(-1, -1), float2(1, -1), float2(-1, 1), float2(-1, 1), float2(1, -1), float2(1, 1) };

struct M { float4 p : SV_Position; float2 q : Q; nointerpolation uint i : I; float dist : D; float dim : E; };
M vs_mote(uint v : SV_VertexID, uint i : SV_InstanceID) {
    Mote m = Motes[i];
    M o;
    o.q = CORNER[v];
    o.i = i;
    float3 x = qrot(Me[0].rot, float3(1, 0, 0)), y = qrot(Me[0].rot, float3(0, 1, 0));
    float dist = max(length(m.at - Me[0].pos.xyz), 1e-3);
    // never smaller than a pixel and a half: darker instead, or it flickers
    float least = dist * 1.5 * TanV * 2.0 / Res.y, size = max(m.size, least);
    // (and whatever one flies through is gone before one is there)
    o.dim = sq(m.size / size) * ease(0.25, 1.1, dist / max(m.size, 1e-4)) * ahead(m.at);
    // (a star is small, and gone within a picture if one flies through it quickly: it fades by how soon one is there)
    if (m.kind > 0.5 && m.kind < 1.5) o.dim *= ease(0.05, 0.25, dist / max(length(Me[0].vel.xyz), 1e-3));
    o.p = place(m.at + (x * o.q.x + y * o.q.y) * size, o.dist);
    o.dist = dist;
    return o;
}
float4 ps_mote(M i) : SV_Target0 {
    Mote m = Motes[i.i];
    float r = length(i.q);
    if (r > 1.0) discard;
    float3 c;
    if (m.kind > 1.5) c = being(spin(i.q, m.turn), m.col.x, m.mood, m.voice, m.seed, Now) * m.col.y;
    else if (m.kind > 0.5) {
        float s = max(exp(-abs(i.q.x) * 26.0) * exp(-abs(i.q.y) * 4.5), exp(-abs(i.q.y) * 26.0) * exp(-abs(i.q.x) * 4.5));
        c = m.col * (exp(-r * r * 40.0) * 1.5 + s * 0.6) * sq(1.0 - r);
    } else c = m.col * sq(1.0 - r * r) * exp(-r * r * 3.0);
    return float4(c * i.dim * clear_(i.p, i.dist, max(m.size * 0.5, 0.02)), 0);
}

struct B { float4 p : SV_Position; float2 q : Q; float dist : D; float3 col : C; };
// A0: first point, how many, how many pieces between two of them, on how many of these there is one spot (0: none)
// A1: width, brightness, hue, how much it changes from one point to the next
// A2: 1 when it is the spots that are drawn, so many points on it is decided whether it turns back, first and last point of all of it
// Where a band comes towards the eye and turns back it bends within less than its own width. A ribbon would lie on itself there, as a
// fan of rays. There it is drawn as round spots instead, so close to each other that together they are as bright as the ribbon.
float4 way(float i) {
    i = clamp(i, A2.z, A2.w);
    return lerp(Way[(uint)i], Way[min((uint)i + 1, (uint)A2.w)], frac(i));
}
B vs_band(uint v : SV_VertexID) {
    bool spots = A2.x > 0.5;
    uint fine = (uint)A0.z, k = v / 6 * (spots ? (uint)A0.w : 1), lo = (uint)A2.z, hi = (uint)A2.w;
    float2 c = CORNER[v % 6];
    // which two points it is between, and how far: a curve goes through all of them, not a chain
    uint j = (uint)A0.x + k / fine;
    float f = (k % fine + (c.y > 0.0 && !spots ? 1.0 : 0.0)) / fine, i = k / fine + f;
    float4 p = Way[max(j, lo + 1) - 1], q = Way[j], r = Way[j + 1], s = Way[min(j + 2, hi)];
    float4 a = 0.5 * (2.0 * q + f * (r - p + f * (2.0 * p - 5.0 * q + 4.0 * r - s + f * (3.0 * (q - r) + s - p))));
    a.w = max(a.w, 0.0);
    float3 dir = (r - p + f * (2.0 * (2.0 * p - 5.0 * q + 4.0 * r - s) + 3.0 * f * (3.0 * (q - r) + s - p))).xyz, eye_ = Me[0].pos.xyz - a.xyz;
    float3 side = safe(cross(dir, eye_));
    B o;
    float dist = max(length(eye_), 1e-3);
    float w = A1.x * a.w, least = dist * 1.2 * TanV * 2.0 / Res.y, wide = max(w, least);
    // (a band seen from its end would be nothing but edge)
    float much = spots ? 1.0 : saturate(length(cross(safe(dir), eye_ / dist)) * 4.0);
    if (A0.w > 0.0) {
        // where it comes from and where it goes, as one sees it from here
        float3 e = eye_ / dist, m = way(j + f).xyz, x = m - way(j + f - A2.y).xyz, y = way(j + f + A2.y).xyz - m, go = 0.5 * (dir - e * dot(dir, e));
        x -= e * dot(x, e); y -= e * dot(y, e);
        float folds = ease(0.93, 0.5, dot(x, y) / max(max(dot(x, x), dot(y, y)), 1e-9));
        // (and altogether where it bends within its own width: many pieces lie on each other there)
        float3 bend = lerp(p - 2.0 * q + r, q - 2.0 * r + s, f).xyz;
        bend -= e * dot(bend, e);
        folds = lerp(folds, 1.0, ease(0.0, 0.2, folds) * ease(0.6, 1.2, wide * length(bend) / max(dot(go, go), 1e-9)));
        // (but never where the spots are so far apart that one could count them. Whatever goes that far on a piece does not lie on itself)
        float apart = length(go) * A0.w / (fine * wide);
        folds *= ease(0.75, 0.45, apart);
        // (0.718: what one gets adding up spots of the shape below along a line, a whole width of them)
        much *= spots ? folds * apart / 0.718 : 1.0 - folds;
    }
    float3 out_ = side * c.x;
    if (spots) out_ = qrot(Me[0].rot, float3(c, 0));
    o.p = place(a.xyz + out_ * wide, o.dist);
    o.dist = dist;
    o.q = float2(c.x, spots ? c.y : 0.0);
    much *= A1.y * min(w / wide, 1.0) * ease(0.6, 5.0, dist / A1.x * 0.25) * ahead(a.xyz);
    o.col = lch(0.8, 0.15, A1.z + A1.w * i) * much;
    if (much < 1e-4 && spots) o.p = float4(2, 2, 2, 1);
    return o;
}
float4 ps_band(B i) : SV_Target0 {
    float x = min(length(i.q), 1.0);
    float b = sq(1.0 - x * x) * (0.35 + 0.65 * exp(-x * x * 9.0));
    return float4(i.col * b * clear_(i.p, i.dist, 0.15) * saturate(i.dist * 3.0 - 0.4), 0);
}
