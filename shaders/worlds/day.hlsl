//! cs_player cs_5_0
//! ps_cone ps_5_0
//! ps_world ps_5_0
// THE LONG DAY. A plain on which things move: a ball bounces, three others are juggled, somebody strides along. Six metres to one
// side are as far as one second is long, and the wheel turns one direction into the other. Then nothing moves any more, because all
// of it is there at once: every leap of the ball is an arch, the juggler has made a braid, and tonight is a place one can walk to.
//
// Me.ext[0]: where one stands: s on the ground, X, the time (in metres), the angle between the two
// W0: the same for whoever comes in or looks in    W1: angle, how fast time passes, how far the tune has got, brightness
// W2: the moon: middle, radius
#include "lib/seen.hlsli"
#define FAR 420.0
#define SEC 6.0                 // metres in a second
#define DAY 360.0               // metres in a day
#define EVERY 48.0              // after so many metres all of them come again
#define BEAT 9.6                // from one leap of the ball to the next

#define PREPARE
static float4 Pv = 0;
static float2 Cs = float2(1, 0);
static bool Once = false;
void prepare(Player m) {
    Pv = Through ? W[0] : m.ext[0];
    sincos(Pv.w, Cs.y, Cs.x);
}
#define AFTER
void after(inout Player m, float3 from, bool fresh) {
    if (fresh) m.ext[0] = float4(W[0].xyz, W[1].x);
    if (!Once) m.ext[1] = m.ext[0];
    float2 c;
    sincos(W[1].x, c.y, c.x);
    float ds = m.pos.x - m.ext[0].x, X = m.ext[0].y + ds * c.x, T = m.ext[0].z + ds * c.y;
    if (Once) {
        // time passes, but only as far as it is not a place
        T += SEC * Dt * c.x * W[1].y;
        X += (round(X / EVERY) * EVERY - X) * (1.0 - exp(-Dt * 2.2 * c.y * c.y));
    }
    Once = true;
    m.ext[0] = float4(m.pos.x, X, T, W[1].x);
}
float2 when(float s) { return Pv.yz + (s - Pv.x) * Cs; }     // X and time
// something that moves with v metres a second is a slope in time
float lazy(float v) { return 1.0 / sqrt(1.0 + sq(v / SEC * Cs.y)); }

float land(float X, float z) {
    float a = abs(z), h = 1.3 * sin(X * 0.021 + 1.0) * sin(z * 0.034) + 0.7 * sin(z * 0.071 + X * 0.017 + 2.0);
    h *= ease(5.0, 40.0, a);
    float ridge = 1.0 - abs(sin(X * 0.011 + z * 0.006 + 1.3 * sin(X * 0.0043)));
    float far_ = ease(95.0, 230.0, a);
    return h + far_ * (34.0 * ridge * ridge + 16.0 * sin(X * 0.024 + z * 0.02) + 22.0);
}
static const float HIGH[8] = { 3.4, 4.9, 6.4, 4.1, 7.9, 6.4, 4.9, 9.2 };
float tune(int k) { return HIGH[(uint)k % 8u]; }
struct Thing { float d; int what; float3 q; float id; };
void nearer(inout Thing o, float d, int what, float3 q, float id) { if (d < o.d) { o.d = d; o.what = what; o.q = q; o.id = id; } }
// The path of each of them through time: how high, how far to the side, and by how much it is turned
float3 path(int what, float id, float h, float T) {
    if (what == 1) {                                            // a ball bounces a tune
        float b = T / BEAT + floor(h * 8.0), k = floor(b), u = b - k;
        return float3(1.0 + tune((int)k) * 4.0 * u * (1.0 - u), 14.0, 0.0);
    }
    if (what == 2) {                                            // three are juggled
        float a = TAU * (T / 14.4 + id / 3.0 + h), s, c;
        sincos(a, s, c);
        return float3(4.0 + 2.7 * s * c, -13.0 + 2.7 * s, 0.0);
    }
    if (what == 6) return float3(16.0, 58.0, TAU * T / 57.6 + h);                       // a pinwheel
    if (what == 7) return float3(23.0, -40.0, 0.56 * sin(TAU * (T / 38.4 + h)));        // a pendulum
    if (what == 8) return float3(25.0 + 1.4 * sin(TAU * T / 13.8 + h * 9.0), (frac(T / 460.0 + h) - 0.5) * 300.0, 0.0);
    // somebody made of single pieces strides along, and never gets anywhere
    float a = TAU * T / 13.2 + h * 5.0, s, c;
    if (what == 4) return float3(7.4 + 0.34 * abs(cos(a)), 29.0, 0.0);
    if (what == 10) return float3(10.75 + 0.34 * abs(cos(a)) + 0.10 * sin(a * 2.0 - 0.8), 29.0, 0.0);
    sincos(a + PI * id, s, c);
    // a foot: forwards through the air, back along the ground. A hand swings the other way, and now and then one of them waves
    if (what == 3) return float3(0.62 + 1.9 * sq(max(s, 0.0)), 29.0 + 2.5 * c, 0.0);
    float up = ease(0.2, 1.0, sin(a * 0.25 + h)) * id;
    return float3(lerp(5.0 + 0.9 * c * c, 11.2 + 0.8 * sin(a * 2.0 + PI * id), up), 29.0 - lerp(2.6 * c, 2.7 + 0.9 * s, up), 0.0);
}
// Only what is nearer than `most`. (Each of them says how far away the box is that it moves in: the slowest it can be there is `lazy`
// of its greatest speed. Asked for every step of every ray, that is what keeps this place quick.) How far something is at this very
// moment, times `lazy` of the greatest speed it has within that distance, is never more than how far it is to its track
Thing things(float3 p, float most) {
    Thing o;
    float2 w = when(p.x);
    float T = w.y, i = round(w.x / EVERY), x = w.x - i * EVERY;
    // the next group on either side: never nearer than that
    float edge = Body ? 1e3 : (EVERY * 0.5 - abs(x)) / max(Cs.x, 0.05) + 1.0;
    o.d = min(most, edge); o.what = 0; o.q = 0; o.id = 0;
    float slow = lazy(23.0);
    if ((p.y - 31.5) * slow >= o.d) return o;                   // above all of them
    float h = hash11((int)i + 77);
    float3 a, q;
    if (max(abs(p.z - 14.0) - 1.05, p.y - 11.3) * slow < o.d) {
        a = path(1, 0, h, T);
        float b = T / BEAT + floor(h * 8.0), k = floor(b), u = b - k;
        q = float3(x, p.yz - a.xy);
        // (down there it becomes steeper and steeper, and where it hits the ground it leaps up again, maybe much higher)
        float f = length(q) - 1.0, e = min(u, 1.0 - u), v = tune((int)k);
        float reach = max(f, 0.0) * lazy(4.0 * v * (1.0 - 2.0 * u) / (BEAT / SEC)) * Cs.y / BEAT;
        float steep = v * min(abs(1.0 - 2.0 * u) + 2.0 * reach, 1.0);
        if (reach > e) steep = max(steep, reach > 1.0 - e ? 9.2 : tune((int)k + (u < 0.5 ? -1 : 1)));
        nearer(o, f * lazy(4.0 * steep / (BEAT / SEC)), 1, q, k);
    }
    if (max(abs(p.z + 13.0) - 3.4, abs(p.y - 4.0) - 2.1) * lazy(10.0) < o.d) {
        [unroll] for (int j = 0; j < 3; j++) {
            q = float3(x, p.yz - path(2, j, h, T).xy);
            nearer(o, (length(q) - 0.62) * lazy(10.0), 2, q, j);
        }
    }
    if (max(abs(p.z - 29.0) - 4.7, p.y - 13.2) * lazy(11.2) < o.d) {
        [unroll] for (int j = 0; j < 2; j++) {
            q = float3(x - 0.3 * (j * 2 - 1), p.yz - path(3, j, h, T).xy);
            nearer(o, (length(float3(q.xy, max(abs(q.z) - 0.55, 0.0))) - 0.60) * lazy(7.8), 3, q, j);
            q = float3(x + 0.3 * (j * 2 - 1), p.yz - path(9, j, h, T).xy);
            nearer(o, (length(q) - 0.52) * lazy(j ? 11.2 : 7.5), 9, q, j);
        }
        q = float3(x, p.yz - path(4, 0, h, T).xy);
        nearer(o, (length(float3(q.x, max(abs(q.y) - 0.75, 0.0), q.z)) - 1.0) * lazy(2.2), 4, q, 0);
        q = float3(x, p.yz - path(10, 0, h, T).xy);
        nearer(o, (length(q * float3(1.0, 0.80, 1.0)) - 1.02) * lazy(2.6), 10, q, 0);
    }
    if (max(abs(p.z - 58.0) - 13.5, abs(p.y - 16.0) - 13.5) * lazy(8.52) < o.d) {
        a = path(6, 0, h, T);
        float2 e = spin(p.zy - a.yx, a.z);
        // (a leaf does not lie in the middle of its sixth: what counts is whose edge is nearer)
        float R = length(e), id = floor((atan2(e.y, e.x) - 0.0425 - 0.0875 / max(R, 1.0)) / (TAU / 6.0) + 0.5);
        e = spin(e, -id * TAU / 6.0);
        float wide = 0.35 + 0.17 * e.x;
        q = float3(max(abs(e.x - 6.25) - 5.75, 0.0), max(abs(e.y - 0.25 * wide) - wide, 0.0), max(abs(x) - 0.12, 0.0));
        float f = length(q) - 0.10;
        nearer(o, f * 0.97 * lazy(0.655 * min(R + max(f, 0.0), 13.0)), 6, float3(e, x), id);
        nearer(o, length(float3(e, x)) - 1.2, 5, float3(e, x), 1);
    }
    if (max(abs(p.z + 40.0) - 11.5, abs(p.y - 13.5) - 11.5) * lazy(10.0) < o.d) {
        a = path(7, 0, h, T);
        float2 e = spin(p.zy - a.yx, -a.z);
        float t = saturate(-e.y / 18.0);
        float f = length(float2(length(float2(e.x, e.y + 18.0 * t)), x)) - 0.07;
        nearer(o, f * lazy(10.0 * saturate(t + f / 18.0)), 7, float3(e, x), t);
        nearer(o, (length(float3(e.x, e.y + 18.0, x)) - 1.7) * lazy(10.0), 5, float3(e.x, e.y + 18.0, x), 2);
    }
    if ((abs(p.y - 25.0) - 6.5) * lazy(9.0) < o.d) {
        a = path(8, 0, h, T);
        if ((abs(p.z - a.y) - 7.0) * lazy(9.0) < o.d) {
            // a bird that crosses the plain
            float beat = (a.x - 25.0) / 1.4, z = p.z - a.y, f = abs(z), y = p.y - a.x - f * (0.10 - 0.42 * beat) + 0.028 * f * f;
            float chord = lerp(1.9, 0.25, saturate(f / 6.5));
            float d = length(float3(max(f - 6.4, 0.0), y, max(abs(x + 0.10 * f) - chord, 0.0))) - 0.13;
            // (its wings are not level)
            nearer(o, d * 0.83 * lazy(9.0), 8, float3(z, y, x), beat);
        }
    }
    return o;
}
// Where a point of such a thing was in the last picture. (Whoever turns time into a place has all of them slide along the ground. What stays the
// same is where in the thing a point is, and once that is no more than a line, at what time)
float3 before(float3 p, Thing o) {
    int w = o.what == 5 ? (o.id < 1.5 ? 6 : 7) : o.what;
    float2 t = when(p.x), cs;
    float h = hash11((int)round(t.x / EVERY) + 77), id = o.what == 5 ? 0.0 : o.id;
    float4 pv = Through ? W[3] : Me[0].ext[1];
    sincos(pv.w, cs.y, cs.x);
    float s = pv.x + (Cs.x > Cs.y ? (t.x - pv.y) / max(cs.x, 0.3) : (t.y - pv.z) / max(cs.y, 0.3));
    float3 a = path(w, id, h, t.y), b = path(w, id, h, pv.z + (s - pv.x) * cs.y);
    float2 q = p.zy - a.yx;
    q = spin(q, w == 7 ? b.z - a.z : a.z - b.z);
    return float3(s, q.y + b.x, q.x + b.y);
}
float map(float3 p) {
    float X = when(p.x).x;
    float d = (p.y - land(X, p.z)) * 0.86;
    return things(p, d).d;
}
#include "lib/march.hlsli"

// ---- what hour it is there, and what that does to the light
struct Hour { float up; float3 to; float day, dusk, night, dawn; };
Hour hour(float T) {
    Hour h;
    float a = T / DAY * TAU, s, c;
    sincos(a, s, c);
    h.up = s;
    h.to = float3(0, s, c);
    h.day = ease(-0.06, 0.42, s);
    h.night = ease(0.04, -0.30, s);
    float low = exp(-sq(s / 0.26));
    h.dawn = low * ease(-0.3, 0.3, c);
    h.dusk = low - h.dawn;
    return h;
}
float3 air(Hour h, float up) {
    float v = pow(saturate(up), 0.55);
    float3 day = mixlab(lch(0.90, 0.070, 0.27), lch(0.63, 0.115, 0.60), v), night = mixlab(lch(0.33, 0.095, 0.70), lch(0.15, 0.075, 0.75), v);
    float3 dawn = mixlab(lch(0.87, 0.105, 0.05), lch(0.66, 0.115, 0.82), v), dusk = mixlab(lch(0.76, 0.175, 0.13), lch(0.45, 0.145, 0.86), v);
    float3 c = lerp(night, day, h.day);
    c = lerp(c, dawn, h.dawn * 0.92);
    return lerp(c, dusk, h.dusk * 0.92);
}
float3 sunlight(Hour h) { return lerp(lch(0.90, 0.15, 0.13), lch(0.985, 0.045, 0.24), ease(0.05, 0.6, h.up)) * ease(-0.05, 0.14, h.up); }
static float Stars = 0.0;    // how much of what one sees up there are stars
// Where a star was in the last picture: they go round, and their ways turn when time is turned into a place
float3 wheeled(float3 o, float3 d) {
    float4 pv = Through ? W[3] : Me[0].ext[1];
    float yz = max(length(d.yz), 0.03), s = o.x + d.x * 430.0 / yz, was = s + (Through ? 0.0 : Me[0].was.x - o.x);
    return float3(d.x, spin(d.yz, (Pv.z + (s - Pv.x) * Cs.y - pv.z - (was - pv.x) * sin(pv.w)) / DAY * TAU));
}
float3 heaven(float3 o, float3 d) {
    // the sky is a pipe around the axis of time: straight ahead in time lies tomorrow
    const float R = 430.0;
    float yz = max(length(d.yz), 0.03), t = R / yz, s = o.x + d.x * t;
    float2 w = float2(Pv.y + (o.x - Pv.x) * Cs.x + d.x * t * Cs.x, Pv.z + (s - Pv.x) * Cs.y);
    float many = abs(d.x) * t * Cs.y / DAY;                     // so many days are in the way
    Hour h = hour(w.y);
    float up = max(d.y, 0.0), fine = saturate(1.6 - many * 0.35);
    Hour mean = hour(w.y); mean.day = 0.42; mean.night = 0.3; mean.dusk = 0.22; mean.dawn = 0.22;
    float3 c = lerp(air(mean, up), air(h, up), fine);
    // clouds of the size of countries. (When time lies across the sky they are stretched so far that one would see what they are made of: so all of
    // it is smooth, and it stands askew. Along its own planes clouds have straight edges)
    float a = atan2(d.y, d.z);
    float3 q = mul(float3x3(0.36, 0.48, -0.80, -0.80, 0.60, 0.00, 0.48, 0.64, 0.60), float3(a * 2.6, w.x * 0.0052, w.y * 0.0040));
    float n = silk(q + 0.42 * silk4(q * 1.7).xyz) + 0.36 * silk(q * 4.3), cl = ease(0.05, 0.62, n) * ease(0.0, 0.16, d.y) * fine;
    float3 lit = lerp(lch(0.25, 0.07, 0.74), lch(0.94, 0.045, 0.10), h.day);
    lit = lerp(lit, lch(0.80, 0.15, 0.06), h.dusk); lit = lerp(lit, lch(0.88, 0.09, 0.98), h.dawn);
    c = lerp(c, lit * (0.80 + 0.30 * silk(q * 6.0 + 9.0)), cl * 0.72);
    // stars. Once time is a place, one sees the way of each of them through the night
    float turn_ = a - w.y / DAY * TAU, steep = R * TAU / DAY * Cs.y;
    float foot = pixel() / yz * sqrt(1.0 + sq(steep / yz)), arcs = ease(0.10, 0.55, Cs.y);   // foot: from one pixel to the next, around the sky
    float3 r, stars = 0;
    if (arcs < 1.0) {
        float2 g = float2(turn_ * 34.0, w.x * 0.075 + 40.0 * floor(turn_ * 34.0)), f = frac(g);
        r = hash32((int2)floor(g));
        // (none of them is ever smaller than a pixel: it is less bright instead, or it would flicker)
        float2 e = saturate(min(f, 1.0 - f) * 9.0), s = sqrt(0.0019 + sq(0.5 * float2(34.0 * foot, 0.165 * Cs.x * Cs.x * R * pixel() / (yz * yz))));
        f = (f - 0.15 - 0.7 * r.xy) * float2(1.0, 2.2 * Cs.x) / s;
        stars = lch(0.92, 0.07, 0.55 + 0.6 * r.x) * exp(-0.5 * dot(f, f)) * (0.0019 / (s.x * s.y)) * step(0.62, r.z) * (0.9 + 16.0 * pow(frac(r.z * 31.0), 6.0)) * e.x * e.y * (1.0 - arcs);
    }
    if (arcs > 0.0) {
        float g = turn_ * 7.0, f = frac(g), s = sqrt(0.0011 + sq(3.5 * foot));
        r = hash32(int2((int)floor(g), 5));
        stars += lch(0.92, 0.09, 0.55 + 0.6 * r.x) * exp(-0.5 * sq((f - 0.25 - 0.5 * r.y) / s)) * (0.033 / s) * (0.25 + 1.1 * r.z * r.z) * saturate(min(f, 1.0 - f) * 6.0) * arcs;
    }
    Stars = h.night * (1.0 - cl) * fine * ease(0.0, 0.2, d.y);
    c += stars * Stars;
    // the sun: a disc, and all of its days at once: arches over the land
    float da = turn_;                                           // (it stands where the time of day says)
    da -= TAU * round(da / TAU);
    float off = length(float2(R * da / sqrt(1.0 + steep * steep), d.x * t * Cs.x));
    float3 sc = lerp(lch(0.86, 0.17, 0.12), lch(0.98, 0.07, 0.24), ease(0.0, 0.5, h.up));
    c += sc * (saturate((lerp(19.0, 9.0, Cs.y) - off) * 0.5) * lerp(8.0, 3.4, Cs.y) + exp(-off / 26.0) * lerp(0.55, 0.34, Cs.y) + exp(-off / 120.0) * 0.18 * Cs.x) * lerp(0.25, 1.0, fine) * ease(-0.06, 0.02, d.y);
    return c;
}
float rake(float X, float T, float z) {
    float i = round(X / EVERY), h = hash11((int)i + 77), b = T / BEAT + floor(h * 8.0), u = frac(b);
    float R = length(float2(X - i * EVERY, z - 14.0));
    float f = R < 7.2 ? R : z + 1.1 * sin(X * 0.13 + 0.6 * sin(z * 0.11)) + 7.0;
    [unroll] for (int k = 0; k < 2; k++) f += 1.5 * exp(-sq((R - (u + k) * 11.0 - 0.6) / 1.3)) * exp(-(u + k) * 1.4);
    return f / 0.62;
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    float far = min(FAR, to), pix = pixel();
    // (`edge` in `things` is never less than 1: from too far away that must not look like something)
    float t = march(r.o, r.d, from, far, min(pix * 0.7, 0.9 / FAR), 320);
    bool hit = t < far;
    t = min(t, far);
    float3 p = r.o + r.d * t, c;
    s.dist = hit ? t : to < 1e8 && to <= FAR ? to : 1e4;
    if (!hit) {
        if (to <= FAR) { s.col = 0; s.left = 1; s.was = skyWas(r.d); return s; }
        c = heaven(r.o, r.d);
        s.was = skyWas(Stars > 0.3 ? wheeled(r.o, r.d) : r.d);
    } else {
        float foot = broad(t), all_ = Came + t * Apart;
        float3 n = normal(p, 0.003 + foot * 0.8), v = -r.d;
        float2 w = when(p.x);
        Hour h = hour(w.y);
        float g = p.y - land(w.x, p.z);
        Thing o = things(p, g * 0.86);
        float3 a, glow = 0; float gloss = 0.25;
        float ao = open(p, n, 1.8);
        if (o.what > 0) {
            float dark = h.night;
            gloss = 1.0;
            if (o.what == 1) { a = lch(0.60, 0.205, 0.075); }
            else if (o.what == 2) a = lch(o.id < 0.5 ? 0.82 : o.id < 1.5 ? 0.66 : 0.72, 0.15, o.id < 0.5 ? 0.25 : o.id < 1.5 ? 0.52 : 0.97);
            else if (o.what == 3) a = o.id < 0.5 ? lch(0.66, 0.19, 0.045) : lch(0.80, 0.15, 0.19);
            else if (o.what == 4) { float st = 0.5 + 0.5 * sin(o.q.y * 7.0 + 0.6); a = lerp(lch(0.90, 0.03, 0.22), lch(0.47, 0.15, 0.72), ease(0.45 - foot * 3.0, 0.55 + foot * 3.0, st)); gloss = 0.4; }
            else if (o.what == 9) { a = lch(0.93, 0.02, 0.22); gloss = 0.5; }
            else if (o.what == 10) {
                a = lch(0.90, 0.045, 0.17);
                float seam = min(abs(o.q.y + 0.1), abs(o.q.z)) - 0.035;
                a = lerp(a, lch(0.62, 0.13, 0.13), saturate(0.5 - seam / max(foot, 0.01)) * 0.8);
                gloss = 0.6;
            }
            else if (o.what == 5) a = o.id < 0.5 ? lch(0.84, 0.05, 0.16) : o.id < 1.5 ? lch(0.80, 0.14, 0.22) : lch(0.80, 0.145, 0.21);
            else if (o.what == 6) { a = ((int)(o.id + 12.0) & 1) ? lch(0.90, 0.03, 0.22) : lch(0.62, 0.155, 0.09); gloss = 0.4; }
            else if (o.what == 7) { a = lch(0.55, 0.16, 0.86 + 0.12 * o.id); gloss = 0.6; }
            else { a = lerp(lch(0.92, 0.03, 0.05), lch(0.70, 0.13, 0.03), saturate(abs(o.q.x) / 6.0)); gloss = 0.3; }
            // at night they are lanterns
            glow = a * dark * (o.what == 1 || o.what == 2 ? 0.85 : 0.40) * (0.35 + 0.75 * saturate(dot(n, v)));
            // (the leaves of the wheel are curved)
            if (o.what == 6) {
                float2 e = normalize(p.zy - float2(58.0, 16.0));
                n = normalize(n + float3(0, e.x, -e.y) * 0.55);
            }
        } else {
            // the plain
            float z = p.z, dune = noise(float3(w.x * 0.05, z * 0.05, 1.0));
            a = lerp(lch(0.80, 0.105, 0.21), lch(0.74, 0.115, 0.15), 0.5 + 0.5 * dune);
            a = lerp(a, lch(0.60, 0.09, 0.45), ease(90.0, 200.0, abs(z)) * 0.75);
            gloss = 0.04;
            // the sand is raked, and every leap of the ball goes through the lines
            const float E = 0.02;
            float2 u = normalize(r.d.xz + 1e-5), f0 = float2(rake(w.x, w.y, z), 0), grad;
            grad.x = rake(w.x + E * Cs.x, w.y + E * Cs.y, z) - f0.x;
            grad.y = rake(w.x, w.y, z + E) - f0.x;
            grad /= E;
            float wide = foot * (abs(dot(grad, u)) / max(-r.d.y, 0.02) + abs(dot(grad, float2(-u.y, u.x))));
            float keep = exp(-sq(wide * 2.4)) * exp(-sq(length(grad) / 9.0)) * ease(70.0, 30.0, abs(z)), sr, cr;
            sincos(TAU * f0.x, sr, cr);
            a *= 1.0 + 0.10 * cr * keep;
            // nobody rakes further out. There the wind does it, and it has a pattern of its own
            float wild = ease(26.0, 62.0, abs(z));
            float2 along = stretch(r.d, t), across = float2(-u.y, u.x) * foot;
            float4 wind = Skin.SampleGrad(Fine, float2(p.x, z) / 44.0, along / 44.0, across / 44.0);
            float quiet = 1.0 - rush(r.d, n, all_);
            a *= 1.0 + 0.24 * (wind.x - 0.45) * wild * quiet;
            n = lean(n, float3(wind.y, 0, wind.z), 0.55 * wild * quiet);
            n = normalize(n + float3(grad.x, 0, grad.y) * sr * keep * 0.13);
            float4 more = closer(p, n, float3(0, 1, 0), r.d, all_, foot, 3.0, 0.0);
            a *= 1.0 + 0.16 * more.w;
            n = lean(n, more.xyz, 0.35);
            // and at night the lines shine, wherever somebody is
            float edge = exp(-sq((wind.x - 0.60) / 0.10)) + 0.28 * ease(0.55, 0.85, wind.x);
            float drawn = lerp(0.35, lerp(sq(sq(0.5 + 0.5 * cr)) * keep, edge, wild), quiet);
            glow += lch(0.78, 0.15, 0.50 + 0.14 * dune + 0.09 * sin(t * 0.13 - Now * 0.4)) * drawn * h.night * (0.05 + 0.55 * exp(-sq(t / 26.0)) * (0.6 + 0.4 * sin(t * 0.5 - Now * 1.2))) * (1.0 + 0.5 * more.w);
            // the hours are marked once they lie on the ground
            float hr = w.y / (DAY / 24.0), m = abs(hr - round(hr)) * (DAY / 24.0), big = fmod(abs(round(hr)), 6.0) < 0.5 ? 1.0 : 0.0;
            float line_ = saturate((0.05 + 0.10 * big - m) / max(foot, 0.02) + 0.5) * sq(Cs.y) * exp(-abs(z) * 0.018);
            a = lerp(a, lch(0.97, 0.03, 0.2), line_ * 0.7);
            // where the ball comes down, rings run outwards: in time they are cones
            float i = round(w.x / EVERY), hh = hash11((int)i + 77), b = w.y / BEAT + floor(hh * 8.0), ago = frac(b);
            [unroll] for (int k = 0; k < 2; k++) {
                float R = (ago + k) * 11.0 + 0.6, e = length(float2(w.x - i * EVERY, z - 14.0)) - R;
                float sh = exp(-sq(e / (0.16 + foot))) * exp(-(ago + k) * 2.0) * lerp(1.0, 0.75, Cs.y);
                glow += lch(0.84, 0.15, 0.08 + 0.09 * fmod(floor(b) - k + 64.0, 8.0)) * sh * (0.55 + 0.7 * h.night);
            }
        }
        // ---- light: the sun of that hour, and at night the blue of everything
        float nl = dot(n, h.to);
        float sh = h.up > -0.05 ? shade(p + n * (0.03 + foot), h.to, 0.08, 70.0, 0.045, 30) : 0.0;
        float3 sun = sunlight(h) * 1.05;
        float3 sk = air(h, 0.55), low = air(h, 0.02);
        c = a * (sun * saturate(nl) * sh + lerp(low * 0.55, sk, 0.5 + 0.5 * n.y) * (0.16 + 0.62 * ao));
        float mn = saturate(dot(n, normalize(float3(0.35, 0.8, -h.to.z * 0.6))));
        c += a * lch(0.62, 0.10, 0.68) * mn * h.night * 0.55 * (0.4 + 0.6 * ao);
        float3 rf = reflect(r.d, n);
        float fr = 0.04 + 0.96 * pow(1.0 - saturate(dot(n, v)), 5.0);
        c += air(h, max(rf.y, 0.0)) * fr * gloss * 0.7 * ao;
        c += sunlight(h) * pow(saturate(dot(rf, h.to)), 220.0) * gloss * 6.0 * sh;
        c += glow;
        c += a * lampAt(p, n);
        // the moon is a lamp when it stands on the ground
        if (W[2].w > 0.0) {
            float3 l = W[2].xyz - p; float d2 = dot(l, l), k = sqrt(d2);
            c += a * lch(0.93, 0.045, 0.62) * saturate(dot(n, l) / k * 0.7 + 0.3) * 60.0 / (30.0 + d2) * saturate(W[2].w / 5.0) * (0.3 + 0.7 * h.night);
        }
        c += rings(p, 0.6) * (0.25 + a) * 0.9;
        float fog = 1.0 - exp(-sq(t / 330.0) * 1.5);
        if (fog > 0.001) c = lerp(c, lerp(low, heaven(r.o, normalize(float3(r.d.x, 0.02, r.d.z))), 0.6), fog);
        s.was = pointWas(o.what > 0 ? before(p, o) : p);
    }
    // ---- a shine around the moon
    if (W[2].w > 0.0) {
        float3 m = W[2].xyz - r.o; float b = dot(m, r.d), e = sqrt(max(dot(m, m) - b * b, 0.0)) - W[2].w;
        if (b > 0.0 && b < t + W[2].w) c += lch(0.88, 0.07, 0.60) * exp(-max(e, 0.0) / (W[2].w * 0.35)) * 0.45 * saturate(W[2].w / 4.0);
    }
    s.col = c * W[1].w;
    return s;
}
#include "lib/entry.hlsli"
