//! cs_player cs_5_0
//! ps_cone ps_5_0
//! ps_world ps_5_0
// THE NEST. Balls within balls, without a first one and without a last. Three kinds take turns, and after three everything is as
// before, only 5.36 times as small: whoever goes inwards is made larger again now and then, and nobody can tell. How fast one is
// depends on how far away the middle is, so that it takes as long to pass a hall as to pass a grain of dust.
//
// W0: how many balls are further out than the one with the radius R0 (for the colours), how far the cuts are in line, brightness, how
//     far away from the middle one is     W1: how large the ball in the middle is, what everything is made of (0..2), how much of the
//     morning is in here
// W4..: how the three kinds are turned    W8..: the same in the last picture
#include "lib/being.hlsli"
#include "lib/carve.hlsli"
#include "lib/seen.hlsli"
#define FAR 900.0
#define R0 4.0
#define SHELL 1.75
static const float LS = 0.80735492;     // log2(SHELL)

int kindOf(int n) { return (int)((uint)(30000 - n) % 3u); }
float radius(int n) { return R0 * exp2(n * LS); }
int below(float l) { return (int)floor(log2(l / R0) / LS); }
float3 turnTo(int k, float3 p) { return qinv(W[4 + k], p); }
float map(float3 p) {
    float l = max(length(p), 1e-4);
    int n = below(l), k = kindOf(n), k1 = kindOf(n + 1);
    float r = radius(n), d = r * 2.9 - l;
    if (r > W[1].x) d = min(d, min(l - r * 0.6, carved(k, turnTo(k, p), l, r)));
    if (r * SHELL > W[1].x) d = min(d, carved(k1, turnTo(k1, p), l, r * SHELL));
    // (the ball in the middle is a way out: nothing to bump into)
    return W[1].x > 0.0 ? d : min(d, l - W[0].w * 0.010);
}
#include "lib/march.hlsli"
// Whoever flies towards a ball is led to the nearest cut: nobody should ever be stuck in front of a strut
#define FLOW
float3 flow(Player m) {
    float3 p = m.pos.xyz;
    float l = max(length(p), 1e-3), go = dot(m.vel.xyz, p) / (l * l);
    int n = below(l) + (go > 0.0 ? 1 : 0), k = kindOf(n);
    float r = radius(n), near_ = ease(0.42, 0.10, abs(l - r) / l) * saturate(abs(go) * 4.0);
    // inwards everything falls towards the middle, nobody passes by it. Once the cuts are in line, everything goes along them
    float3 v = m.vel.xyz, out_ = p / l, side = v - out_ * dot(v, out_), led = 0;
    float in_ = saturate(-go * 3.0), line_ = W[0].y;
    led = -side * in_ * lerp(1.5, 4.0, line_);
    float3 axis = float3(0, 0, p.z < 0.0 ? -l : l) - p;
    led += axis * line_ * in_ * 1.6;
    if (near_ <= 0.0 || r <= W[1].x) return led;
    float c = cut(k, turnTo(k, p), l) / l, e = 0.02 * l;
    float3 g = 0;
    [loop] for (int i = min((int)FrameNo, 0); i < 4; i++) {
        float3 u = 0.5773 * (2.0 * float3((((i + 3) >> 1) & 1), ((i >> 1) & 1), (i & 1)) - 1.0), q = p + u * e;
        g += u * cut(k, turnTo(k, q), l);
    }
    g -= p * dot(g, p) / (l * l);
    return led - safe(g) * near_ * saturate(c * 9.0 + 1.1) * 0.75 * l * (1.0 - 0.7 * line_ * in_);
}

// how much light from the middle gets here: it has to pass the next ball further in
float lit(float3 p, float l, float soft) {
    int n = below(l), k = kindOf(n);
    if (radius(n) <= W[1].x) return 1.0;
    return smoothstep(soft, -soft, cut(k, turnTo(k, p), l) / l);
}
// (every ball further in burns a little differently: once around all colours takes fifty of them)
static float Clime = 0.0;
float3 fire(float x) { return lch(0.94, 0.10 + 0.03 * x, 0.19 - 0.05 * x + Clime); }
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    // (whoever looks in through the ball in the middle has no distance from the middle: the rim of it counts)
    float E = Through && Mouth ? Door[0].y * length(Gate[0].xyz) : length(eyeAt()), pix = pixel();
    float gone = Through ? length(r.o - eyeAt()) : 0.0;
    Clime = -0.020 * (W[0].x + log2(E / R0) / LS);
    float far = min(min(FAR, E * 90.0), to);
    float t = march(r.o, r.d, from, far, pix * 0.7, 300);
    bool hit = t < far;
    t = min(t, far);
    float3 p = r.o + r.d * t, c = 0;
    float l = length(p);
    s.dist = t;
    // night, outside of everything
    float outward = saturate(dot(r.d, p) / max(l, 1e-3));
    float3 night = mixlab(lch(0.24, 0.125, 0.74 + Clime), lch(0.35, 0.15, 0.90 + Clime), 0.5 + 0.5 * r.d.y) * (1.0 - 0.35 * W[1].y);
    float air = exp(-(t + gone) / E * 0.17);
    if (hit) {
        float foot = broad(t), all_ = Came + t * Apart;
        int n = (int)round(log2(l / R0) / LS), k = kindOf(n);
        float R = radius(n), rel = log2(l / E) / LS;
        float3 q = turnTo(k, p), nn = normal(p, 0.0012 * l + foot * 0.7), v = -r.d;
        float up = dot(nn, p / l), hu = (W[0].x + n) * 0.045;
        if (W[1].x <= 0.0 && l < W[0].w * 0.0102) {
            c = fire(0.0) * 7.0;
        } else {
            float f = cut(k, q, l) / l, gold;
            float3 a = turned(k, f, hu, foot / l, gold);
            // a labyrinth in the enamel, fine and shallow
            float4 sk = skin3(q / R * 4.0, turnTo(k, nn), 2.6, foot / R * 4.0);
            // (the ball turns, too)
            float3 own = (p - qrot(W[8 + k], q)) / max(Dt, 1e-3);
            float past = rush(r.d, nn, all_, own);
            float deep = lerp(ease(0.35, 0.65, sk.w), 0.4, past) * saturate(abs(up) * 3.0 - 1.6) * ease(0.055, 0.075, f);
            a = lerp(a, k == 0 ? lch(0.70, 0.10, 0.10 + hu) : k == 1 ? lch(0.42, 0.12, 0.52 + hu) : lch(0.40, 0.14, 0.94 + hu), deep * 0.75);
            // painted wood, mother of pearl, and at last nothing but lines of light in the dark. It begins in the middle and comes outwards
            float f_ = frac(W[1].y), st = W[1].y + 0.56 * f_ * (1.0 - f_) * clamp(-rel, -4.0, 5.0);
            float pearl = ease(0.1, 0.9, st), dark = ease(1.1, 1.9, st);
            a = lerp(a, film(0.40 + 0.14 * sk.w + 0.10 * sin(dot(q / R, float3(2.1, 1.3, 1.7)) + hu * 9.0) + 0.05 * k, saturate(dot(nn, v))) * 0.78 + 0.14, pearl);
            float ao = open(p, nn, 0.16 * l);
            float4 more = closer(q / R * 4.0, nn, turnTo(k, nn), r.d, all_, foot / R * 4.0, 1.3, own);
            a *= 1.0 + 0.26 * more.w * (1.0 - 0.6 * gold);
            nn = lean(nn, qrot(W[8 + k], more.xyz), 0.35);
            // what is further in is on fire, what is further out lies in the dark: wherever one is, it is the same
            float hot = ease(0.5, -5.0, rel);
            float in_ = saturate(-up * 0.85 + 0.22), li = lit(p, l * 0.93, 0.030);
            float3 lamp = fire(hot) * (0.07 + 0.93 * li) * in_ * lerp(1.75, 3.6, hot) * W[0].z * lerp(1.0, 0.06, dark);
            // (behind the ball in the middle it is morning)
            lamp += lch(0.97, 0.045, 0.60) * (0.10 + 0.90 * li) * in_ * 3.4 * W[1].z;
            float3 cool = mixlab(lch(0.52, 0.12, 0.70 + Clime), lch(0.70, 0.12, 0.93 + Clime), 0.5 + 0.5 * dot(nn, normalize(float3(0.5, 0.8, -0.3)))) * (0.05 + 0.40 * ao) * (1.0 - 0.92 * dark);
            c = a * (lamp + cool);
            float3 rf = reflect(r.d, nn);
            float sheen = saturate(dot(rf, -p / l)) * (1.0 - 0.3 * past);
            float3 au = lch(0.80, 0.145, 0.21) * (0.35 * ao + 0.9 * pow(saturate(0.5 + 0.5 * rf.y), 3.0) + 1.8 * pow(sheen, 6.0) * (0.3 + li));
            float edge = gold * saturate(abs(up) * 4.0 - 1.0) * (1.0 - 0.9 * past);
            c = lerp(c, au * (1.0 - 0.8 * dark), edge);
            // light runs along every cut, from ball to ball, inwards: it swells, then it dies away
            float beat = frac(Now * 0.33 + (W[0].x + n) * 0.19), run = max(exp(-4.0 * beat), ease(0.80, 1.0, beat)), hl = 0.60 + 0.21 * k + (W[0].x + n) * 0.031;
            c += dark * (lch(0.82, 0.17, hl) * edge * (0.9 + 2.6 * run) + lch(0.62, 0.19, hl + 0.30) * exp(-sq((sk.w - 0.5) / 0.10)) * saturate(abs(up) * 3.0 - 1.6) * ease(0.055, 0.075, f) * (0.16 + 0.60 * run) * (1.0 - past));
            c += fire(0.3) * pow(sheen, 40.0) * li * 1.2;
            c += lch(0.75, 0.10, 0.62) * pow(1.0 - saturate(dot(nn, v)), 4.0) * 0.35 * ao;
            c += a * lampAt(p, nn);
            c += rings(p, 0.6) * (0.3 + a) * 0.8 * (1.0 - 0.7 * past);
            // (one strut is bright and the next one dark, and whoever shoots through all of them has them flash. The closer they go by, the
            // more they are alike)
            c *= pow(lerp(0.22, 0.05, dark) / max(luma(c), 0.01), 0.7 * past);
        }
        if (OutOfBall && Leaving) c += ember((to - t) / Door[0].y);
        c = lerp(night * 0.6, c, air);
        // (it has turned since the last picture)
        s.was = pointWas(qrot(W[8 + k], q));
    } else {
        if (to <= far + 1e-3) s.left = 1;
        else c = night;
        s.was = skyWas(r.d);
    }
    // ---- light that stands in the cuts
    float len = min(t, E * 3.2), shaft = 0.0;
    const int N = 10;
    [loop] for (int i = 0; i < N; i++) {
        float3 q = r.o + r.d * len * (i + Dither) / N;
        float m = max(length(q), 0.04 * E);
        shaft += lit(q, m, 0.035) * min(E / m, 9.0) * (radius(below(m)) > W[1].x ? 1.0 : 0.3);
    }
    float deep_ = ease(1.1, 1.9, W[1].y);
    c += lerp(lerp(fire(0.4), lch(0.55, 0.18, 0.74 + Clime), deep_) * (1.0 - 0.5 * deep_), lch(0.97, 0.045, 0.60), W[1].z) * shaft * len / (N * E) * 0.027 * W[0].z;
    if (max3(s.left) > 0.0 && !Through) { s.col = c * 0.0; s.left = 1; }
    s.col = c;
    return s;
}
#include "lib/entry.hlsli"
