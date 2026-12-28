//! cs_player cs_5_0
//! cs_field cs_5_0
//! ps_cone ps_5_0
//! ps_world ps_5_0
// THE MEADOW THAT LOOKS BACK. White land, until somebody looks at it: colour grows where the eye rests, and spreads from there.
// Whatever grows turns its head towards whoever made it. The land is a torus: straight ahead one comes back to where one was.
//
// In its middle lies a pond of quicksilver. When enough eyes are open it clears, from the middle outwards, and is water: under it
// begins the next place.
//
// W0: 1 forget everything (first picture), 1 the memory counts, how awake the sky is, breath
// W1: the last ring of somebody's voice: middle, how far it is    W2: its strength, how open the pond is, joy of the small ones
// W8..: six who are awake, four each: (head, size of the eye) (which way it looks: quaternion) (upper lid, lower lid, petals, pupil)
//       (foot x, foot z, hue, how much of it has grown)    W32..: how high their heads are above the ground they stand on
#include "lib/seen.hlsli"
#include "lib/being.hlsli"
#include "lib/paper.hlsli"
#define SUN Sun
#define FAR 230.0
#define SIDE 160.0
#define EYES 6
static const float U = TAU / SIDE;

RWTexture2D<float4> Grown : register(u0);

// ---- the land
float land(float2 p) {
    float2 q = p * U;
    float4 a = float4(q.x + 2.0 * q.y + 0.5, 3.0 * q.x - q.y + 2.1, 2.0 * q.x + 4.0 * q.y + 4.0, 5.0 * q.x + 3.0 * q.y + 1.3);
    float h = dot(sin(a), float4(2.4, 2.0, 1.3, 0.8));
    // from the middle of the land to the nearest pond, whichever way round
    float2 c = p - SIDE * round(p / SIDE);
    float r = length(c);
    h = lerp(0.7, h, ease(20.0, 46.0, r));
    h -= 5.5 * ease(17.5, 6.0, r) + 0.7 * ease(21.0, 16.0, r);
    // a hill to begin with
    float2 b = p - float2(0, -58); b -= SIDE * round(b / SIDE);
    h = lerp(h, 6.6, exp(-dot(b, b) / 260.0));
    // it breathes
    h += W[0].w * sin(q.x * 6.0 + q.y * 4.0 + Time * 0.7) * 0.22;
    return h;
}
float2 pond(float2 p) { return p - SIDE * round(p / SIDE); }
float cleared() { return W[2].y * 26.0 - 3.0; }   // so far from its middle it is water by now
float4 grown(float2 p) { return Field.SampleLevel(Wrap, p / SIDE + 0.5, 0) * W[0].y; }
// what a voice does to them: they hop
float hop(float2 p) {
    float2 d = p - W[1].xz;
    d -= SIDE * round(d / SIDE);
    return W[2].x * exp(-sq((length(d) - W[1].w) * 0.55));
}

// ---- the small ones
#define CELL 2.0
// part: 1 stalk, 2 petal, 3 heart    edge: how far one may go without stepping over somebody next door
struct Bloom { float d; float3 q; float id; float r; int part; float edge; };
Bloom blossom(float3 p, float y, float b, float near_, float most) {
    Bloom o;
    int2 c = (int2)floor(p.xz / CELL);
    // the same ones again after a round trip
    float3 h = hash32(c - (int2)(floor(c * (CELL / SIDE)) * (SIDE / CELL)));
    float2 m = (c + 0.5 + (h.xy - 0.5) * 0.5) * CELL;
    float s = b * step(0.34, h.z) * (1.0 - ease(34.0, 50.0, near_));
    float2 edge = CELL * 0.5 - abs(p.xz - (c + 0.5) * CELL);
    o.edge = min(edge.x, edge.y) + 0.22;
    o.d = 1e9;
    o.part = 0; o.q = 0; o.id = frac(h.z * 91.7 + h.x * 13.3); o.r = 1.0;
    if (s < 0.05) return o;
    s = s * (0.7 + 0.6 * frac(h.z * 17.0));
    float tall = (0.35 + 1.25 * frac(h.x * 7.3 + h.y * 5.1)) * s, R = (0.24 + 0.22 * h.y) * s;
    // (as long as something else is nearer than it could be, it does not matter what it looks like)
    if (length(p.xz - m) - 0.29 * tall - 1.15 * R > most) return o;
    float jump = hop(m);
    float3 e = Me[0].pos.xyz;
    if (Through) e = over(e);
    float2 w = e.xz - m; w -= SIDE * round(w / SIDE);
    // (whoever comes close is not hit in the face: they duck, and look up)
    float duck = 1.0 - ease(0.6, 2.6, length(w));
    tall *= (1.0 + 0.25 * jump) * (1.0 - 0.68 * duck);
    // up they go, a little bent by the wind
    float2 lean = 0.16 * tall * sin(Time * 0.9 + m.yx * 0.35 + h.xy * 5.0);
    float3 q = float3(p.x - m.x, y, p.z - m.y);
    float k = saturate(q.y / max(tall, 0.01));
    float d = length(float3(q.xz - lean * k * k, max(q.y - tall, 0.0) + min(q.y, 0.0))) - max(0.016 * s + 0.004, near_ * pixel() * 0.55);
    if (d < o.d) { o.d = d; o.part = 1; o.q = q; }
    // the head turns to whoever is there
    float3 head = float3(m.x + lean.x, tall, m.y + lean.y);
    float3 f = normalize(float3(w.x, e.y - p.y + y - tall + 0.15, w.y));
    q = float3(p.x, y, p.z) - head;
    float far_ = length(q) - R * 1.15;
    if (far_ > 0.12) { if (far_ < o.d) { o.d = far_; o.part = 1; } return o; }
    q = mul(basis(f), q);
    float n = 5.0 + floor(h.x * 4.0), id;
    float heart = length(q - float3(0, 0, 0.02 * s)) - R * 0.30;
    float open_ = 0.35 + 1.0 * saturate(s * 1.1) + 0.12 * sin(Time * 1.1 + h.x * 9.0) + 0.3 * jump;
    float2 a = around(q.xy, n, id);
    float2 t = spin(float2(a.x - R * 0.2, q.z), -(PI * 0.5 - open_) * 0.9);
    float3 l = float3(t.x - R * 0.42, a.y, t.y - 0.35 * t.x * t.x / R);
    float leaf = (length(l.xy / float2(0.48, 0.32)) - R) * 0.32;
    float petal = smax(leaf, abs(l.z) - 0.012 * s - 0.004, 0.02 * s) * 0.8;
    if (petal < o.d) { o.d = petal; o.part = 2; o.q = float3(t.x / R, a.y / R, id); o.r = R; }
    if (heart < o.d) { o.d = heart; o.part = 3; o.q = q / R; o.r = R; }
    return o;
}
// ---- the six
int nearest(float3 p, out float near_) {
    int k = 0; near_ = 1e9;
    [loop] for (int i = 0; i < EYES; i++) {
        float3 d = p - W[8 + i * 4].xyz; d.xz -= SIDE * round(d.xz / SIDE);
        float l = dot(d, d);
        if (l < near_) { near_ = l; k = i; }
    }
    near_ = sqrt(near_);
    return k;
}
struct Big { float d; int part; float3 q; int who; };   // part: 1 stalk, 2 petals, 3 lids, 4 eye
Big big(float3 p, float g) {
    Big o;
    o.d = 1e9; o.part = 0; o.q = 0;
    float n;
    int k = nearest(p, n);
    o.who = k;
    float4 H = W[8 + k * 4], L = W[10 + k * 4], F = W[11 + k * 4];
    if (F.w < 0.02) return o;
    float R = H.w;
    float3 q = p - H.xyz; q.xz -= SIDE * round(q.xz / SIDE);
    float3 foot = float3(F.x - H.x, 0, F.y - H.z); foot.xz -= SIDE * round(foot.xz / SIDE);
    // its stalk: from the foot up to the back of the head, in one bow
    float y = p.y - g, up = W[32 + k].x + 0.6;
    float k1 = saturate(1.0 - y / up);
    float2 c = lerp(0.0, foot.xz, sq(k1)) + sin(k1 * 3.1416) * foot.zx * float2(0.25, -0.25);
    float st = (length(q.xz - c) - (0.20 + 0.42 * k1 * k1) * (R / 2.2)) * 0.82;
    st = max(st, q.y);
    if (st < o.d) { o.d = st; o.part = 1; o.q = float3(q.x - c.x, y, q.z - c.y); }
    float ball = n - R;
    if (ball > R * 1.9 && !Body) { o.d = min(o.d, ball - R * 1.45); return o; }   // (the longest petals end 1.36 R from it)
    q = qinv(W[9 + k * 4], q);
    // two wreaths of petals behind it
    float id, a_ = L.z;
    [unroll] for (int i = 0; i < 2; i++) {
        float2 e = around(spin(q.xy, (i ? 0.24 : 0.0) + 0.10 * sin(Time * 0.31 + k + i)), i ? 11.0 : 13.0, id);
        float2 t = spin(float2(e.x - R * 0.72, q.z + R * (0.30 + 0.16 * i)), -(0.62 - 0.95 * a_ - 0.22 * i + 0.07 * sin(Time * 0.8 + id * 2.4 + k)));
        float lng = R * (1.05 + 0.25 * i) * (0.45 + 0.55 * a_);
        float bow = 0.16 * t.x * t.x / R;
        float2 s = float2(t.x - lng * 0.52, e.y);
        float leaf = (length(s / float2(0.56, 0.21 + 0.05 * i)) - lng) * 0.22;
        // a groove along the middle, and the rim curls
        float th = R * (0.030 + 0.030 * exp(-sq(e.y / (R * 0.05))));
        float d = smax(leaf, abs(t.y - bow + 0.35 * e.y * e.y / R) - th, R * 0.05) * 0.72;
        if (d < o.d) { o.d = d; o.part = 2; o.q = float3(t.x / lng, e.y / R, id + i * 20.0); }
    }
    // the eye itself, and its lids: a bowl from above and one from below
    float eye_ = ball;
    float up_ = q.y - q.z * tan(clamp(L.x, -1.35, 1.35)), lo = -q.y + q.z * tan(clamp(L.y, -1.35, 1.35));
    float lid = min(max(-up_, -q.z * 0.2), max(-lo, -q.z * 0.2));
    lid = min(-up_ * cos(L.x), -lo * cos(L.y));
    float shell = abs(n - R * 1.045) - R * 0.035;
    float lids = smax(shell, lid, R * 0.06);
    if (lids < o.d) { o.d = lids; o.part = 3; o.q = q / R; }
    if (eye_ < o.d) { o.d = eye_; o.part = 4; o.q = q / R; }
    return o;
}
// ---- buds all over the ground: eggs that come up out of it, up to the middle, side by side. y: height above the ground, b: how far up
// (as a height they would be wrong: at their foot they are upright, and rays would step right through)
float buds(float2 p, float y, float b, out float2 cell, out float r2) {
    const float S = 0.42;
    float2 k = float2(1.0, 1.7320508) * S, a = p - k * floor(p / k + 0.5), c = p + k * 0.5 - k * floor((p + k * 0.5) / k + 0.5);
    bool f = dot(a, a) < dot(c, c);
    float2 q = f ? a : c;
    cell = round((p - q) / S * 2.0);
    r2 = dot(q, q) / (S * S);
    float3 r = S * float3(0.5, 0.05 + b * 0.48 * (0.73 + 0.27 * hash21((int2)cell)), 0.5), e = float3(q.x, y + S * 0.2 * (1.0 - b), q.y) / r;
    float l = length(e);
    return l * (l - 1.0) / max(length(e / r), 1e-3);
}
static float Real = 0.0;
#define REAL(r) Real
float map(float3 p) {
    float g = land(p.xz), y = p.y - g;
    float d = y * 0.86, edge = 1e9, near_ = length(p - (Through ? over(Me[0].pos.xyz) : Me[0].pos.xyz));
    // (flowers stand in nobody's way)
    if (Body) {
        // and one can stand on quicksilver
        float r = length(pond(p.xz)), h = cleared() - 2.5;
        if (r < 19.0) d = min(d, r < h ? length(float2(h - r, max(p.y, 0.0))) : p.y);
    } else if (y < 2.4) {
        float b = grown(p.xz).x;
        if (y < 0.4 && b > 0.01 && near_ < 40.0) {
            float2 c; float r2;
            d = min(d, buds(p.xz, y, ease(0.1, 0.8, b), c, r2) * 0.82);
        }
        if (b > 0.03 && near_ < 50.0) {
            Bloom f = blossom(p, y, ease(0.25, 1.0, b), near_, d);
            d = min(d, f.d * 0.9); edge = f.edge * 0.9;
        }
    } else edge = max(y - 2.1, near_ - 49.7);   // (small ones may stand below here, but only close by. Far away this layer would be thinner than a pixel, and seen)
    Real = min(d, big(p, g).d);
    return min(Real, edge);
}
#include "lib/march.hlsli"

float3 sky(float3 d) { return paper(d, W[0].z); }
float regions(float2 p) {
    float2 q = p * U;
    return 0.93 + 0.17 * sin(q.x * 2.0 + 1.0) + 0.15 * sin(q.y * 3.0 - q.x) + 0.05 * sin(q.x * 7.0 + q.y * 5.0);
}
// an eye that is glad
float3 iris(float3 n, float pupil, float h, out float gloss) {
    float th = acos(clamp(n.z, -1.0, 1.0)), a = atan2(n.y, n.x);
    float3 c = lerp(lch(0.95, 0.018, 0.10), lch(0.84, 0.05, 0.0), ease(0.8, 1.5, th));
    float edge = 0.68, in_ = saturate((edge - th) * 40.0);
    float x = saturate((th - pupil) / (edge - pupil));
    float fib = noise(float3(cos(a) * 5.0, sin(a) * 5.0, x * 0.9 + Now * 0.05)) + 0.5 * noise(float3(cos(a) * 13.0, sin(a) * 13.0, x * 1.4));
    float rings_ = 0.5 + 0.5 * sin(x * 17.0 - Now * 1.1 + 2.0 * fib + 3.0 * cos(a * 7.0 + sin(Now * 0.2) * 3.0));
    float3 ir = lch(0.60 + 0.20 * rings_ + 0.10 * fib, 0.19, h + 0.24 * x + 0.05 * fib);
    ir = lerp(ir, lch(0.90, 0.13, h + 0.42), exp(-sq((x - 0.10) / 0.12)) * 0.75);
    ir *= 1.0 - 0.72 * ease(0.80, 1.0, x);
    ir = lerp(lch(0.09, 0.05, h + 0.6), ir, saturate((th - pupil) * 36.0));
    gloss = 1.0;
    return lerp(c, ir, in_);
}
// how the pond leans: long slow waves, the rings of every voice, and the steps of whoever walks on it
void ring(inout Water w, float2 d, float l, float s, float c, float steps, float speed, float fade, float much) {
    float2 u = d / l;
    w.steep -= u * s * much;
    w.bend -= float3(u.x * u.x, u.x * u.y, u.y * u.y) * (c * steps - s * fade) * much;
    w.rush += u * c * speed * much;
}
Water waves(float2 p, float strong, float calm, float2 foot, float wide) {
    Water w = swell(p, strong, foot, wide);
    float s, c;
    [loop] for (int i = 0; i < 8; i++) {
        if (Pulse[i].w < 0.0) break;
        float2 d = p - Pulse[i].xz;
        float l = length(d) + 1e-3, x = (l - PulseL[i].w) / 1.1;
        if (abs(x) > 2.8) continue;
        float e = exp(-x * x);
        ring(w, d, l, x * e, (1.0 - 2.0 * x * x) * e, 1.0 / 1.1, PulseC[i].z / 1.1, 0.0, PulseC[i].x * 0.42 * calm);
    }
    float2 d = p - eyeAt().xz;
    float l = length(d) + 1e-3, go = min(length(Me[0].vel.xz), 6.0) / 6.0;
    sincos(l * 4.6 - Now * 8.0, s, c);
    ring(w, d, l, s, c, 4.6, 8.0, 0.62, exp(-l * 0.62) * (0.02 + 0.13 * go) * exp(-max(eyeAt().y - 1.9, 0.0)) * calm);
    d = p - Guide[0].xz; l = length(d) + 1e-3;
    sincos(l * 6.0 - Now * 9.0, s, c);
    ring(w, d, l, s, c, 6.0, 9.0, 0.8, exp(-l * 0.8) * 0.07 * exp(-abs(Guide[0].y) * 0.5) * Guide[1].w * calm);
    return w;
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    float far = min(FAR, to), gone = 0.0, mirror = 1.0, shore = 1.0;
    float2 rim = 0;
    float3 under = 0, d0 = r.d, spot = 0;
    Water sea = (Water)0;
    float top = r.d.y < -1e-5 && r.o.y > 0.0 ? -r.o.y / r.d.y : 1e9;
    if (top < far + 0.01) {
        float2 c = pond((r.o + r.d * top).xz);
        if (dot(c, c) > 400.0) top = 1e9;
    } else top = 1e9;
    float t = march(r.o, r.d, from, min(far, top), pixel() * 0.75, 300);
    bool wet = top < 1e8 && t >= min(far, top);
    if (wet) {
        // ---- the pond, and on from there with what one sees in it
        spot = r.o + r.d * top;
        float rr = length(pond(spot.xz)), edge = cleared(), clear = ease(edge, edge - 5.0, rr), calm = 1.0 / (1.0 + top * top * 0.0012);
        sea = waves(spot.xz, lerp(0.10, 0.32, clear), calm, stretch(r.d, top), broad(top));
        float3 n = upOf(sea);
        float m, deep = max(-land(spot.xz), 0.0);
        float3 on = bent(r.d, n, 1.0 / 1.33, abs(r.o.y), m);
        // (straight down it mirrors next to nothing. No ray goes there for that)
        mirror = lerp(0.97, m * ease(0.02, 0.07, m), clear);
        float open_ = to <= top + 0.01 ? clear * ease(0.05, 1.3, deep) * Door[0].z : 0.0;
        float3 ground = lerp(lch(0.42, 0.12, 0.55), lch(0.86, 0.075, 0.47), exp(-deep * 1.1));
        under = (1.0 - mirror) * (1.0 - open_) * ground;
        s.left = (1.0 - mirror) * open_;
        Onward = on;
        // where it is just clearing it has all colours at once
        float front = exp(-sq((rr - edge + 2.0) / 1.5)) * (W[2].y > 0.01 && W[2].y < 0.999);
        under += film(0.30 + 0.12 * rr + 0.10 * noise(float3(spot.xz * 0.5, Now * 0.3)), 0.9) * front * 0.5;
        under += rings(spot, 0.5) * 0.30;
        gone = top;
        // (what is mirrored moves in its own way, but the edge of the water moves with the ground)
        shore = ease(0.03, 0.40, deep); rim = pointWas(spot);
        r.o = spot + float3(0, 0.01, 0);
        r.d = reflect(r.d, n);
        r.d = normalize(float3(r.d.x, max(r.d.y, 0.008), r.d.z));
        t = far = FAR;
        Came += top * Apart;
        [branch] if (mirror > 0.002) t = march(r.o, r.d, 0.05, far, pixel() * 0.8, 160);
        if (!Through && mirror > 0.002) {
            // two lights look back out of it
            float3 l = beingAlong(r.o, r.d, t, Guide[0].xyz, Guide[0].w, Guide[1].x, Guide[1].y, Guide[1].z, 1.0, float3(0, 1, 0)) * Guide[1].w;
            l += beingAlong(r.o, r.d, t, Me[0].pos.xyz, 0.62, 0.60, 0.2 + 0.6 * Still, PulseC[0].x * (Pulse[0].w >= 0.0) * exp(-max(Pulse[0].w, 0.0) * 3.0), 2.0, float3(0, 1, 0)) * 0.8;
            under += l * mirror;
        }
        s.dist = top;
    }
    float3 air = lerp(lch(0.82, 0.10, 0.06), lch(0.76, 0.11, 0.66), 0.5 + 0.5 * r.d.x);
    if (t >= far) {
        s.was = !wet ? skyWas(d0) : Through ? rim : lerp(rim, pointWas(ranFrom(spot, float4(r.d, 0), sea)), shore);
        if (!wet && to < FAR) { s.dist = min(t, to); s.col = 0; s.left = 1; return s; }
        if (!wet) s.dist = 1e4;
        s.col = under;
        [branch] if (mirror > 0.002) s.col += sky(r.d) * mirror;
        return s;
    }
    float3 p = r.o + r.d * t;
    float g = land(p.xz), y = p.y - g;
    float3 n = normal(p, 0.004 + broad(t) * 0.9);
    float3 v = -r.d;
    float b = grown(p.xz).x, nearMe = length(p - eyeAt());
    float3 a = 0; float gloss = 0.25, thin = 0.0, glow = 0.0;
    Big w = big(p, g);
    Bloom f; f.d = 1e9; f.part = 0;
    if (y < 2.4 && b > 0.03 && nearMe < 50.0) f = blossom(p, y, ease(0.25, 1.0, b), nearMe, 1e9);
    float reg = regions(p.xz);
    float3 pearl = lerp(lch(0.93, 0.012, 0.1), film(0.40 + 0.10 * noise(p * 0.21) + 0.05 * n.y, saturate(dot(n, v))), 0.06 + 0.22 * pow(1.0 - saturate(dot(n, v)), 2.5));
    float bigD = w.d, smallD = f.part > 0 ? f.d * 0.9 : 1e9, groundD = y * 0.6 - 0.12;
    // (so near to it the ray stopped)
    float by = 0.02 + broad(t) * 1.6;
    if (bigD < 0.01 + by && bigD < smallD) {
        float4 F = W[11 + w.who * 4], L = W[10 + w.who * 4];
        if (w.part == 1) {
            float s1 = 0.5 + 0.5 * sin(w.q.y * 3.0 - Now * 1.4);
            a = lerp(lch(0.90, 0.04, 0.40), lch(0.74, 0.14, F.z + 0.42 + 0.1 * s1), ease(0.0, 1.0, F.w) * (0.35 + 0.4 * s1));
        } else if (w.part == 2) {
            float x = saturate(w.q.x);
            a = lch(0.94 - 0.24 * (1.0 - x) - 0.03 * (w.q.z > 9.0), 0.055 + 0.13 * (1.0 - x) * F.w, F.z + 0.16 * x + (w.q.z > 9.0 ? 0.10 : 0.0));
            a *= 0.90 + 0.14 * sin(w.q.y * 60.0 + x * 7.0) * (1.0 - x);
            thin = 0.9;
        } else if (w.part == 3) {
            a = lch(0.88, 0.075, F.z + 0.04 + 0.05 * w.q.y);
            // lashes would be too much; a warm rim is enough
            thin = 0.3; gloss = 0.4;
        } else {
            float3 e = normalize(w.q);
            a = iris(e, L.w, F.z + 0.5, gloss);
            // what makes an eye look alive: two windows it reflects, always in the same place
            glow = saturate((dot(e, normalize(float3(-0.30, 0.36, 0.88))) - 0.978) * 90.0) + 0.55 * saturate((dot(e, normalize(float3(0.27, -0.24, 0.93))) - 0.9935) * 260.0);
            a = lerp(a, 1.0, saturate(glow));
            gloss = 1.2;
        }
    } else if (f.part > 0 && smallD < by) {
        float h = reg + 0.30 * (f.id - 0.5);
        if (f.part == 1) { a = lch(0.80, 0.12, 0.36 + 0.10 * f.id); thin = 0.5; }
        else if (f.part == 2) { a = lch(0.90 - 0.22 * exp(-f.q.x * 3.0), 0.09 + 0.10 * exp(-f.q.x * 1.6), h + 0.13 * f.q.x); thin = 1.0; }
        else {
            float3 e = normalize(f.q);
            a = lerp(lch(0.86, 0.14, h + 0.45), lch(0.12, 0.05, h + 0.6), saturate((e.z - 0.74) * 14.0));
            glow = saturate((dot(e, normalize(float3(-0.34, 0.42, 0.84))) - 0.972) * 60.0);
            a = lerp(a, 1.0, glow);
            gloss = 1.0;
        }
    } else {
        float2 c; float r2;
        float bl = ease(0.05, 0.75, b);
        buds(p.xz, y, bl, c, r2);
        float wave = sin(dot(c, float2(0.23, 0.17)) + 2.0 * noise(float3(p.xz * 0.06, Now * 0.05)) - Now * 0.9);
        float far_ = ease(18.0, 60.0, nearMe);
        float3 bud = lch(0.80 + 0.07 * wave, 0.125, reg + 0.09 * wave + 0.10 * (hash21((int2)c) - 0.5) * (1.0 - far_));
        bud = lerp(bud, lch(0.95, 0.05, reg + 0.3), exp(-r2 * 28.0) * (1.0 - far_) * 0.8);
        a = lerp(pearl, bud, bl * (0.55 + 0.45 * lerp(saturate(1.3 - r2 * 4.0), 0.9, far_)));
        // where the colour is just arriving
        float front = exp(-sq((b - 0.13) / 0.07)) * step(0.01, b);
        a = lerp(a, film(0.3 + 0.5 * b + 0.1 * noise(p * 1.7), 0.9), front * 0.6);
        glow = front * 0.35;
        thin = 0.25 * bl;
        gloss = lerp(0.55, 0.25, bl);
    }
    // ---- light: the sun, the sky, and what comes back from the ground
    float ao = open(p, n, 0.9 + 0.02 * t);
    float sh = shade(p + n * (0.02 + 0.002 * t), SUN, 0.05, 46.0, 0.10, 26);
    float nl = dot(n, SUN);
    float3 sun = lch(0.97, 0.055, 0.17) * 1.02, sk = lerp(lch(0.66, 0.13, 0.96), lch(0.70, 0.12, 0.75), 0.5 + 0.5 * n.y);
    float wrap = lerp(saturate(nl), saturate(nl * 0.6 + 0.4), 0.35 + 0.65 * thin);
    float3 c = a * (sun * wrap * lerp(sh, 1.0, 0.10) + sk * (0.12 + 0.52 * ao));
    // light that comes through from behind makes everything thin glow in its own colour
    c += a * a * sun * thin * saturate(-nl * 0.8 + 0.2) * (0.3 + 0.7 * sh) * 0.9;
    c *= 1.0 + 0.12 * thin;
    float3 rf = reflect(r.d, n);
    float fr = 0.04 + 0.96 * pow(1.0 - saturate(dot(n, v)), 5.0);
    c += sky(normalize(float3(rf.x, abs(rf.y) + 0.02, rf.z))) * fr * gloss * 0.45 * ao;
    c += lch(0.98, 0.02, 0.15) * pow(saturate(dot(rf, SUN)), 260.0) * gloss * 5.0 * sh;
    c += a * glow;
    c += rings(p, 0.5) * 0.85;
    // the air
    float fog = 1.0 - exp(-sq((t + gone) / 150.0) * 1.6);
    s.col = lerp(c, lerp(air, sky(normalize(float3(r.d.x, max(r.d.y, 0.02), r.d.z))), 0.5), fog) * mirror + under;
    if (!wet) s.dist = t;
    s.was = !wet ? pointWas(p) : Through ? rim : lerp(rim, pointWas(ranFrom(spot, float4(p, 1), sea)), shore);
    return s;
}
#include "lib/entry.hlsli"

// ---- what the land remembers: where somebody looked. x: how much, y: how long ago it began
[numthreads(8, 8, 1)]
void cs_field(uint3 id : SV_DispatchThreadID) {
    int2 q = id.xy;
    if (W[0].x > 0.5) { Grown[q] = 0; return; }
    const int N = 511;
    float4 c = Field[q], l = Field[(q + int2(-1, 0)) & N], r = Field[(q + int2(1, 0)) & N], u = Field[(q + int2(0, -1)) & N], d = Field[(q + int2(0, 1)) & N];
    float2 p = ((float2)q + 0.5) / 512.0 * SIDE - SIDE * 0.5;
    // it spreads on its own, faster in some directions than in others: no edge is ever a circle
    float most = max(max(l.x, r.x), max(u.x, d.x)), rough = 0.5 + 0.5 * noise(float3(p * 0.5, 3.0)) + 0.35 * noise(float3(p * 1.7, 9.0));
    float b = c.x;
    b += Dt * saturate(most - b) * (most > 0.12) * (0.25 + 2.2 * saturate(rough)) * saturate(1.15 - c.y * 0.05);
    // where the eye rests
    float3 g = Me[0].gaze.xyz;
    float far = Me[0].gaze.w;
    float2 e = p - g.xz; e -= SIDE * round(e / SIDE);
    float wide = 1.6 + 0.075 * min(far, 90.0);
    if (far < FAR * 0.95) b += Dt * 1.5 * exp(-dot(e, e) / (wide * wide)) * (0.4 + rough);
    // and where one walks
    e = p - Me[0].pos.xz; e -= SIDE * round(e / SIDE);
    b += Dt * 1.6 * exp(-dot(e, e) / 2.2);
    // and where somebody sings
    b += Dt * hop(p) * 0.8;
    Grown[q] = float4(saturate(b), b > 0.1 ? c.y + Dt : 0.0, 0, 0);
}
