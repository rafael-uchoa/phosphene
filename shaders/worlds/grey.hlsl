//! cs_player cs_5_0
//! ps_world ps_5_0
// EIGENGRAU, the grey one sees when there is nothing to see. The cortex gets bored and makes its own pictures: three waves that
// cross. Along circles around the middle of the view they are a tunnel, along rays a star, askew a spiral, all three together
// honeycomb. (Bressloff, Cowan, Golubitsky, Thomas, Wiener 2001.) At first they stick to the eye. Then they stay behind when one
// turns the head, and are a place.
//
// W0: depth 0..1, brightness, how far the door is, how much snow      W1: turn of the pattern   W2: the same in the last picture
// W3: light from the door, its hue, by how much every skin was smaller in the last picture
// W8..: skins, from the inside to the outside, three each: (width, how much of it, where it was born, how many around)
//       (strength of the three waves, twist)  (their phases, hue)
// W38..: how far the phases and the twist of each have gone on since the last picture
#define NO_CONE
#include "lib/seen.hlsli"
#define FAR 90.0
#define SKINS 10
#define Deep  W[0].x
#define Glow  W[0].y
#define Long  W[0].z
#define Snow  W[0].w

float2 bend(float z, out float2 dz) {
    float w = ease(8.0, 40.0, z) * ease(Long - 6.0, Long - 40.0, z);
    float2 s, c;
    sincos(z * float2(0.052, 0.041) + float2(0.4, 2.0), s, c);
    dz = float2(2.0, 1.5) * c * float2(0.052, 0.041) * w;
    return float2(2.0, 1.5) * s * w;
}
float map(float3 p) {
    float2 dz, q = p.xy - bend(p.z, dz);
    // the eye at the end lets nobody through before it is wide awake
    return min(1.7 - length(q), Long - 1.0 + 200.0 * ease(0.55, 0.7, Door[0].z) - p.z);
}
#include "lib/march.hlsli"

// what the three waves add up to, its lines of equal height, which way it rises, and by how much it has risen since the last picture.
// foot: width of a pixel here, in cells
void form(float2 x, float4 w, float3 ph, float3 on, float foot, float wide, out float f, out float2 lines, out float2 tilt, out float rise) {
    x.x += w.w * x.y;   // (only what goes around is twisted: a ring stays a ring)
    float3 k = TAU * float3(1.1547 * x.y, x.x + 0.5774 * x.y, x.x - 0.5774 * x.y) + ph, s, c;
    sincos(k, s, c);
    float sum = max(dot(abs(w.xyz), 1.0), 1e-3);
    f = dot(w.xyz, c) / sum;
    s *= w.xyz * TAU / sum;
    tilt = -float2(s.y + s.z, 1.1547 * s.x + 0.5774 * (s.y - s.z));
    rise = -dot(s, on) / TAU;
    // the slope is nothing on a summit: a line there would be an area
    float2 d = abs(f - float2(0.02, 0.55)) / max(length(tilt), 0.6);
    float a = max(wide, foot * 0.8);
    lines = exp(-sq(d / a)) * (wide / a);
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    float3 o = Through ? r.o : qinv(W[1], r.o) * Deep, d = Through ? r.d : qinv(W[1], r.d);
    float3 col = 0, left = 1;
    float t = max(from, 0.0), far = min(FAR, to);
    // the brightest thing on this ray, and where that was in the last picture
    float3 was = o + d * 30.0;
    float most = 0.0;
    [loop] for (int i = 0; i < SKINS; i++) {
        float4 A = W[8 + i * 3], B = W[9 + i * 3], C = W[10 + i * 3], on = W[38 + i];
        // along the ray to the next skin: as if the tunnel were straight, a few times over
        float2 dz, q;
        float f = 1.0;
        [loop] for (int k = 0; k < 7; k++) {
            float3 p = o + d * t;
            q = p.xy - bend(p.z, dz);
            float2 v = d.xy - dz * d.z;
            float a = dot(v, v), b = dot(q, v), c = dot(q, q) - A.x * A.x;
            f = abs(c) / (2.0 * A.x);
            if (f < 0.002 * (1.0 + t * 0.1) || t > far) break;
            // (in a bend it may have gone a little too far: then this leads back)
            t += clamp((-b + sqrt(max(b * b - a * c, 0.0))) / max(a, 1e-6), -9.0, 9.0);
        }
        if (t > far) break;
        if (A.y <= 0.001) continue;
        float3 p = o + d * t;
        float2 n = q / max(length(q), 1e-4), v = d.xy - dz * d.z;
        float face = saturate(abs(dot(n, v))), cell = TAU * A.x / A.w;
        // (Behind a bend a ray may still be looking for its skin. Left out, there would be a hole with an edge. So whatever is not
        // certain yet melts into its own glow)
        float foot = broad(t) / max(face, 0.05) / cell + 8.0 * f;
        float h, rise; float2 l, tilt;
        form(float2(atan2(q.y, q.x) * A.w / TAU, (p.z - A.z) / cell), B, C.xyz, on.xyz, foot, 0.013, h, l, tilt, rise);
        float air = exp(-t * 0.055) * A.y;
        float hu = C.w + p.z * 0.012;
        float3 e = lch(0.68, 0.25, hu) * l.x * 1.5 + lch(0.78, 0.20, hu + 0.22) * l.y * 2.6;
        // the cells are drops of glass: their rims catch light, each in its own colour, and they darken what is behind them
        float in_ = ease(0.0, 0.5, h), thin = 1.0 - saturate(foot * 3.0);
        float2 n2 = tilt * 0.16 * in_ * thin;
        float3 nn = normalize(float3(-n + float2(-n.y, n.x) * n2.x, n2.y));
        float rim = pow(1.0 - saturate(abs(dot(nn, d))), 2.0);
        e += film(0.34 + 0.22 * h + 0.05 * sin(p.z * 0.2 + C.w * 9.0), saturate(abs(dot(nn, d)))) * lch(0.75, 0.13, hu + 0.1) * (0.05 + 0.75 * rim) * in_;
        e += pow(saturate(dot(reflect(d, nn), float3(0, 0, 1))), 24.0) * lch(0.85, 0.1, hu + 0.45) * in_ * 1.4 * thin;
        // wherever the voices are, rings run along the walls
        e *= 1.0 + 2.2 * rings(Through ? p : r.o + r.d * t, 1.4);
        // (what rushes past right beside the eye is quieter, or it would flash)
        float past = ease(1.5, 6.0, passing(r.d, t));
        e *= 1.0 - 0.9 * past;
        float3 c = e * air * Glow;
        col += left * c;
        float w = luma(left * c);
        if (w > most) {
            // The waves have run on: a line was where it was just as high. The skin has grown: all of it was nearer to the middle
            // and to where it was born. (Only by how much, never where: an angle is not exact enough to find a place again)
            float2 e2 = rise * tilt / (dot(tilt, tilt) + 0.5);
            float turn_ = (e2.x - B.w * e2.y + on.w * ((p.z - A.z) / cell + e2.y)) * TAU / A.w;
            float z = (p.z - A.z + e2.y * cell) * W[3].z + A.z - p.z;
            most = w;
            was = p + float3(normalize(n + turn_ * float2(-n.y, n.x)) * length(q) * W[3].z - q + dz * z, z);
        }
        left *= 1.0 - (0.10 + (0.62 * in_ + 0.28 * saturate(l.x + l.y)) * (1.0 - 0.8 * past)) * A.y;
    }
    // the light at the end
    if (W[3].x > 0.0) {
        float k = saturate(1.0 - length(normalize(float3(0, 0, Long + 14.0) - o) - d) * 0.9);
        col += left * lch(0.8, 0.10, W[3].y) * pow(k, 14.0) * W[3].x;
    }
    // grey that is not black: slow clouds, and snow that never lies still
    float2 e = eyeDir(px).xy;
    float cloud = fbm(float3(e * 1.7, Now * 0.10)) + 0.35 * noise(float3(e * 5.0, Now * 0.22));
    float3 grey = lch(0.155 + 0.05 * cloud, 0.045, 0.78 + 0.16 * noise(float3(e * 1.1 + 9.0, Now * 0.07)));
    float2 g = floor(px * Res.y / IRes.y / 2.0);
    float grain = hash31(int3(g, (int)(Now * 24.0)));
    grey *= 0.65 + 0.8 * grain * grain;
    col += left * grey * Snow;

    s.col = col;
    s.left = left * (t < to ? 0.0 : 1.0);
    if (to < 1e8 && t > to) s.left = left;
    // (all of it is light, and nothing in it is in front of anything. But where several lines are close to each other the smoothing goes
    // along with the nearest one: that should be the brightest)
    s.dist = min(t, 1e4) - saturate(most);
    // (while the pattern is flat it goes where the eye goes)
    s.was = Through ? pointWas(was) : dirWas(normalize(qrot(W[2], was - qinv(W[2], Me[0].was.xyz) * Deep)));
    return s;
}
#include "lib/entry.hlsli"
