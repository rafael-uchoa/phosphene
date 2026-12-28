#include "lib/math.hlsli"
// What one sees along a ray, and the way into other places.
struct Seen {
    float3 col;
    float dist;     // how far
    float2 was;     // where it stood in the last picture
    float3 left;    // how much of what lies behind the opening still comes through
};
// ---- living patterns on anything. xyz: how the surface leans because of them, w: their height, 0..1
// `scale`: how large the whole pattern is (its stripes are a fiftieth of that), `foot`: how large a pixel is there
float4 skin3(float3 p, float3 n, float scale, float foot) {
    float3 w = n * n; w *= w; w /= w.x + w.y + w.z + 1e-5;
    float lod = log2(max(foot * 512.0 / scale, 1e-3));
    float4 a = Skin.SampleLevel(Wrap, p.zy / scale, lod), b = Skin.SampleLevel(Wrap, p.xz / scale + 0.37, lod), c = Skin.SampleLevel(Wrap, p.xy / scale + 0.71, lod);
    float3 g = float3(0, a.z, a.y) * w.x + float3(b.y, 0, b.z) * w.y + float3(c.y, c.z, 0) * w.z;
    return float4(g, a.x * w.x + b.x * w.y + c.x * w.z);
}
float3 lean(float3 n, float3 g, float much) { return normalize(n - much * (g - n * dot(g, n))); }
// the same lines from close by: what enlarging has made soft becomes an edge again. `calm`: how much of it (see `haste`)
float crisp(float h, float scale, float foot, float calm) { return saturate((h - 0.47) * lerp(1.0, clamp(scale / (foot * 1100.0), 1.0, 3.6), calm) + 0.47); }

static float3 Onward;   // which way a ray goes on behind the opening. Straight on, unless the place says otherwise
// from the place one is in to the one behind the opening, and back
float3 over(float3 p) { return float3(dot(Gate[0], float4(p, 1)), dot(Gate[1], float4(p, 1)), dot(Gate[2], float4(p, 1))); }
float3 overDir(float3 d) { return float3(dot(Gate[0].xyz, d), dot(Gate[1].xyz, d), dot(Gate[2].xyz, d)); }
float3 back(float3 p) {
    p -= float3(Gate[0].w, Gate[1].w, Gate[2].w);
    return (Gate[0].xyz * p.x + Gate[1].xyz * p.y + Gate[2].xyz * p.z) / dot(Gate[0].xyz, Gate[0].xyz);
}
// the same in the last picture
float3 backWas(float3 p) {
    p -= float3(GateWas[0].w, GateWas[1].w, GateWas[2].w);
    return (GateWas[0].xyz * p.x + GateWas[1].xyz * p.y + GateWas[2].xyz * p.z) / dot(GateWas[0].xyz, GateWas[0].xyz);
}
float3 backDirWas(float3 d) { return (GateWas[0].xyz * d.x + GateWas[1].xyz * d.y + GateWas[2].xyz * d.z) / length(GateWas[0].xyz); }
// ---- balls. 3: the inside of a ball belongs to the other place   4: its outside does
// 5: a mouth. Two balls, one in each place, are the same ball: whoever goes into the one comes out of the other. One sees the whole
// other place in it, as in a mirror ball, and it is not a mirror. (Two spaces glued together; the gate is a mirror, too, and so
// everything comes out the right way round.)
#define IntoBall (Door[0].x > 2.5 && Door[0].x < 3.5)
#define OutOfBall (Door[0].x > 3.5 && Door[0].x < 4.5)
#define Mouth (Door[0].x > 4.5)
static float3 OnBall;   // where on it this ray came in, from its middle
// ---- How wide a ray is. What came through an opening or off a mirror has been under way before: so far already. And off a ball they fly
// apart. (Nobody has to look for anything smaller than that, and whatever is smaller would only flicker)
static float Came = 0.0, Apart = 1.0;
float broad(float t) { return (Came + t * Apart) * pixel(); }
// On a ball of the size 1: something is `a` away from the middle, and `x` around it from the spot one stands on. How far from upright one
// has to look from there to see it, and how that grows with x
float2 slant(float x, float a) {
    float s, c;
    sincos(x, s, c);
    return float2(atan2(a * s, a * c - 1.0), a * (a - c) / (a * (a - 2.0 * c) + 1.0));
}
// Where on the ball was a ray from the last picture's eye thrown back towards a place (or, far away, towards a direction)? Where both are
// equally far from upright. That lies in the plane through the eye, the middle and the place, and so it is a single number, and it is
// nearly where it is now: two steps of Newton. (In here one is so close to it that anything less would be off by half a picture)
float2 mouthWas(float3 to, bool far) {
    float3 C = GateWas[3].xyz, e = Me[0].was.xyz - C, v = far ? to : to - C;
    float R = GateWas[3].w, a = length(e), b = length(v);
    float3 x = e / a;
    v /= b;
    a = max(a / R, 1.0001); b = max(b / R, 1.0001);
    float3 y = v - x * dot(v, x);
    float l = length(y), all_ = atan2(l, dot(v, x));
    // (what is exactly behind the ball is a ring around it, and lies wherever one looks)
    y = l > 1e-4 ? y / l : safe(OnBall - x * dot(OnBall, x));
    float at = clamp(atan2(dot(OnBall, y), dot(OnBall, x)), 0.0, all_);
    [unroll] for (int i = 0; i < 2; i++) {
        float2 p = slant(at, a), q = far ? float2(all_ - at, 1.0) : slant(all_ - at, b);
        at = clamp(at - (p.x - q.x) / (p.y + q.y), 0.0, all_);
    }
    float s, c;
    sincos(at, s, c);
    return placeWas(C + (x * c + y * s) * R);
}
// in the last picture, for places and for what is infinitely far away; also for whoever looks in from outside
float2 pointWas(float3 p) { return !Through ? placeWas(p) : Mouth ? mouthWas(backWas(p), false) : placeWas(backWas(p)); }
float2 skyWas(float3 d) { return !Through ? dirWas(d) : Mouth ? mouthWas(normalize(backDirWas(d)), true) : dirWas(normalize(backDirWas(d))); }
// where the eye is, in the numbers of this place, and which way is up for it. (In a ball it is as if it stood right there on the ball, and
// upright is thrown back like everything else. When one goes in, neither may change from one picture to the next)
float3 eyeAt() { return Through ? over(Mouth ? Door[1].xyz + OnBall * Door[0].y : Me[0].pos.xyz) : Me[0].pos.xyz; }
float3 upAt() { float3 u = qrot(Me[0].rot, float3(0, 1, 0)); return Through ? normalize(overDir(Mouth ? reflect(u, OnBall) : u)) : u; }

// ---- light that travels: how strongly the rings of all voices pass through a place, and in which colour
float3 rings(float3 p, float width) {
    float3 c = 0;
    float far = length(p - eyeAt());
    [loop] for (int i = 0; i < 8; i++) {
        if (Pulse[i].w < 0.0) break;
        float r = length(p - Pulse[i].xyz) - PulseL[i].w, w = width * PulseC[i].w;
        if (r > w * 2.6) continue;
        // (they are quick: a wall in front of one's nose would light up all at once, from one end to the other. What counts is how long
        // one of them is on its way from here to there, not how many metres that is: in some places everything is made larger)
        c += (exp(-sq(r / w)) + 0.25 * exp(-abs(r) / (w * 5.0)) * (r < 0.0)) * (0.25 + 0.75 * ease(0.024, 0.29, far / PulseC[i].z)) * PulseL[i].rgb;
    }
    return c;
}

// Whoever slides along a wall with a shoulder on it has everything on it run past, light and dark and each in another colour. It must
// not dazzle: the faster it goes by, the quieter it has to be. 0: all of it may be seen, 1: hardly any. (Whoever stops sees all of it)
// own: how fast the wall itself moves there    haste: the same as an angle in a second
float3 myWay() { float3 v = Me[0].vel.xyz; return Through ? float3(dot(Gate[0].xyz, v), dot(Gate[1].xyz, v), dot(Gate[2].xyz, v)) : v; }
float haste(float3 d, float3 n, float t, float3 own) { return length(myWay() - own) / max(t * abs(dot(d, n)), 0.02); }
float rush(float3 d, float3 n, float t, float3 own) { return ease(2.0, 8.0, haste(d, n, t, own)); }
float rush(float3 d, float3 n, float t) { return rush(d, n, t, 0.0); }
// The same for what is no wall: how fast something there goes by, as an angle in a second
float passing(float3 d, float t) { return length(cross(Me[0].vel.xyz, d)) * (Through ? length(Gate[0].xyz) : 1.0) / max(t, 0.02); }

// ---- The closer one looks, the more there is: within the lines there are the same lines again, smaller, and within those once more. Always
// the two sizes that are just large enough to be seen, so it never becomes a blur and never a noise. That is for whoever stops:
// from quick and close by it would be nothing but a flicker
// `largest`: how large the pattern is at first (as in `skin3`), `own`: how fast the wall itself moves there
// xyz: how the surface leans because of them, w: their height, -1..1. Nothing at all as long as there is nothing to see
float4 closer(float3 p, float3 n, float3 lie, float3 d, float t, float foot, float largest, float3 own) {
    float l = log2(largest / max(foot * 380.0, 1e-7)) / 1.585;
    float calm = l > 0.0 ? ease(1.1, 0.3, haste(d, n, t, own)) : 0.0;
    [branch] if (calm <= 0.0) return 0;
    l = min(l, 6.99);
    float i = floor(l), f = l - i, big = largest * exp2(-1.585 * i);
    f = f * f * (3.0 - 2.0 * f);
    float4 a = skin3(p + 3.7 * i, lie, big, foot), b = float4(0, 0, 0, 0.5);
    if (i > 0.0) b = skin3(p + 3.7 * (i - 1.0), lie, big * 3.0, foot);
    a.w = crisp(a.w, big, foot, 1.0) * 2.0 - 1.0; b.w = i > 0.0 ? crisp(b.w, big * 3.0, foot, 1.0) * 2.0 - 1.0 : 0.0;
    return lerp(b, a, f) * calm;
}

// ---- the opening
// Below zero inside. A slit that widens like an eye that opens, a circle when it is open
float gap(float2 q) {
    q /= max(Door[0].y, 1e-3);
    float o = Door[0].z;
    if (Door[3].x > 1.5) return length(q * Door[0].y) - Door[0].y;
    if (Door[3].x > 0.5) return max(abs(q.x) - 1.0, abs(q.y) - o) * Door[0].y;
    float h = o * pow(saturate(1.0 - q.x * q.x), lerp(1.0, 0.5, o * o));
    return max((abs(q.y) - h) * lerp(1.0, 0.72, abs(q.x)), abs(q.x) - 1.0) * Door[0].y;
}
struct Cross { float t; bool past; };   // where the ray passes (1e9: nowhere), whether the eye has passed already
// how far it is out of a ball. a, b, m: the ray squared, the ray times where it begins, and that squared
float outOf(float a, float b, float m, float R) { return (-b + sqrt(max(b * b - a * (m - R * R), 0.0))) / a; }
// What comes into sight outside of a ball that grows are balls again: a smooth rim would uncover each of them all at once. So the one place
// eats its way into the other, in patches and along the lines that everything wears. 1 to 1.5: how far it has got in this direction.
// (Not another number for every pixel, as one does it usually: the two places do not move alike, and what belongs to neither smears)
float rimOf(float3 n) { return 1.0 + 0.5 * saturate(0.24 + 0.30 * noise(n * 4.0 + 3.1) + 0.55 * skin3(n, n, 7.0, 0.0).w); }
// it glows where it does that. e: how far away from the rim something is, for a ball of the size 1
float3 ember(float e) { return lch(0.93, 0.13, 0.15) * (3.0 * exp(-e / 0.0035) + 0.16 * exp(-e / 0.02)) * Door[0].z; }
Cross crossing(Ray r) {
    Cross c;
    c.t = 1e9; c.past = false;
    if (Door[0].x > 2.5) {
        float3 q = r.o - Door[1].xyz;
        float R = Door[0].y, a = dot(r.d, r.d), b = dot(q, r.d), m = dot(q, q);
        float k = m - R * R, h = b * b - a * k;
        [branch] if (OutOfBall) {
            float t = outOf(a, b, m, R * 1.25);
            t = outOf(a, b, m, R * rimOf(normalize(q + r.d * t)));
            c.t = outOf(a, b, m, R * rimOf(normalize(q + r.d * t)));
        } else {
            c.past = k < 0.0;
            if (!c.past && h > 0.0 && b < 0.0) c.t = (-b - sqrt(h)) / a;
        }
        return c;
    }
    float3 o = qinv(Door[2], r.o - Door[1].xyz), d = qinv(Door[2], r.d);
    if (Door[0].x < 0.5 || Door[0].z <= 0.0) return c;
    // (the processor hears of it a few pictures late: until then the eye stands in one place and sees the other)
    c.past = Door[0].w > 0.5 && o.z > 0.0 && o.z < 4.0 && (Door[3].x < 1.5 ? max(abs(o.x), abs(o.y)) : length(o.xy)) < Door[0].y + 1.0;
    float t = -o.z / (abs(d.z) < 1e-6 ? 1e-6 : d.z);
    if (t > 0.0 && (c.past ? d.z < 0.0 : d.z > 0.0) && gap((o + d * t).xy) < 0.0) c.t = t;
    return c;
}

// ---- the skin of water: how steep it is, how that changes from spot to spot (xx, xz, zz), and how it changes with time
struct Water { float2 steep; float3 bend; float2 rush; };
void wave(inout Water w, float2 d, float x, float f, float a, float speed) {
    float s, c;
    sincos(x, s, c);
    w.steep += d * c * a;
    w.bend -= float3(d.x * d.x, d.x * d.y, d.y * d.y) * (s * a * f);
    w.rush -= d * (s * a * speed);
}
float3 upOf(Water w) { return normalize(float3(-w.steep.x, 1.0, -w.steep.y)); }
// `foot`: how long a pixel is on it, and which way; `wide`: how wide. (Waves that are smaller than that would only flicker)
Water swell(float2 p, float strong, float2 foot, float wide) {
    Water w = (Water)0;
    float2 d = float2(1, 0);
    float f = 0.55, a = 0.5 * strong;
    [unroll] for (int i = 0; i < 6; i++) {
        float v = sqrt(f) * 1.7;
        wave(w, d, dot(p, d) * f + Now * v + i * 1.7, f, a * f * exp(-sq((abs(dot(foot, d)) + wide) * f * 0.8)), v);
        d = float2(-0.7374 * d.x - 0.6755 * d.y, 0.6755 * d.x - 0.7374 * d.y);
        f *= 1.72; a *= 0.52;
    }
    return w;
}
// how long a pixel is where the ray meets the water
float2 stretch(float3 d, float t) { return normalize(d.xz + 1e-5) * min(broad(t) / max(abs(d.y), 1e-3), 60.0); }
// through it: the ray bends, but not when the eye is right at it (there it changes sides, and nothing must jump)
float3 bent(float3 d, float3 n, float eta, float near_, out float mirror) {
    float c = saturate(-dot(d, n));
    float3 r = refract(d, n, eta);
    bool all_ = dot(r, r) < 0.5;
    float f = all_ ? 1.0 : 0.02 + 0.98 * pow(1.0 - (eta > 1.0 ? saturate(-dot(r, n)) : c), 5.0);
    float k = ease(0.05, 1.3, near_);
    mirror = f * k;
    return normalize(lerp(d, all_ ? d : r, k));
}

// ---- mirrors on waves. What one sees in them stays neither with the water nor with the thing: it runs along the waves. This finds
// the spot where the water showed the same thing in the last picture. There, too, it leant exactly half way between the eye and
// the thing: one step of Newton from here. `what`: a point (w = 1) or a direction (w = 0)
float2 halves(float3 eye, float3 at, float4 what) {
    float3 h = normalize(eye - at) + normalize(what.xyz - at * what.w);
    return h.xz / max(h.y, 1e-3);
}
float3 ranFrom(float3 at, float4 what, Water w) {
    const float e = 0.02;
    float2 now = halves(eyeAt(), at, what);
    float2 off = halves(Me[0].was.xyz, at, what) - now - w.rush * Dt;
    float2 jx = (halves(eyeAt(), at + float3(e, 0, 0), what) - now) / e + w.bend.xy;
    float2 jz = (halves(eyeAt(), at + float3(0, 0, e), what) - now) / e + w.bend.yz;
    // (where a wave stretches one point without end there is no such spot: then rather too little than too much)
    float a = dot(jx, jx), c = dot(jz, jz), m = dot(jx, jz), l = 0.02 * (a + c) + 1e-6;
    a += l; c += l;
    float2 g = float2(dot(jx, off), dot(jz, off));
    return at - float3(c * g.x - m * g.y, 0.0, a * g.y - m * g.x) / (a * c - m * m);
}

RWTexture2D<float4> OutA : register(u3);
RWTexture2D<float4> OutB : register(u4);
RWTexture2D<float4> OutC : register(u5);
// this ray goes on in the other place
void leave(float2 px, float3 o, float3 d, float3 left, float gone) {
    if (!Leaving) return;
    OutA[uint2(px)] = float4(o, max(gone, 1e-3));
    OutB[uint2(px)] = float4(d, 0);
    OutC[uint2(px)] = float4(left, 0);
}
