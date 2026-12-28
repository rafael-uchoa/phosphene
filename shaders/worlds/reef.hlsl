//! cs_player cs_5_0
//! ps_cone ps_5_0
//! ps_world ps_5_0
// THE REEF. It has four directions, and we see three of them at a time. The fourth one is colour: straight ahead everything is
// turquoise, but one can turn until ahead leads into the violet, and the reef changes shape because it is another reef there.
//
// Me.ext[0]: where one stands: s in the slice, x and w of the four, angle of the slice
// W0: the same for whoever looks in from outside   W1: seconds since the sleeper woke, how late it is: 0 noon .. 1 night
// W4: the one who sings: middle in the slice, how far it leans out of it   W5: its turn   W6: angle between it and the slice, how
//     much of it is alive, its voice, its hue   W7: where its hall is, how large   W8, W9: where it was in the last picture, and its turn
#include "lib/seen.hlsli"
#include "lib/paper.hlsli"
#define FAR 130.0

#define PREPARE
static float4 Pv = 0;
static float2 Cs = float2(1, 0);
static float2 Wcs = float2(1, 0);
void prepare(Player m) {
    Pv = Through ? W[0] : m.ext[0];
    sincos(Pv.w, Cs.y, Cs.x);
    sincos(W[6].x, Wcs.y, Wcs.x);
}
// the way out is open, and one is under it
bool leaving(float3 p) { return Door[0].x > 1.5 && Door[0].x < 2.5 && Door[0].w > 0.5 && Door[0].z > 0.35 && length(p.xz - Door[1].xz) < Door[0].y - 0.6; }
#define AFTER
void after(inout Player m, float3 from, bool fresh) {
    if (fresh) m.ext[0] = float4(m.pos.x, m.pos.x, W[0].z, Axis);
    // nobody gets out where there is nothing
    if (m.pos.y > -0.03 && !leaving(m.pos.xyz)) { m.pos.y = -0.03; m.vel.y = min(m.vel.y, 0.0); }
    float2 c;
    sincos(m.ext[0].w, c.y, c.x);
    float ds = m.pos.x - m.ext[0].x;
    m.ext[0] = float4(m.pos.x, m.ext[0].yz + ds * c, Axis);
}
#define FLOW
float3 flow(Player m) {
    // the water draws one down from the surface, until it lets one go
    float near_ = ease(-3.2, 0.0, m.pos.y);
    return float3(0, leaving(m.pos.xyz) ? 1.6 * near_ : -2.4 * near_, 0);
}
// from the slice into all four
float4 four(float3 p) { return float4(Pv.y + (p.x - Pv.x) * Cs.x, p.y, p.z, Pv.z + (p.x - Pv.x) * Cs.y); }

// ---- what grows here
float knit(float4 x) { return dot(sin(x), cos(x.yzwx)); }
// The way down: a gorge full of light, a throat, the hall. It is the same in every slice, and so nobody ever turns himself into a
// wall there. Mirrors `swim` in reef.rs
float3 swim(float z) {
    return float3(8.5 * sin(z * 0.125) * ease(0.0, 16.0, z) * ease(60.0, 40.0, z), lerp(-6.0, -33.0, ease(6.0, 50.0, z)), lerp(6.4, 4.3, ease(12.0, 30.0, z)));
}
float carve(float3 p) {
    if (p.z < -14.0 || p.z > 62.0) return -1e3;
    float3 k = swim(p.z);
    float2 q = p.xy - k.xy;
    // open towards the light at first
    q.y *= q.y > 0.0 ? lerp(1.0, 0.16, ease(34.0, 20.0, p.z)) : 1.0;
    return k.z - length(float3(q, max(-4.0 - p.z, 0.0)));
}
float reef(float4 X, float3 p, out float fine) {
    float4 q = X * float4(0.105, 0.135, 0.105, 0.085);
    float g = knit(q + 0.35 * sin(q.wxyz * 1.7));
    // halls, and roofs with holes in them; towards the light there is less and less of it
    float d = (g - 0.10 + 1.5 * ease(-16.0, -4.0, X.y)) * 6.6;
    d = smin(d, X.y + 58.0 + 3.0 * sin(q.x * 3.0) * sin(q.z * 3.0 + q.w), 9.0);
    // it ends a little below the surface
    d = smax(d, X.y + 3.4, 4.0);
    // the hall, and a well that leads from it to the light
    float3 h = X.xyz - W[7].xyz;
    d = smax(d, W[7].w - length(h * float3(1.0, 1.25, 1.0)), 7.0);
    if (h.y > 0.0) d = smax(d, 12.5 - length(h.xz), 6.0);
    d = smax(d, carve(p), 3.0);
    // fingers, plates and lips
    fine = 0.0;
    if (d < 4.0 || Body) {
        float4 r = X * 0.62 + float4(0, 0, 0, 1.0);
        float a = knit(r + 0.8 * sin(r.yzwx * 0.7));
        float b = knit(X * 1.9);
        fine = a;
        d = d + 0.85 * a + 0.20 * b * saturate(0.6 - a);
    } else d -= 1.6;
    return d * 0.50;
}
// balls of four dimensions: one sees them grow out of a point, and go back into it
static float Bare = 0.0;   // 1: without the pearls. (Their cells have walls, and those must not cast shadows)
float pearls(float4 X, out float4 q, out float id) {
    const float S = 9.0, M = 1.15;   // M: so far they stay away from the walls of their cells
    q = 0; id = 0;
    if (Bare > 0.5) return 1e3;
    X -= float4(0, 0.35 * Time, 0, 0.55 * Time);
    float4 c = floor(X / S);
    float4 e = S * 0.5 - abs(X - (c + 0.5) * S);
    float wall = Body ? 1e3 : min(min(e.x, e.y), min(e.z, e.w)) + M;
    float3 k = hash33(int3(c.zxy) + (int)c.w * int3(13, 71, 5) + 40);
    id = k.z;
    if (k.z < 0.55) return wall;
    float3 h = hash33(int3(c.xyz) + (int)c.w * int3(31, 57, 97));
    float R = 0.7 + 1.5 * k.y * k.y;
    float4 m = (c + 0.5) * S + float4(h - 0.5, k.x - 0.5) * (S - 2.0 * (R + M));
    q = X - m;
    // near the surface they become smaller and smaller, like whatever rises from the deep
    R *= ease(-0.5, -6.0, m.y + 0.35 * Time);
    float d = R < 0.02 ? 1e3 : length(q) - R;
    return min(d, wall);
}
// Anemones: balls of four dimensions, too, but these sit on the coral. They draw back from whoever comes close
float bulbs(float4 X, float3 p, float d, out float4 q, out float id) {
    const float S = 2.3, M = 0.52;
    q = 0; id = 0;
    if (Bare > 0.5 || d > 0.9 || Body) return 1e3;   // (what is soft stops nobody)
    float way_ = length(p - eyeAt());
    if (way_ > 42.0) return 1e3;
    float4 c = floor(X / S), m = (c + 0.5) * S;
    float4 e = S * 0.5 - abs(X - m);
    float wall = min(min(e.x / max(abs(Cs.x), 1e-3), e.w / max(abs(Cs.y), 1e-3)), min(e.y, e.z)) + M;
    float3 h = hash33(int3(c.xyz) + (int)c.w * int3(41, 23, 67)), k = hash33(int3(c.zxy) + (int)c.w * int3(11, 83, 29) + 9);
    m += (float4(h, k.x) - 0.5) * 0.3;
    q = X - m;
    id = k.y;
    float ql = length(q), rMax = 0.48 * lerp(0.55, 1.0, k.z);
    if ((ql - rMax) * 0.8 >= min(wall, d + 0.22)) return wall;
    // where it stands in the slice, and whether there is ground for it
    float3 at = p - float3(dot(q.xw, Cs), q.yz);
    float R = 0.0, f;
    if (noise(m.xyz * 0.17 + m.w * 0.13 + 7.0) > -0.06) {
        float g = reef(m, at, f);
        R = rMax * sqrt(saturate(1.0 - sq((g - 0.20) / 0.45)));
        R *= ease(0.6, 2.6, length(at - eyeAt())) * ease(40.0, 28.0, way_);
    }
    float b = R < 0.03 ? 1e3 : (ql - R) * 0.8;
    return min(b, wall);
}
// ---- the one who sings. A body of four dimensions as well: thick in all of those that are not its length
struct Whale { float d; float3 q; float part; };
float bow(float z, float t) {
    // the wave that runs through it
    return sin(z * 0.16 + t * 0.85) * (0.05 + 0.95 * sq(saturate((4.0 - z) / 20.0))) * 1.7;
}
// where a spot of its skin was in the last picture
float3 whaleWas(float3 p) {
    float3 q = qinv(W[5], p - W[4].xyz);
    q.y += bow(q.z, Time - Dt) - bow(q.z, Time);
    return W[8].xyz + qrot(W[9], q);
}
Whale whale(float3 p) {
    Whale o;
    o.q = 0; o.part = 0;
    if (W[6].y < 0.01) { o.d = 1e3; return o; }
    float ds = p.x - W[4].x;
    float3 q = float3(ds * Wcs.x - W[4].w * Wcs.y, p.yz - W[4].yz);
    float v = ds * Wcs.y + W[4].w * Wcs.x;
    o.d = length(float4(q, v)) - 23.0;
    if (o.d > 3.0) return o;
    q = qinv(W[5], q);
    q.y -= bow(q.z, Time);
    float x = q.z;                                         // the head is ahead: +17, the tail ends at -19
    // round at the front, then one long line down to the tail
    float r = x > 5.0 ? 3.6 * pow(saturate(1.0 - sq((x - 5.0) / 13.5)), 0.58) : lerp(0.40, 3.6, ease((x + 19.0) / 25.0));
    float2 e = q.xy;
    // flat on top of the head, a full throat, and thin from side to side towards the tail
    e.y += 0.35 * ease(3.0, 15.0, x);
    e.y *= e.y > 0.0 ? lerp(1.05, 1.42, ease(2.0, 14.0, x)) : 0.92;
    e.x *= lerp(1.55, 1.0, ease(-18.0, -6.0, x));
    float d = (length(float3(e, v)) - r) * 0.62;
    d = max(d, max(x - 18.2, -19.0 - x));
    // the pleats of its throat
    float th = saturate(-q.y * 0.6) * ease(-1.0, 4.0, x) * ease(17.5, 13.0, x);
    d += th * 0.09 * sin(atan2(q.x, -q.y) * 26.0);
    // its smile
    float m = q.y + 0.95 - 0.09 * (x - 8.0) - 0.022 * sq(x - 11.0);
    if (x > 6.0) d += 0.17 * exp(-sq(m / 0.13)) * ease(6.0, 8.0, x) * ease(18.0, 16.0, x);
    o.d = d; o.part = 1.0;
    // the two long ones at its sides, beating slowly
    float3 f = float3(abs(q.x) - 2.9, q.y + 1.0, x - 7.0);
    float beat = 0.35 * sin(Time * 0.7) - 0.35;
    f.xy = spin(f.xy, -beat); f.xz = spin(f.xz, 0.55);
    float w = lerp(1.45, 0.30, sq(saturate(f.x / 9.5)));
    // a long sickle with a scalloped front, like the ones of humpbacks
    float fz = f.z + 0.030 * f.x * f.x - 0.10 * sin(f.x * 2.6) * saturate(f.z * 2.0);
    float fin = length(float3(max(f.x - 9.0, 0.0) + min(f.x, 0.0), max(abs(float2(f.y * 2.6, fz)) - float2(0.0, w), 0.0))) - 0.30;
    fin = length(float2(max(fin, 0.0), v * 0.7)) + min(fin, 0.0);
    float2 k = sminf(o.d, fin * 0.42, 1.1);
    o.d = k.x; o.part += k.y;
    // the fluke
    f = float3(abs(q.x), q.y, x + 17.4);
    float fl = f.z + 0.42 * f.x - 0.030 * f.x * f.x + 0.5;
    f.y -= 0.03 * f.x * f.x;
    float fk = length(float3(max(f.x - 5.6, 0.0), max(abs(fl) - lerp(1.45, 0.10, pow(saturate(f.x / 5.6), 1.6)), 0.0), f.y * 2.2)) - 0.24;
    fk = length(float2(max(fk, 0.0), v * 0.7)) + min(fk, 0.0);
    k = sminf(o.d, fk * 0.45, 1.0);
    o.d = k.x; o.part = lerp(o.part, 2.0, k.y);
    // and the little one on its back
    f = float3(q.x, q.y - 1.7, x + 6.5);
    float bf = length(float3(f.x * 2.0, max(abs(f.y - 0.35 + 0.45 * f.z) - 0.5, 0.0), max(abs(f.z) - 0.8, 0.0))) - 0.16;
    bf = length(float2(max(bf, 0.0), v * 0.7)) + min(bf, 0.0);
    o.d = smin(o.d, bf * 0.6, 0.7);
    o.q = float3(q.xy, x);
    o.d *= 0.9;
    return o;
}
float map(float3 p) {
    float4 X = four(p), q; float f, id;
    float d = reef(X, p, f);
    d = smin(d, bulbs(X, p, d, q, id), 0.22);
    d = min(d, pearls(X, q, id));
    return min(d, whale(p).d);
}
#include "lib/march.hlsli"

float hueOf(float w) { return 0.52 + w / 46.0; }
// light that falls from the waves: a net that is never still
float net(float2 p, float t) {
    float2 q = p * 0.42;
    float a = 0.0;
    [unroll] for (int i = 0; i < 3; i++) {
        q = float2(0.80 * q.x - 0.60 * q.y, 0.60 * q.x + 0.80 * q.y) + 0.35 * sin(q.yx * 1.6 + t * (0.7 + 0.2 * i) + i * 2.0);
        a += abs(sin(q.x + sin(q.y * 0.7 + t * 0.4)));
    }
    return pow(saturate(1.0 - a / 2.4), 3.0) * 6.0;
}
static const float3 SUN = normalize(float3(0.28, 0.93, 0.22));
// the water itself, far away
float3 deep(float3 d, float3 p) {
    float h = hueOf(four(p).w);
    float up = saturate(0.5 + 0.5 * d.y);
    float lit = exp(min(p.y, 0.0) * 0.028);
    float3 c = lerp(lch(0.21, 0.105, h + 0.15), lch(0.64, 0.135, h + 0.01), pow(up, 2.1) * (0.35 + 0.65 * lit));
    float3 n = lerp(lch(0.13, 0.085, h + 0.20), lch(0.27, 0.115, h + 0.12), pow(up, 2.0));
    return lerp(c * (0.45 + 0.55 * lit), n, W[1].y);
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    // the surface, from below
    float top = r.d.y > 1e-4 ? -r.o.y / r.d.y : 1e9;
    if (r.o.y > 0.0) top = 1e9;
    float far = min(min(FAR, to), top);
    float t = march(r.o, r.d, from, far, pixel() * 0.8, 280);
    bool hit = t < far;
    t = min(t, far);
    float all_ = Came + t;
    float3 p = r.o + r.d * t, c = 0, v = -r.d;
    float4 X = four(p);
    float hu = hueOf(X.w);
    // the water has the colour of the place it is in: another one in every direction
    float3 mid = r.o + r.d * min(t, 26.0);
    float3 fogc = deep(r.d, float3(mid.x, r.o.y, mid.z));
    float3 thick = float3(0.021, 0.018, 0.015);
    if (hit) {
        float3 n = normal(p, 0.004 + broad(t) * 0.8);
        float f, id; float4 q;
        float dr = reef(X, p, f), dp = pearls(X, q, id), ib;
        float4 qb; float db = bulbs(X, p, dr, qb, ib);
        Whale w = whale(p);
        float night = W[1].y, lit = exp(min(p.y, 0.0) * 0.024) * (1.0 - 0.93 * night);
        Bare = 1.0;
        float ao = open(p, n, 1.6);
        float sh = shade(p + n * 0.05, SUN, 0.15, 26.0, 0.12, 16);
        Bare = 0.0;
        float nl = saturate(dot(n, SUN));
        float caust = (0.25 + 1.0 * net(p.xz + p.y * 0.3, Now)) * sh * lit * 1.5;
        float sun = caust * nl;
        float3 a, glow = 0; float gloss = 0.35, past = rush(r.d, n, all_);
        if (w.d < dr && w.d < dp) {
            // skin like the sky at night: dark, with lights in rows that answer the voice
            float back_ = ease(-2.0, 2.4, w.q.y);
            float spots = noise(w.q * 0.55 + 3.0) + 0.5 * noise(w.q * 1.7);
            // its length lies in the fourth direction too: from head to tail it is all colours
            float wh = hu + 0.10;
            float4 sk = skin3(w.q, normalize(float3(w.q.xy, 0.2)), 62.0, broad(t));
            a = lerp(lch(0.86, 0.10, wh + 0.30), lch(0.24, 0.135, wh + 0.16), saturate(back_ + 0.35 * spots));
            a = lerp(a, lch(0.62, 0.21, wh + 0.20), ease(0.25, 0.75, sk.w) * 0.85 * back_);
            float2 g = float2(w.q.z * 1.05, atan2(w.q.x, w.q.y) * 3.2);
            float3 hh = hash32((int2)floor(g));
            float dotR = length(frac(g) - 0.5 - (hh.xy - 0.5) * 0.3);
            float row = exp(-sq((abs(atan2(w.q.x, w.q.y)) - 1.05 + 0.03 * w.q.z) / 0.20));
            float wave = 0.35 + 0.65 * sq(0.5 + 0.5 * sin(w.q.z * 0.42 - Now * 2.1)) + 1.6 * W[6].z;
            glow = lch(0.88, 0.13, wh + 0.42 + 0.1 * hh.z) * (exp(-sq(dotR / (0.07 + 0.09 * hh.z))) * step(0.45, hh.z) * 2.6 + sk.w * back_ * 0.16) * wave;
            glow += lch(0.84, 0.16, wh + 0.5) * exp(-sq(dotR / 0.14)) * row * wave * 3.6;
            glow *= saturate(1.0 - w.part * 0.35) * (1.0 + 0.8 * W[6].y);
            // when it wakes, light runs through it from its heart to its ends
            float wake = W[1].x;
            glow += lch(0.86, 0.16, wh + 0.45) * exp(-sq((abs(w.q.z - 2.0) - wake * 9.0) / 1.6)) * step(0.01, wake) * exp(-wake * 0.9) * 5.0;
            gloss = 0.8;
            // where the slice cuts through it one looks inside: light, in layers like an agate
            float cut = saturate(1.0 - abs(dot(n, float3(1, 0, 0)))) ;
            float open_ = saturate(abs(sin(W[6].x)) * 3.0);
            float rr = length(w.q.xy) + 0.02 * w.q.z;
            float3 in_ = lch(0.74, 0.17, wh + rr * 0.22 - Now * 0.05) * (0.5 + 0.5 * sin(rr * 9.0 - Now * 1.2));
            glow += in_ * open_ * pow(1.0 - cut, 2.0) * 2.2;
            glow += lch(0.8, 0.13, wh) * pow(1.0 - saturate(dot(n, v)), 3.0) * 0.5;
            // its eye, small and kind
            float3 e = float3(abs(w.q.x) - 2.55, w.q.y + 0.42, w.q.z - 8.6);
            float ed = length(e.yz);
            float lid_ = saturate((0.36 - length(e.yz * float2(1.5, 1.0))) * 24.0);
            a = lerp(a, lch(0.80, 0.12, wh + 0.45), exp(-sq((ed - 0.40) / 0.07)) * 0.8);
            a = lerp(a, lch(0.09, 0.03, 0.75), lid_);
            glow *= 1.0 - lid_;
            glow += 1.6 * saturate((0.085 - length(e.yz - float2(0.10, 0.09))) * 60.0) + 0.5 * saturate((0.04 - length(e.yz - float2(-0.07, -0.08))) * 60.0);
        } else if (dp < dr) {
            float3 nn = q.xyz;
            a = film(0.32 + 0.20 * noise(float3(q.xz * 0.9, q.y * 0.6 + Now * 0.1 + id * 9.0)) + 0.08 * q.w, saturate(dot(n, v))) * 0.6 + 0.15;
            glow = a * 0.10;
            gloss = 1.6;
        } else {
            // the colour is the place in the fourth direction; tips are pale, crevices are deep
            float tip = ease(0.9, -1.1, f);
            // brain coral: the pattern stands out as ridges
            float foot = broad(t);
            float4 sk = skin3(p, n, 13.0, foot);
            float calm = ease(2.2, 0.7, haste(r.d, n, all_, 0.0));
            sk.w = crisp(sk.w, 13.0, foot, calm);
            // many kinds grow side by side, and where two of them meet all the colours between them do
            float4 kin = silk4(float3(X.x, X.y * 1.3, X.z) * 0.085 + X.w * 0.075);
            float rose = ease(0.10, 0.26, kin.x), lime = ease(0.12, 0.28, kin.y) * (1.0 - rose), plum = ease(0.05, 0.25, kin.z) * (1.0 - rose) * (1.0 - lime);
            float hc = hu + 0.42 * rose - 0.17 * lime + 0.21 * plum;
            float plain = ease(0.0, 0.3, kin.w);
            // and close up there is the same again, smaller
            float fine_ = ease(0.022, 0.006, foot);
            if (fine_ > 0.0) { float4 s2 = skin3(p + 5.3, n, 3.3, foot); s2.w = crisp(s2.w, 3.3, foot, calm); sk += float4(s2.xyz * 0.5, (s2.w - 0.45) * 0.38) * fine_; }
            sk.w = lerp(saturate(sk.w), 0.45, max(0.65 * plain, past));
            float4 more = closer(p, n, n, r.d, all_, foot, 1.1, 0.0);
            n = lean(n, sk.xyz, 1.5 * saturate(1.2 - all_ * 0.02) * (1.0 - max(0.6 * plain, 0.9 * past)));
            n = lean(n, more.xyz, 0.8);
            gloss *= 1.0 - 0.9 * past;
            nl = saturate(dot(n, SUN));
            sun = caust * nl;
            a = lch(0.36 + 0.34 * tip + 0.16 * sk.w, 0.15 + 0.03 * tip, hc + 0.09 * (1.0 - tip) + 0.05 * sk.w + 0.03 * noise(p * 0.3) + 0.06 * more.w) * (1.0 + 0.42 * more.w);
            // clouds that pass over it, as they do over an octopus that thinks
            float cloud = sq(sq(0.5 + 0.5 * sin(dot(X, float4(0.24, 0.31, 0.27, 0.30)) + 2.6 * kin.z - Now * 1.15)));
            glow += lch(0.80, 0.17, hc + 0.16) * sk.w * cloud * 0.55 * (1.0 - 0.6 * past);
            // small mouths, open, each with a light in it
            float3 g = p * 2.6; int3 cell = (int3)floor(g); float3 h3 = hash33(cell);
            float m = length(frac(g) - 0.5 - (h3 - 0.5) * 0.5);
            float on = step(0.45, h3.x) * ease(0.15, 0.6, tip) * saturate(1.6 - all_ * 0.045);
            float puls = 0.55 + 0.45 * sin(Now * (0.6 + h3.y) + h3.z * 6.28 + dot(p, float3(0.2, 0.1, 0.15)));
            glow += lch(0.84, 0.15, hc + 0.40 + 0.08 * h3.z) * exp(-sq(m / 0.11)) * on * (0.6 + 1.2 * puls);
            // thin edges let the light through, and the ridges have a glow of their own that wanders
            float3 pin = p - n * 0.9;
            float through = saturate(reef(four(pin), pin, f) * -0.9);
            glow += a * (1.0 - through) * (0.35 + 0.25 * lit) * 0.55;
            // veins that carry it there
            float line_ = exp(-sq(f * 8.0)) * (0.5 + 0.5 * sin(dot(X, float4(0.5, 0.7, 0.4, 0.6)) - Now * 1.3));
            glow += lch(0.66, 0.17, hc + 0.18) * line_ * 0.35;
            // an anemone: a skin with light behind it, brightest where one looks along it
            float ane = ease(0.10, -0.02, db - dr);
            if (ane > 0.0) {
                float rim = 1.0 - saturate(dot(n, v)), beat = 0.5 + 0.5 * sin(Now * (0.7 + ib) + ib * 40.0);
                float hb = hc + 0.40 + 0.22 * ib;
                a = lerp(a, lch(0.72, 0.16, hb + 0.10 * rim), ane);
                glow = lerp(glow, lch(0.78, 0.17, hb) * (0.10 + 0.30 * rim * rim) + lch(0.92, 0.10, hb + 0.12) * pow(saturate(dot(n, v)), 6.0) * (0.12 + 0.35 * beat), ane);
                gloss = lerp(gloss, 1.1, ane);
            }
        }
        // by night it shines by itself
        // (and so it does further down, where the day hardly comes)
        float under = ease(-12.0, -34.0, p.y);
        glow *= 1.0 + 1.5 * night + 1.1 * under * (1.0 - night);
        float3 amb = lerp(lch(0.60, 0.12, hu + 0.14), lch(0.92, 0.08, hu), 0.5 + 0.5 * n.y) * (0.5 + 0.5 * lit) * lerp(1.0, 0.30, night) * (1.0 - 0.45 * under);
        c = a * (lch(0.97, 0.05, hu - 0.12) * sun * 1.3 + amb * (0.12 + 0.85 * ao) + 0.16 * saturate(dot(n, v)));
        float fr = pow(1.0 - saturate(dot(n, v)), 4.0);
        c += lch(0.75, 0.10, hu + 0.05) * fr * 0.45 * gloss * ao * (0.4 + 0.6 * lit);
        c += pow(saturate(dot(reflect(r.d, n), SUN)), 90.0) * gloss * 1.2 * sh * lit;
        c += glow;
        c += a * lampAt(p, n);
        c += rings(p, 0.6) * (0.15 + a);
        s.was = pointWas(w.d < dr && w.d < dp ? whaleWas(p) : p);
        s.dist = t;
    } else if (top <= FAR && top <= to + 0.01) {   // (both of them are the same surface, and a computer sees a difference)
        // the surface: straight up one sees out, further away it is a mirror
        // (it lies still where one can get out)
        float way_ = Door[0].x > 1.5 && Door[0].x < 2.5 && Door[0].w > 0.5 ? Door[0].z * ease(Door[0].y + 6.0, Door[0].y - 3.0, length(p.xz - Door[1].xz)) : 0.0;
        float3 n = -upOf(swell(p.xz, lerp(0.55, 0.09, way_), stretch(r.d, t), broad(t)));
        float m; float3 out_ = bent(r.d, n, 1.33, abs(r.o.y), m);
        // (where it is nearly a mirror already, what is outside would be squeezed into a line and flicker)
        m = lerp(m, 1.0, ease(0.46, 0.22, dot(out_, -n)) * ease(0.3, 1.3, abs(r.o.y)));
        // (it is the sky one came from)
        float3 sky = lch(0.20, 0.085, 0.74);
        [branch] if (m < 0.998 && W[1].y < 1.0) sky = lerp(paper(out_, 1.0), sky, W[1].y);
        float3 rf = reflect(r.d, n);
        c = deep(rf, p) * m * 1.3 + sky * (1.0 - m);
        s.was = pointWas(p);
        s.dist = t;
        if (to <= top + 0.01) {
            // here is the opening
            float open_ = Door[0].z * ease(Door[0].y, Door[0].y - 3.5, length(p.xz - Door[1].xz));
            c = deep(rf, p) * m * 1.3;
            s.left = (1.0 - m) * open_;
            c += sky * (1.0 - m) * (1.0 - open_);
            Onward = out_;
        }
    } else {
        c = fogc;
        s.was = skyWas(r.d);
        s.dist = to < FAR ? to : 1e4;
        if (to < FAR) { c = 0; s.left = 1; }
    }
    // ---- the water between: it takes the red first, and shafts of light stand in it
    float3 keep = exp(-thick * t);
    c = c * keep + fogc * (1.0 - keep) * (to < FAR && !hit && top > to + 0.01 ? 0.0 : 1.0);
    s.left *= keep;
    float len = min(t, 60.0), shaft = 0.0;
    [loop] for (int i = 0; i < 9; i++) {
        float k = len * (i + Dither) / 9.0;
        float3 q = r.o + r.d * k;
        if (q.y > 0.0) break;
        float2 l = q.xz - SUN.xz / SUN.y * q.y;
        shaft += net(l * 0.35, Now * 0.6) * exp(q.y * 0.045 - k * 0.030);
        // where the well lets it in it falls all the way down to whoever sleeps there
        float in_ = length(q.xz - W[7].xz - SUN.xz / SUN.y * q.y);
        if (in_ < 13.0) shaft += (0.7 + 1.1 * net(l * 0.22, Now * 0.35)) * ease(13.0, 5.0, in_) * exp(q.y * 0.012 - k * 0.018) * 1.5;
    }
    c += lch(0.86, 0.09, hueOf(four(r.o).w) - 0.03) * shaft * len / 9.0 * 0.0075 * (0.4 + pow(saturate(dot(r.d, SUN)), 2.0) * 2.0) * (1.0 - 0.7 * W[1].y);
    s.col = c;
    return s;
}
#include "lib/entry.hlsli"
