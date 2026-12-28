//! cs_player cs_5_0
//! cs_field cs_5_0
//! ps_cone ps_5_0
//! ps_world ps_5_0
// THE CITY. Its streets run in five directions, and it is ordered everywhere without ever repeating itself: it is a flat cut
// through a cubic lattice of five dimensions (de Bruijn 1981). There are two directions left in which one can move the cut.
// Then houses shrink into the ground and others rise, and it is the same city, and a different one.
//
// In its heart stands one house with five sides, and five rings around it, one for every direction. They stand where the cut stands:
// only when it goes right through a corner of the lattice do they share a middle. Then one window in this city is a real one.
//
// W0: 1 forget (first picture), 1 the memory counts, how awake it is, how dark    W20..24: phases of the five
// W2: .y how much everything beats together (0..1)   W3: 1 the window is open, how bright it is behind it   W4: the square where one arrives
// W5: which hour it is: night, the green one, dusk, morning
#include "lib/seen.hlsli"
#include "lib/being.hlsli"
#define FAR 420.0
#define S 30.0
#define ROAD 3.1
static const float2 E[5] = { float2(1, 0), float2(0.30901699, 0.95105652), float2(-0.80901699, 0.58778525), float2(-0.80901699, -0.58778525), float2(0.30901699, -0.95105652) };
float ph(int j) { return W[20 + j].x; }
float3 at(float3 night, float3 green, float3 dusk, float3 dawn) { return mul(W[5], float4x3(night, green, dusk, dawn)); }
RWTexture2D<float4> Lit : register(u0);
static bool Dry = false;   // without the water: then it is worked out exactly instead of being walked towards

struct Lot { float edge; int side; float3 h; float2 id; float second; };
Lot lot(float2 x) {
    Lot l;
    l.edge = 1e9; l.side = 0; l.second = 1e9;
    int3 a = 0;
    [unroll] for (int j = 0; j < 5; j++) {
        float s = dot(x, E[j]) / S + ph(j), k = floor(s), f = s - k, d = min(f, 1.0 - f) * S;
        a += (int)k * int3(1 + j * 7, 3 + j * j * 5, 11 - j * 3);
        l.second = min(l.second, max(d, l.edge));
        if (d < l.edge) { l.edge = d; l.side = f < 0.5 ? j : j + 5; }
    }
    l.h = hash33(a);
    l.id = float2(a.xy);
    return l;
}
// a house is as high as it is wide: whatever has just been born has only its lowest storeys
static const float STEP_IN[5] = { 0.0, 1.5, 3.1, 5.0, 7.6 }, STEP_UP[5] = { 6.5, 15.0, 27.0, 43.0, 66.0 };
float house(float in_, float y, float3 h, out int storey) {
    float d = 1e9;
    storey = 0;
    float k = 0.55 + 0.95 * h.x * h.x + 0.2 * h.y;
    [unroll] for (int i = 0; i < 5; i++) {
        float2 q = float2(STEP_IN[i] - in_, y - STEP_UP[i] * k);
        float e = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
        if (e < d) { d = e; storey = i; }
    }
    return d;
}
// ---- the heart
#define TOWER 3.4
#define RINGS 9.0
static const float TIN[5] = { 3.4, 2.7, 2.0, 1.2, 0.35 }, TUP[5] = { 6.5, 15.5, 28.0, 45.0, 70.0 };
// where one is, seen from its window: to the side, up, outwards
float3 sill(float3 p) { return float3(dot(p.xz, float2(-E[4].y, E[4].x)), p.y - 1.5, dot(p.xz, E[4]) - TOWER); }
float tower(float3 p) {
    float a = -1e9, d = 1e9;
    int i;
    [unroll] for (i = 0; i < 5; i++) a = max(a, dot(p.xz, E[i]));
    [unroll] for (i = 0; i < 5; i++) {
        float2 k = float2(a - TIN[i], p.y - TUP[i]);
        d = min(d, length(max(k, 0.0)) + min(max(k.x, k.y), 0.0));
    }
    float3 q = sill(p);
    // (what is cut out goes on far outside, or it would have a front that one runs into)
    d = max(d, -sdBox(q - float3(0, 0, 13.7), float3(1.35, 1.35, 16.3)));
    if (W[3].x < 0.5) d = min(d, sdBox(q + float3(0, 0, 0.16), float3(1.37, 1.37, 0.04)));
    // its frame
    float2 f = abs(q.xy);
    d = min(d, length(float2(sdBox2(f, float2(1.42, 1.42)), q.z)) - 0.075);
    return d;
}
float hoop(float3 p, int j, out float along) {
    float2 e = E[j];
    float2 u = float2(dot(p.xz, float2(-e.y, e.x)), p.y - 4.2);
    along = atan2(u.x, u.y);
    return length(float2(length(u) - RINGS, dot(p.xz, e) - (ph(j) - 0.5) * 5.5)) - 0.12;
}
float heart(float3 p, out int part) {
    part = 0;
    float r = length(p.xz);
    if (r > 24.0) return r - 21.0;
    float d = tower(p), u;
    [loop] for (int j = 0; j < 5; j++) {
        float k = hoop(p, j, u);
        if (k < d) { d = k; part = j + 1; }
    }
    return d;
}
#define FLOW
// whoever comes close to the window that is a real one is drawn towards the middle of it
float3 flow(Player m) {
    if (W[3].x < 0.5) return 0;
    float3 q = sill(m.pos.xyz);
    float k = ease(3.6, 0.6, q.z) * (q.z > -0.2) * ease(3.4, 2.2, abs(q.x));
    float2 t = float2(-E[4].y, E[4].x) * clamp(-q.x * 2.6, -2.2, 2.2) - E[4] * 1.1 * ease(0.9, 0.3, abs(q.x));
    return float3(t.x, 0, t.y) * k;
}
float map(float3 p) {
    Lot l = lot(p.xz);
    float in_ = l.edge - ROAD;
    int st;
    float d = house(in_, p.y, l.h, st) - 0.12;
    // whoever lives next door begins on the other side of the street
    d = min(d, l.edge + ROAD - 0.1);
    // two open places: the one where one arrives, and the heart
    d = smax(d, 25.0 - length(p.xz), 2.0);
    d = smax(d, W[4].z - length(p.xz - W[4].xy), 2.0);
    d = min(d, heart(p, st));
    if (!Dry) d = min(d, p.y);
    return d;
}
#include "lib/march.hlsli"

float hueOf(int j) { return 0.62 + 0.2 * ((uint)j % 5u); }
// waves from five sides: their sum is as ordered as the city, and as restless as water
Water water(float2 x, float strong) {
    Water w = (Water)0;
    [unroll] for (int j = 0; j < 5; j++) {
        float2 d = E[j], e = E[j].yx * float2(1, -1);
        float v = 1.1 + 0.07 * j;
        wave(w, d, dot(x, d) * 1.9 + Now * v + j * 1.3, 1.9, 0.030 * strong, v);
        wave(w, e, dot(x, e) * 4.9 - Now * 2.1 + j, 4.9, 0.014 * strong, -2.1);
    }
    return w;
}
// stars are where five waves agree. The same five phases as in the streets
float3 heaven(float3 d) {
    float up = max(d.y, 0.0);
    float3 c = lerp(at(lch(0.38, 0.105, 0.66), lch(0.46, 0.11, 0.46), lch(0.46, 0.17, 0.95), lch(0.74, 0.12, 0.13)),
                    at(lch(0.135, 0.085, 0.77), lch(0.17, 0.08, 0.60), lch(0.20, 0.12, 0.80), lch(0.46, 0.11, 0.76)), ease(0.0, 0.5, up));
    c += at(lch(0.62, 0.13, 0.13), lch(0.76, 0.17, 0.38), lch(0.72, 0.17, 0.10), lch(0.92, 0.12, 0.24)) * exp(-up * 15.0) * 0.30;
    c += at(lch(0.55, 0.14, 0.92), lch(0.60, 0.13, 0.50), lch(0.62, 0.19, 0.02), lch(0.82, 0.12, 0.04)) * exp(-up * 6.0) * 0.12;
    float2 q = d.xz / (up + 0.55) * 9.0;
    float a = 0.0, b = 0.0;
    [unroll] for (int j = 0; j < 5; j++) {
        float s = dot(q, E[j]);
        a += cos(TAU * (s * 0.55 + ph(j)));
        b += cos(TAU * (s * 1.45 - ph(j) * 1.7) + Now * 0.03);
    }
    float v = ease(0.02, 0.35, up);
    float star = pow(saturate(a / 5.0), 22.0) * 5.0 + pow(saturate(b / 5.0), 26.0) * 3.0;
    c += lch(0.92, 0.07, 0.66 + 0.18 * sin(a * 2.0)) * star * v;
    // thin lines between them, like frost
    c += lch(0.62, 0.15, 0.70 + 0.05 * a) * exp(-sq((a - 1.15) / 0.075)) * 0.20 * v;
    c += lch(0.62, 0.15, 0.92) * exp(-sq((a + 0.55) / 0.05)) * 0.10 * v;
    return c;
}
// ---- behind a window is a room. In some of them somebody has left the light on, and in some of these somebody is at home
// `deep`: how far behind the glass whatever one sees is. (0: it is dark, and one sees the sky in the glass)
float3 window(float3 p, float3 d, float3 n, float2 tangent, float3 h, float awake, float foot, out float glass, out float deep) {
    deep = 0.0;
    float2 g = float2(dot(p.xz, tangent) / 2.3, p.y / 3.1);
    int2 cell = (int2)floor(g);
    float2 f = frac(g);
    float3 r = hash33(int3(cell, (int)(h.x * 4096.0))), r2 = hash33(int3(cell + 77, (int)(h.y * 4096.0)));
    float2 e = abs(f - 0.5) - float2(0.34, 0.33);
    glass = saturate(0.5 - max(e.x * 2.3, e.y * 3.1) / max(foot, 0.004));
    if (glass <= 0.0) return 0;
    // look into it: a box as deep as it is wide
    float3 v = float3(dot(d.xz, tangent) / 2.3, d.y / 3.1, -dot(d, n) / 2.8);
    v = abs(v) < 1e-4 ? 1e-4 : v;
    float3 o = float3(f, 0.0), t3 = (step(0.0, v) - o) / v;
    float t = min(t3.x, min(t3.y, t3.z));
    float3 q = o + v * t;
    // (nobody's light is suddenly on or off: how awake it is out there changes along the wall, and the edge would run over the glass)
    float on = ease((r.x - 1.0 + lerp(0.36, 0.95, awake)) * 9.0 + 0.5);
    float flick = 0.86 + 0.14 * sin(Now * (0.4 + r.y) + r.z * 20.0);
    float3 dark = lch(0.20, 0.06, 0.70) * 0.3;
    if (on <= 0.0) return dark;
    deep = on > 0.5 ? t : 0.0;
    float hu = r.y < 0.62 ? 0.13 + 0.07 * r.z : 0.45 + 0.6 * r.z, fine = saturate(1.4 - foot * 14.0);
    // wallpaper: everybody has another one
    float2 w = t3.z <= t ? q.xy : t3.x <= t ? q.zy : q.xz;
    float kind = r2.x * 5.0, pat;
    float2 m = w * float2(2.3, 3.1);
    if (kind < 1.0) pat = sin(m.x * 14.0);
    else if (kind < 2.0) pat = cos(m.x * 9.0) * cos(m.y * 9.0) * 1.6;
    else if (kind < 3.0) pat = sin(m.y * 11.0 + 1.6 * sin(m.x * 5.0));
    else if (kind < 4.0) pat = sin(length(frac(m * 0.8) - 0.5) * 34.0 - Now * 0.7);
    else pat = sin(m.x * 7.0 + m.y * 7.0) * sin(m.x * 7.0 - m.y * 7.0) * 1.5;
    pat = lerp(0.0, clamp(pat, -1.0, 1.0), fine);
    bool floor_ = t3.y <= t && v.y < 0.0, top = t3.y <= t && v.y > 0.0;
    float3 lamp = float3(0.5, 0.86, 0.5);
    float l = 1.0 / (0.22 + 5.0 * dot(q - lamp, q - lamp));
    float3 a = lch(0.66 + 0.14 * r.z + 0.09 * pat, 0.13 + 0.03 * pat, hu + 0.05 * q.y + 0.05 * pat);
    if (floor_) a = lch(0.42 + 0.05 * pat, 0.10, hu + 0.55);
    if (top) a = lch(0.84, 0.05, hu);
    // a skirting board, and a picture on the wall
    if (t3.z <= t) {
        float2 k = abs(q.xy - float2(0.30 + 0.4 * r2.y, 0.56)) - float2(0.13, 0.12);
        float in_ = saturate(-max(k.x * 2.3, k.y * 3.1) / 0.02 + 0.5) * step(0.4, r2.z);
        float2 z = (q.xy - float2(0.30 + 0.4 * r2.y, 0.56)) * 9.0;
        a = lerp(a, film(0.25 + 0.5 * sq(length(z)) + 0.2 * sin(atan2(z.y, z.x) * (3.0 + floor(r.z * 6.0)) + Now * 0.4), 0.9) * 0.9, in_);
        a *= 1.0 - 0.5 * exp(-sq((max(k.x * 2.3, k.y * 3.1) - 0.02) / 0.02)) * step(0.4, r2.z);
    }
    a *= 0.55 + 0.45 * saturate(8.0 * min(min(min(q.x, 1.0 - q.x), min(q.y, 1.0 - q.y)), 1.0));
    float3 c = a * l * flick;
    // the lamp
    float tl = 0.5 / max(v.z, 1e-3);
    float2 b = (o + v * tl).xy - lamp.xy;
    if (tl < t) c += lch(0.95, 0.08, hu) * exp(-dot(b * float2(2.3, 3.1), b * float2(2.3, 3.1)) * 90.0) * 5.0;
    // whoever lives there: light, like oneself. It comes to the window when somebody sings in the street
    if (r2.y > 0.55 && fine > 0.05) {
        float z0 = lerp(0.62, 0.22, awake), tb = z0 / max(v.z, 1e-3);
        if (tb < t) {
            float2 at = float2(0.5 + 0.16 * sin(Now * 0.5 + r.x * 30.0), 0.46 + 0.07 * sin(Now * 0.83 + r.y * 30.0));
            float2 k = ((o + v * tb).xy - at) * float2(2.3, 3.1) / 0.78;
            c = c * (1.0 - 0.5 * fine) + being(k, r2.z + 0.5, 0.25 + 0.75 * awake, awake * env((int)(r.z * 15.99)), r.z * 20.0, Now) * 1.25 * fine;
        }
    }
    return lerp(dark, c * (0.95 + 0.75 * awake), on);
}
// which way a wall faces: one of five, or the opposite of it. (Not what `normal` finds. From the middle of the city to here it is a long
// way, and a hair's breadth in the direction would move all the windows by half a hand, in every pixel in another way)
float2 facing(float2 n) {
    float2 f = E[0];
    float most = 0.0;
    [unroll] for (int i = 0; i < 5; i++) { float k = dot(n, E[i]); if (abs(k) > abs(most)) { most = k; f = E[i]; } }
    return most < 0.0 ? -f : f;
}
struct Skin1 { float3 a, glow; float gloss, glass, deep; };
Skin1 paint(float3 p, float3 d, float3 n, float t, float awake) {
    Skin1 o;
    float past = rush(d, n, t);
    Lot l = lot(p.xz);
    int j = (uint)l.side % 5u, own = (int)(l.h.x * 4.99);
    // around the two open places houses are cut off in a curve. Such a wall stands at no street: it has the colour of its house. (Or it
    // would change all at once, whenever the line between two streets glides along it)
    float street = n.y > 0.6 ? 1.0 : ease(0.97, 0.995, abs(dot(n.xz, E[j])));
    float hu = lerp(hueOf(own), hueOf(j), street) + 0.12 * (l.h.z - 0.5);
    float foot = t * pixel();   // (`t` is all the way from the eye)
    float all_ = sq(0.5 + 0.5 * cos(TAU * Beat * 0.5));
    o.a = lch(0.36 + 0.10 * l.h.y, 0.075, 0.70 + 0.30 * l.h.z);
    o.glow = 0; o.gloss = 0.8; o.glass = 0; o.deep = 0;
    float2 each = 0.5 + 0.5 * sin(Now * (0.7 + 0.13 * float2(own, j)) + float2(own, j) * 1.9);
    float beat = lerp(lerp(each.x, each.y, street), all_, W[2].y);
    float2 w0 = facing(n.xz), tg = float2(-w0.y, w0.x);
    int part;
    if (length(p.xz) < 23.0 && heart(p, part) < 0.02 + t * 0.003) {
        // ---- the heart
        if (part > 0) {
            // tubes full of light: white in the middle, deep at the edge, and from close by one sees the thread that winds in them
            float u;
            hoop(p, part - 1, u);
            float2 e = E[part - 1];
            float face = saturate(dot(n, -d)), near = ease(18.0, 5.0, t), h = hueOf(part - 1);
            float run = frac(u / TAU * 2.0 - Now * 0.17 - part * 0.2);
            float lit = (0.55 + 3.2 * lerp(exp(-(1.0 - run) * 6.0) * ease(1.0, 0.988, run), all_, W[2].y)) * lerp(1.0, 0.68, ease(5.0, 1.0, t));
            float turn = atan2(dot(p.xz, e) - (ph(part - 1) - 0.5) * 5.5, length(float2(dot(p.xz, float2(-e.y, e.x)), p.y - 4.2)) - RINGS);
            float wind = 0.5 + 0.5 * cos(turn * 2.0 + u * 48.0 + Now * 2.4);
            float3 tube = lerp(lch(0.44, 0.19, h + 0.12 * sign(sin(TAU * (0.78 - h)))), lch(0.93, 0.10, h), saturate(pow(face, 3.0) * lerp(1.0, 0.30 + 0.9 * wind, ease(9.0, 3.0, t))));
            o.a = lch(0.6, 0.15, h);
            o.glow = lerp(lch(0.80, 0.19, h), tube * 1.25, near) * lit * 1.2;
            o.gloss = 0.3;
            return o;
        }
        float3 q = sill(p);
        float2 f = abs(q.xy);
        o.a = lch(0.20, 0.07, 0.72);
        o.gloss = 1.2;
        if (abs(q.z) < 0.09 && max(f.x, f.y) > 1.33 && max(f.x, f.y) < 1.52) {
            // the frame of the one window, a tube of light as well
            float face = saturate(dot(n, -d));
            o.a = lch(0.80, 0.13, 0.20);
            o.glow = lerp(lch(0.62, 0.18, 0.07), lch(0.93, 0.10, 0.21), face * face * face) * (0.55 + 0.75 * W[3].y);
        } else if (q.z < -0.02 && q.z > -3.0 && max(f.x, f.y) < 1.38) {
            // milk glass, with the five waves pressed into it. Somebody has left the light on, and somebody is there. One sees that, but not who
            float2 bent = 0;
            [unroll] for (int i = 0; i < 5; i++) bent -= sin(TAU * (dot(q.xy, E[i]) * 1.9 + 0.2 * i)) * E[i];
            bent *= saturate(1.5 - foot * 12.0);
            float k = 0.5 + 0.5 * noise(float3(q.xy * 0.9, Now * 0.25));
            float2 w = q.xy + bent * 0.11 - float2(0.62 * sin(Now * 0.31), -0.1 + 0.42 * sin(Now * 0.47 + 1.0));
            float r = length(w), wreath = exp(-sq((r - 0.60 - 0.13 * cos(5.0 * atan2(w.y, w.x) + Now * 0.5)) / 0.15));
            o.a = 0.1;
            o.glow = lch(0.66, 0.15, 0.97 + 0.14 * k + 0.05 * q.y) * (0.26 + 0.20 * k);
            o.glow += lch(0.96, 0.08, 0.17) * exp(-r * r * 4.5) * 1.5 + lch(0.84, 0.16, 0.30 + 0.25 * r) * wreath * 0.55;
            o.glow *= (1.0 + 0.16 * dot(bent, float2(0.35, 0.94))) * (1.0 + 1.6 * W[3].y);
        } else if (n.y < 0.5) {
            float a1 = -1e9, a2 = -1e9;
            [unroll] for (int i = 0; i < 5; i++) { float k = dot(p.xz, E[i]); a2 = max(a2, min(a1, k)); a1 = max(a1, k); }
            // (two windows on every side of every storey, however narrow it is up there)
            float3 w = p.y > 3.2 ? window(float3(p.x * TOWER / a1, p.y, p.z * TOWER / a1), d, n, tg, float3(0.31, 0.57, 0.23), max(awake, 0.9 * W[2].y), foot, o.glass, o.deep) : 0;
            o.glow = w * lerp(1.0, 0.7 + 0.8 * all_, W[2].y);
            if (p.y < 6.5) {
                // on its walls five waves meet, the same five as in the streets. Only where the cut is right do they agree on a flower
                float2 u = float2(dot(p.xz, tg), p.y - 1.5), g = 0;
                float m = 0.0;
                [unroll] for (int i = 0; i < 5; i++) {
                    float s, c;
                    sincos(TAU * (dot(u, E[i]) * 0.46 + ph(i)), s, c);
                    m += c; g -= s * E[i];
                }
                float steep = max(length(g) * TAU * 0.46, 0.5), wide = 0.018 + foot * 0.7, lines = 0.0;
                [unroll] for (int k = 0; k < 4; k++) lines += exp(-sq((m - (k * 1.55 - 2.9)) / (steep * wide))) * (0.018 / wide + 0.25);
                float fade = ease(6.5, 5.2, p.y), run = 0.5 + 0.5 * sin(m * 1.3 - Now * 1.6);
                o.a = lerp(o.a, lch(0.27 + 0.045 * m, 0.10 + 0.012 * m, 0.74 + 0.045 * m), fade);
                o.glow += (lch(0.80, 0.17, 0.60 + 0.085 * m + 0.03 * Now) * lines * (0.35 + 0.75 * run + 1.6 * W[2].y) + lch(0.60, 0.17, 0.80 + 0.06 * m) * sq(saturate(m * 0.2)) * (0.30 + 1.4 * W[2].y)) * fade;
            }
            // thin lines go up along its corners
            float up = frac(p.y / 34.0 - Now * 0.12);
            o.glow += lch(0.84, 0.15, 0.62 + p.y * 0.01) * exp(-sq((a1 - a2) / (0.05 + foot))) * (0.3 + 2.6 * lerp(exp(-(1.0 - up) * 8.0), all_, W[2].y));
        }
        return o;
    }
    if (n.y > 0.6) {
        // roofs are gardens
        float4 sk = skin3(p, n, 11.0, foot);
        o.a = lch(0.34 + 0.3 * sk.w, 0.14, 0.40 + 0.25 * l.h.z + 0.08 * sk.w);
        o.glow = lch(0.70, 0.17, hu) * sk.w * (0.10 + 0.25 * beat);
        o.gloss = 0.15;
    } else {
        float glass;
        // (window, wall, window, wall: there is one every 2.3 metres, and whoever flies along a house has more than three of them go by in a
        // second. That close to them, and that quick, their light is faint, and they and the wall are almost one)
        float quick = max(past, ease(5.5, 8.5, length(myWay())) * ease(14.0, 6.0, t));
        float3 w = window(p, d, n, tg, l.h, awake, foot, glass, o.deep) * lerp(1.0, 0.25, quick);
        glass *= 1.0 - 0.65 * quick;
        o.glass = glass;
        float far_ = saturate(1.5 - foot * 1.1), near_ = saturate(1.6 - foot * 22.0);
        // on some walls something is painted, and it is still growing
        float kind = frac(l.h.y * 7.31);
        float large = kind < 0.3 ? 26.0 : 13.0;
        float4 sk = skin3(p, n, large, foot);
        sk.w = crisp(sk.w, large, foot, ease(2.2, 0.7, haste(d, n, t, 0.0)));
        float mural = kind < 0.30 ? 1.0 : kind < 0.62 ? 0.42 : 0.12;
        float vein = lerp(ease(0.35, 0.8, sk.w), 0.35, 0.75 * past), wave = sq(0.5 + 0.5 * sin(p.y * 0.35 + dot(p.xz, E[j]) * 0.2 * street - Now * 0.8 + l.h.x * 9.0));
        float4 more = closer(p, n, n, d, t, foot, 4.0, 0.0) * (1.0 - glass);
        vein = saturate(vein * (1.0 + 0.45 * more.w) + 0.10 * more.w);
        o.a = lerp(o.a, lch(0.50, 0.15, hu + 0.35), vein * mural * 0.6) * (1.0 + 0.35 * more.w);
        o.glow = lch(0.62, 0.19, hu + 0.35 + 0.15 * sk.w) * vein * mural * (0.05 + 0.30 * wave + 0.5 * awake) * (1.0 - glass) * lerp(1.0, 0.45, quick);
        // plaster, and a sill under every window
        float2 g = float2(dot(p.xz, tg) / 2.3, p.y / 3.1), e = abs(frac(g) - 0.5) - float2(0.34, 0.33);
        float rim = max(e.x * 2.3, e.y * 3.1);
        o.a *= 1.0 + near_ * (0.25 * exp(-sq((rim - 0.05) / 0.03)) - 0.35 * exp(-sq((rim - 0.12) / 0.05)));
        o.a = lerp(o.a, o.a * 0.3, glass);
        o.glow = lerp(o.glow, w * lerp(1.0, 0.75 + 0.7 * beat, W[2].y), glass);
        o.gloss = lerp(0.35, 1.3, glass);
        // every edge is drawn once more, in the colour of its street
        float y = p.y / 3.1;
        float band = exp(-sq((frac(y) - 0.0) / 0.03)) + exp(-sq((frac(y) - 1.0) / 0.03));
        o.glow += lch(0.72, 0.19, hu) * band * step(0.82, hash21(int2((int)floor(y + 0.5), (int)(l.h.y * 900.0)))) * (0.35 + 0.9 * beat) * far_;
    }
    // corners glow where two streets meet
    float corner = exp(-sq((l.second - l.edge) / 0.16)) * street;
    o.glow += lch(0.80, 0.17, hu + 0.1) * corner * (n.y < 0.5) * (0.25 + 1.1 * beat) * saturate(1.3 - t / 220.0) * lerp(1.0, 0.2, past);
    return o;
}
// light that runs along the streets
float3 traffic(float2 x, float foot) {
    float3 c = 0;
    [unroll] for (int j = 0; j < 5; j++) {
        float s = dot(x, E[j]) / S + ph(j), k = floor(s + 0.5), a = abs(s - k) * S;
        float u = dot(x, float2(-E[j].y, E[j].x));
        float dir = hash11((int)k * 5 + j) < 0.5 ? -1.0 : 1.0;
        float run = frac(u / 46.0 * dir - Now * (0.10 + 0.012 * j) - hash11((int)k * 7 + j + 50));
        float w = 0.055 + foot * 0.6, ahead = run * 46.0;
        float line_ = exp(-sq(a / w)) * (0.055 / w);
        // (in front of its head it still shines a little way ahead: a wide glow must not end in a straight cut)
        c += lch(0.80, 0.19, hueOf(j)) * line_ * (0.18 + 3.4 * (exp(-(1.0 - run) * 9.0) + exp(-sq(ahead * 3.0))) + lerp(0.0, 1.6, W[2].y) * sq(0.5 + 0.5 * cos(TAU * Beat * 0.5)));
        c += lch(0.70, 0.17, hueOf(j)) * (exp(-a * 1.1 - (1.0 - run) * 7.0) + exp(-length(float2(a, ahead)) * 1.1)) * 0.15;
    }
    return c;
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0; s.dist = 1e4; s.col = 0; s.was = skyWas(r.d);
    Dry = true;
    float3 left = 1.0, col = 0;
    float gone = 0.0;
    // the water: where, how it moves, what lies on it, and what it mirrors
    float3 spot = 0, lies = 0;
    Water w = (Water)0;
    float4 mirrored = 0;
    bool wet = false;
    [loop] for (int hop_ = 0; hop_ < 2; hop_++) {
        float far = hop_ ? 230.0 : FAR;
        float pool = r.d.y < -1e-5 && r.o.y > 0.0 ? -r.o.y / r.d.y : 1e9;
        far = min(far, min(pool, hop_ ? 1e9 : to));
        float t = march(r.o, r.d, hop_ ? 0.05 : from, far, pixel() * (hop_ ? 0.9 : 0.75), hop_ ? 150 : 260);
        bool hit = t < far;
        t = min(t, far);
        float3 p = r.o + r.d * t;
        gone += t;
        float3 hz = heaven(normalize(float3(r.d.x, abs(r.d.y) * 0.4 + 0.03, r.d.z)));
        float air = exp(-gone * 0.0062);
        float haze = exp(-max(p.y, 0.0) * 0.02);
        if (hit) {
            float awake = saturate(Field.SampleLevel(Wrap, p.xz / 512.0 + 0.5, 0).x * W[0].y + W[0].z);
            float3 n = normal(p, 0.004 + broad(t) * 0.8);
            float2 wall = facing(n.xz);
            if (dot(n.xz, wall) > 0.99995) n = float3(wall.x, 0.0, wall.y);
            Skin1 k = paint(p, r.d, n, Came + t, awake);
            float ao = open(p, n, 2.2);
            float3 amb = lerp(at(lch(0.46, 0.11, 0.05), lch(0.52, 0.12, 0.42), lch(0.60, 0.16, 0.06), lch(0.88, 0.12, 0.14)),
                              at(lch(0.60, 0.10, 0.68), lch(0.60, 0.11, 0.55), lch(0.62, 0.14, 0.88), lch(0.92, 0.07, 0.76)), 0.5 + 0.5 * n.y);
            float3 c = k.a * amb * (0.25 + 0.75 * ao);
            // the streets shine on what stands next to them
            c += k.a * traffic(p.xz, 1.0) * exp(-p.y * 0.35) * 1.4;
            c += k.a * lampAt(p, n);
            float fr = 0.04 + 0.96 * pow(1.0 - saturate(dot(n, -r.d)), 5.0);
            c += heaven(reflect(r.d, n)) * fr * k.gloss * 0.8 * ao;
            c += k.glow;
            c += rings(p, 0.7) * (0.25 + k.a);
            col += left * lerp(hz * 0.55, c, air);
            if (hop_) mirrored = float4(p, 1.0);
            else if (k.glass < 0.5) { s.dist = t; s.was = pointWas(p); }
            else {
                // whatever is behind the glass, or in it, goes by more slowly than the wall. (And the edge between them belongs to the wall)
                s.dist = t * 1.02 + k.deep;
                s.was = k.deep > 0.0 ? pointWas(p + r.d * k.deep) : skyWas(r.d);
            }
            left = 0;
            break;
        }
        // here one looks into another place: through a window, or down into the water
        bool way_ = !hop_ && to <= far + 1e-3 && to < 1e8;
        if (way_ && Door[0].x < 1.5) {
            col += left * hz * 0.55 * (1.0 - air);
            s.dist = to;
            s.left = left * air;
            left = 0;
            break;
        }
        if (pool > far + 1e-3) {
            float3 sk = heaven(r.d);
            col += left * sk;
            mirrored = float4(r.d, 0.0);
            left = 0;
            break;
        }
        // ---- water, a hand deep, over everything
        if (!hop_) { s.dist = t; s.was = pointWas(p); }
        float foot = broad(t);
        Came += t * Apart;
        w = water(p.xz, 1.0 / (1.0 + gone * gone * 0.0006));
        float3 n = upOf(w);
        // where a ring of the voice passes, the water rises
        float3 v = -r.d;
        float c1 = saturate(dot(n, v)), fr = 0.03 + 0.97 * pow(1.0 - c1, 4.0);
        float3 ground = lch(0.12, 0.05, 0.74) * 0.35 + traffic(p.xz + n.xz * 1.4, foot);
        float4 fl = Field.SampleLevel(Wrap, p.xz / 512.0 + 0.5, 0) * W[0].y;
        ground += rings(p, 0.5) * 0.7;
        ground += lch(0.55, 0.15, 0.68 + 0.3 * fl.y) * fl.x * 0.03;
        if (way_) {
            float rim = Door[0].z * ease(Door[0].y, Door[0].y - 3.0, length(p.xz - Door[1].xz)), m;
            Onward = bent(r.d, n, 1.0 / 1.33, abs(r.o.y), m);
            // (straight down it mirrors next to nothing. No ray goes there for that)
            fr = lerp(fr, m * ease(0.02, 0.07, m), rim);
            s.left = left * air * (1.0 - fr) * rim;
            ground *= 1.0 - rim;
        }
        col += left * lerp(hz * 0.55, ground * (1.0 - fr), air);
        left *= fr * air;
        if (max3(left) < 0.012) { left = 0; break; }
        r.d = reflect(r.d, n);
        r.d.y = max(r.d.y, 0.012); r.d = normalize(r.d);
        spot = p; lies = col; wet = true;
        r.o = p + float3(0, 0.02, 0);
    }
    s.col = col;
    // (two things in one pixel, and each of them moves in its own way: the brighter one decides)
    if (wet && !Through && max3(col - lies) > max3(lies)) s.was = pointWas(ranFrom(spot, mirrored, w));
    return s;
}
#include "lib/entry.hlsli"

// which houses have heard something. x: how brightly they answer, y: in which colour
[numthreads(8, 8, 1)]
void cs_field(uint3 id : SV_DispatchThreadID) {
    int2 q = id.xy;
    if (W[0].x > 0.5) { Lit[q] = 0; return; }
    float4 c = Field[q];
    float2 p = ((float2)q + 0.5) - 256.0;
    c.x = max(c.x - Dt * 0.022, 0.0);
    [loop] for (int i = 0; i < 8; i++) {
        float age = Pulse[i].w;
        if (age < 0.0 || age > 5.0) continue;
        float2 d = p - Pulse[i].xz; d -= 512.0 * round(d / 512.0);
        float k = exp(-sq((length(d) - age * PulseC[i].z) * 0.5)) * PulseC[i].x;
        if (k > 0.02) { c.x = min(c.x + k * Dt * 9.0, 1.0); c.y = lerp(c.y, PulseC[i].y, saturate(k * Dt * 8.0)); }
    }
    Lit[q] = c;
}
