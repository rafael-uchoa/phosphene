//! cs_player cs_5_0
//! ps_world ps_5_0
// THE CHOIR. The sphere of four-dimensional space, cut into 14400 pieces by sixty mirrors; 120 rooms of light. One sees it the way a
// globe is drawn on a flat map, only one dimension higher. The rooms belong to twelve rings of ten, each linked with every other,
// and each ring flows along itself, for ever, without bumping into anything.
//
// A ray is a parabola here: (2p, |p|^2 - 1) with p = o + d t. All that matters is on which side of the four mirrors around it it
// is, and a reflection only adds multiples of a few numbers. So the way through all the rooms is exact, and next to nothing to work out.
//
// W0..3: from here into the crystal (rows)   W4..7: from this picture into the last one   W8: the point into which all of it draws
// together, how far that has come (log)   W9: how clearly each kind of wall is seen   W10: light behind everything, seams, gas, hue
// W11: which way the rings flow in the crystal; how far open the walls are   W12..14: how loud each of the twelve rings is
// W16..21: by what they are told apart   W22: W8.w in the last picture; how far they have opened up to each other; how far it is over
// W24..31: where each voice began, on the sphere   W32, 33: how far its front has come (cos), for all eight   W34, 35: from cosines to angles
#include "lib/being.hlsli"
#include "lib/seen.hlsli"
#define NO_CONE
#define WIDE 12.0       // so many metres is 1 on the map
static const float4x4 N = { 1, 0, 0, 0,   -0.809016994, -0.5, -0.288675135, 0.110264090,   0, 1, 0, 0,   0, -0.5, 0.866025404, 0 };
static const float4x4 G = { 1, -0.809016994, 0, 0,   -0.809016994, 1, -0.5, 0,   0, -0.5, 1, -0.5,   0, 0, -0.5, 1 };
static const float4 ROOM = float4(0, 0, 0.35682209, 0.93417236);        // the middle of the first room
// how near a point is to the corners of its piece: cos of the angle = dot(row, distances from the mirrors)
static const float4x4 NEAR = { 7.40492, 8.98606, 5.99070, 2.99535,   7.33708, 9.06914, 6.04609, 3.02305,   7.20683, 8.90813, 6.15537, 3.07768,   6.85410, 8.47214, 5.85410, 3.23607 };
// distance on a wall from its edges (only mirrors that meet it at an odd angle are edges: there it goes on as another kind)
static const float4x4 EDGE = { 0, 1.7013016, 0, 0,   1.7013016, 0, 1.1547005, 0,   0, 1.1547005, 0, 1.1547005,   0, 0, 1.1547005, 0 };

float map(float3 p) { return 1e3; }
#include "lib/march.hlsli"
#define FLOW
float3 flow(Player m) {
    // one is carried inwards, and there one floats
    float l = length(m.pos.xyz);
    return -m.pos.xyz / max(l, 1e-3) * ease(0.4, 1.6, l / WIDE) * 4.5 * saturate(1.0 - W[22].z * 5.0);
}
float4 onMap(float3 p) { return float4(2.0 * p, dot(p, p) - 1.0); }
float3 offMap(float4 q) { return q.xyz / max(length(q) - q.w, 1e-5); }
float3 wasAt(float3 p) {
    float4 q = onMap(p);
    return offMap(float4(dot(W[4], q), dot(W[5], q), dot(W[6], q), dot(W[7], q)));
}
// which of the twelve rings a room belongs to: x 0..11
float ring(float4 g) {
    float3 h = qinv(g, W[11].xyz);
    float a = -1.0, k = 0.0;
    [unroll] for (int i = 0; i < 6; i++) {
        float d = dot(h, W[16 + i].xyz);
        if (abs(d) > a) { a = abs(d); k = i + (d < 0.0 ? 6.0 : 0.0); }
    }
    return k;
}
float3 voiceOf(float k) { return lch(0.74, 0.17, W[10].w + frac(k * 0.4166667)); }
float loudOf(float k) { return W[12 + ((uint)k >> 2)][(uint)k & 3]; }
float3 sky(float3 d) {
    // (when one leaves, above and below become one: in the next place one stands level, and the sky must not turn with it)
    float u = 0.5 + 0.5 * d.y * ease(0.95, 0.5, W[22].z);
    float3 c = mixlab(lch(0.10, 0.07, 0.80), lch(0.20, 0.12, 0.70), u) * 0.6;
    if (W[10].x <= 0.0) return c;
    return lerp(c, mixlab(lch(0.97, 0.05, 0.16), lch(0.90, 0.09, 0.97), u), W[10].x);
}
// Whoever gets out sees that all of it was one bubble, and that one is in the next one now. That one is so large that one only sees its
// twelve walls, and they are the twelve rings again, and behind each of them somebody sings along
float3 beyond(float3 d) {
    float a = -1.0, b = -1.0, k = 0.0;
    float3 m = 0;
    [unroll] for (int i = 0; i < 6; i++) {
        float c = dot(d, W[16 + i].xyz), q = abs(c);
        if (q > a) { b = a; a = q; k = i + (c < 0.0 ? 6.0 : 0.0); m = c < 0.0 ? -W[16 + i].xyz : W[16 + i].xyz; }
        else b = max(b, q);
    }
    float edge = (a - b) * 0.951, w = max(0.0035, pixel()), loud = loudOf(k);
    float3 tone = voiceOf(k), x = normalize(cross(float3(0, 1, 0), m)), y = cross(m, x);
    float2 q = float2(dot(d, x), dot(d, y));
    float4 sk = Skin.SampleLevel(Wrap, q * 0.55 + 0.013 * Now * float2(1, 1.6) + k * 0.37, 1.0);
    float3 c = lerp(tone, lch(0.93, 0.07, 0.17), 0.3) * (exp(-sq(edge / w)) * 0.0035 / w * (0.8 + 1.8 * loud) + exp(-edge / 0.03) * (0.10 + 0.25 * loud));
    c += film(0.32 + 0.26 * sk.x + 0.5 * edge, a) * ease(0.44, 0.56, sk.x) * (0.012 + 0.05 * exp(-edge / 0.10) + 0.10 * loud * loud);
    return c + being(q / 0.21, W[10].w + frac(k * 0.4166667), 0.35, loud, k + 0.5, Now) * 0.7;
}
// a voice goes around the whole world and comes back to where it was sung, from all sides at once
float3 waves(float3 p, float inv_) {
    float3 c = 0;
    [branch] if (Pulse[0].w >= 0.0) {
        // how far it is to where all eight of them began, in one go: they are points on the sphere, too
        float4 at = float4(2.0 * p, dot(p, p) - 1.0) * inv_;
        float4x4 A = { W[24], W[25], W[26], W[27] }, B = { W[28], W[29], W[30], W[31] };
        // from the front (0) backwards (< 0). (This is looked at on every wall there is: no roots, no powers)
        float4 a = (W[32] - mul(A, at)) * W[34], b = (W[33] - mul(B, at)) * W[35];
        float4 i = 1.0 / (1.0 + 64.0 * a * a), j = 1.0 / (1.0 + 64.0 * b * b), k = saturate(1.0 + a * 1.7) * (a < 0.0), l = saturate(1.0 + b * 1.7) * (b < 0.0);
        i = i * i + 0.3 * k * k; j = j * j + 0.3 * l * l;
        c = i.x * PulseL[0].rgb + i.y * PulseL[1].rgb + i.z * PulseL[2].rgb + i.w * PulseL[3].rgb + j.x * PulseL[4].rgb + j.y * PulseL[5].rgb + j.z * PulseL[6].rgb + j.w * PulseL[7].rgb;
    }
    return c;
}

// where whoever lives in this room stands, and where along the ray one passes closest
// the squared distance from the line between the first two mirrors, from the distances from both
float two(float2 u, float2 v) { return 2.89442719 * (u.x * v.x + u.y * v.y + 0.809016994 * (u.x * v.y + u.y * v.x)); }
// how much light of a line there is on a way that passes it at the distance sqrt(r2 - w2), from u.x to u.y along it: whoever adds up the pieces of
// a way gets the same as for all of it
float lineOf(float2 u, float r2, float w2) {
    float2 R = 1.0 / sqrt(u * u + r2), h = (0.5 + 0.25 * r2 * R * R) * u * R;
    return sq(w2 / r2) * (h.y - h.x);
}
struct Singer { float3 at; float size, t; };
Singer singerAt(float4 g, float4x4 T, float3 o, float3 d, float invD2) {
    Singer s;
    float4 w = mul(g, T);
    s.at = w.xyz / max(1.0 - w.w, 1e-3);
    s.size = 0.21 * (1.0 + dot(s.at, s.at)) * 0.5;
    s.t = dot(s.at - o, d) * invD2;
    return s;
}
float3 singerCol(Singer s, float4 g, float3 o, float3 d, float dl, float k, float loud, float3 up) {
    float3 off = o + d * s.t - s.at;
    if (dot(off, off) > s.size * s.size) return 0;
    float3 x = normalize(cross(up, d) + float3(1e-4, 0, 0)), y = normalize(cross(d, x));
    // (not right at the eye, and not out there where everything is as large as the sky. Whoever flies fast goes straight through four of
    // them in a second: then they are gone sooner, or each would be a flash)
    float soon = lerp(1.0, 3.0, ease(8.0, 17.0, length(Me[0].vel.xyz)));
    float near_ = ease(0.0, soon, s.t * dl / s.size) * ease(9.0, 5.0, length(s.at));
    // (who it is comes from which room it is, rounded: there are many ways through the mirrors to the same room, and the last digit is another
    // one on each of them. None of the 120 is near to where it would be rounded the other way)
    return being(float2(dot(off, x), dot(off, y)) / s.size, W[10].w + frac(k * 0.4166667), 0.35, loud, k + 0.5 * round(6.0 * g.x), Now) * near_;
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    s.dist = 1e4;
    float k = exp(W[8].w), pix = pixel();
    float3 mid = W[8].xyz / WIDE, o = mid + (r.o / WIDE - mid) * k, d = r.d * k;
    float dl = k, far = min(to, 1e8) / WIDE;
    float4x4 T = { W[0], W[1], W[2], W[3] }, F = mul(N, T);
    float4 a = mul(F, float4(2.0 * o, dot(o, o) - 1.0)), b = mul(F, float4(2.0 * d, 2.0 * dot(o, d))), c = mul(F, float4(0, 0, 0, k * k));
    float4x4 M = N;
    float4 g = ROOM;
    // ---- which piece the eye is in
    [loop] for (int i = min((int)FrameNo, 0); i < 18; i++) {
        if (min(min(a.x, a.y), min(a.z, a.w)) >= 0.0) break;
        [unroll] for (int j = 0; j < 4; j++) {
            if (a[j] < 0.0) {
                float4 v = 2.0 * G[j], m = M[j];
                a -= v * a[j]; b -= v * b[j]; c -= v * c[j];
                M -= float4x4(v.x * m, v.y * m, v.z * m, v.w * m);
                if (j == 3) g -= 2.0 * dot(g, m) * m;
            }
        }
    }
    float3 col = 0, left = 1.0, best = o + d * 40.0;
    float t = 0.0, most = 0.004, kr = ring(g);
    float3 tone = voiceOf(kr);
    float loud = loudOf(kr);
    float4 last = 0;
    bool out_ = false, outside = false;
    float3 up = upAt();
    float invD2 = 1.0 / (dl * dl), fine = ease(0.0, 0.3, W[22].z), alone = ease(0.56, 0.64, W[22].z);
    // the way along the ray as an angle: on the sphere it is a circle, and one goes along it evenly
    float od = dot(o, d), dd = dl * dl, root = sqrt(max(dd * (1.0 + dot(o, o)) - od * od, 1e-12)), turn_ = 2.0 * atan2(od, root);
    Singer who = singerAt(g, T, o, d, invD2);
    [loop] for (int n = 0; n < 96; n++) {
        // ---- the next mirror
        float4 D = b * b - 4.0 * a * c, den = sqrt(max(D, 0.0)) - b;
        float4 tau = (D >= 0.0 && den > 1e-7) ? 2.0 * a / den : 1e9;
        tau = last > 0.5 ? (c < -1e-9 ? -b / c : 1e9) : tau;
        float dt = min(min(tau.x, tau.y), min(tau.z, tau.w));
        float4 e = tau.x <= dt ? float4(1, 0, 0, 0) : tau.y <= dt ? float4(0, 1, 0, 0) : tau.z <= dt ? float4(0, 0, 1, 0) : float4(0, 0, 0, 1);
        bool end = dt > 1e8 || t + dt > far;
        float stay = end ? (far > 1e6 ? 1e6 : far - t) : dt;
        // ---- the light in this room
        float st = min(stay, 4.0);
        float3 pm = o + d * (t + st * 0.5);
        // (a room glows from its middle)
        float by = 1.0 / (1.0 + dot(pm, pm)), len = 2.0 * dl * st * by, glow = len * ease(0.93, 0.995, dot(NEAR[3], max(a + (b + c * st * 0.5) * st * 0.5, 0.0)) * by);
        // (looked at in one place alone it jumps wherever a wall begins to cut the way in two. Once all of it draws together in the dark one would see that)
        [branch] if (fine > 0.0) {
            float4 x = st * float4(0.0694318, 0.3300095, 0.6699905, 0.9305682), y = t + x, z = 1.0 / (1.0 + dot(o, o) + (2.0 * dot(o, d) + dl * dl * y) * y);
            float4 q = saturate(((dot(NEAR[3], a) + (dot(NEAR[3], b) + dot(NEAR[3], c) * x) * x) * z - 0.93) / 0.065);
            z *= 2.0 * dl * st * float4(0.1739274, 0.3260726, 0.3260726, 0.1739274);
            len = lerp(len, dot(z, 1.0), fine);
            glow = lerp(glow, dot(z, q * q * (3.0 - 2.0 * q)), fine);
        }
        float fill = W[10].z * (0.012 + 0.75 * loud * loud) * glow;
        col += left * tone * fill * 0.8;
        left *= exp(-len * 0.42 - fill * 0.6);
        if (who.t > t && who.t <= t + stay) col += left * singerCol(who, g, o, d, dl, kr, loud, up) * (0.55 + 1.2 * loud);
        // ---- once they are one, the lines shine by themselves. Painted on the walls they would end wherever a wall bends away from the eye
        [branch] if (alone > 0.0) {
            float end_ = 2.0 * atan2(dd * (t + (end ? 1e4 : stay)) + od, root), half_ = (end_ - turn_) * 0.5, m0 = (end_ + turn_) * 0.5;
            turn_ = end_;
            // how far it is from both mirrors: A + B cos + C sin of the angle from the middle of this piece of the way
            float2 b0 = b.xy - 2.0 * c.xy * t, a0 = a.xy + (c.xy * t - b.xy) * t;
            float2 k1 = (a0 * dd - b0 * od + c.xy * od * od / dd) / (root * root), k2 = (b0 - 2.0 * c.xy * od / dd) / root, k3 = c.xy / dd;
            float sm, cm; sincos(m0, sm, cm);
            float2 A = (k1 + k3) * 0.5, u1 = (k1 - k3) * 0.5, u2 = k2 * 0.5, B = u1 * cm + u2 * sm, C = u2 * cm - u1 * sm;
            // where it is nearest to the line (if it comes near at all)
            float speed = dl / root;
            [branch] if (sqrt(two(A + B, A + B)) < half_ * speed + 0.16) {
                float2 X, V; float x = 0.0, vv, uv;
                [unroll] for (int j = 0; j < 4; j++) {
                    float s, k; sincos(x, s, k);
                    X = A + B * k + C * s; V = C * k - B * s;
                    uv = two(X, V); vv = max(two(V, V) + max(two(X, A - X), 0.0), 1e-9);
                    if (j < 3) x = clamp(x - uv / vv, -half_, half_);
                }
                float at_ = (root * tan(clamp((m0 + x) * 0.5, -1.57, 1.57)) - od) / dd, P = 1.0 / (1.0 + dot(o, o) + (2.0 * od + dd * at_) * at_);
                float steep = sqrt(vv), rho = max(two(X, X) - uv * uv / vv, 0.0), wl = max(0.0026, 1.6 * pix * (Came / WIDE + at_ * Apart) * dl * P);
                float2 way = steep * (float2(-half_, half_) - x) + uv / steep;
                // (not right at the eye: one of them would light up everything)
                float shine = alone * W[9].x * 1.6 * ease(0.0, 1.2, at_ * dl * P * 2.0) * speed / steep * (0.0026 / wl * lineOf(way, rho + wl * wl, wl * wl) + 0.030 * lineOf(way, rho + 0.023 * 0.023, 0.023 * 0.023));
                float3 add = shine * W[10].y * (lch(0.93, 0.07, 0.17) * 0.30 + tone * 0.6) * (0.35 + 2.2 * loud), here = o + d * at_;
                if (shine > 0.03) add += waves(here, P) * shine * 1.5;
                col += left * add;
                float seen_ = luma(left * add);
                if (seen_ > most) { most = seen_; best = here; }
                left *= exp(-min(shine, 3.0) * (0.9 - tone * 0.45));
            }
        }
        if (end) { out_ = far > 1e6; break; }
        t += dt;
        a = max(a + (b + c * dt) * dt, 0.0) * (1.0 - e);
        b += 2.0 * c * dt;
        // ---- the wall
        float3 p = o + d * t;
        float inv_ = 1.0 / (1.0 + dot(p, p));
        // (walls right at the eye would be nothing but glare, and whoever flies through one after the other would see them flash)
        float bj = dot(b, e), shows = dot(W[9], e) * ease(0.0, 0.5, t * dl * inv_ * 2.0) * (e.w > 0.5 ? 1.0 : 1.0 - alone);
        float4 m = mul(e, M);
        if (shows > 0.004) {
            float4 X = a * inv_, ed = mul(e, EDGE), q = X * ed + (ed < 0.5) * 9.0;
            float edge = min(min(q.x, q.y), min(q.z, q.w));
            float co = saturate(abs(bj) / (2.0 * dl)), f = 2.0 * pix * (Came / WIDE + t * Apart) * dl * inv_, fw = f / max(co, 0.10);
            // seams of light
            float w = 0.0026, we = max(w, 0.8 * lerp(f, fw, 0.4));
            float seam = exp(-sq(edge / we)) * w / we + 0.030 * exp(-edge / 0.016);
            // the skin: a soap film, and a window that can open
            float hole = W[11].w * lerp(0.42, 0.26, e.x);
            float there = 1.0, ring_ = 0.0;
            if (hole > 0.001) {
                float mid_ = acos(saturate(dot(e.x + e.z > 0.5 ? NEAR[1] : NEAR[2], X)));
                float rim = mid_ - hole;
                there = smoothstep(-fw, fw, rim);
                float rw = max(0.007, fw);
                ring_ = exp(-sq(rim / rw)) * (0.007 / rw);
            }
            float3 add = seam * W[10].y * (lch(0.93, 0.07, 0.17) * 0.30 + tone * 0.6) * (0.35 + 2.2 * loud) + ring_ * tone * 1.5;
            // (what is left of a seam further away from it is too faint for the colours of a film)
            float3 so = 0.5; float fr = 0.0, line_ = 0.0;
            if (there > 0.0 || seam > 0.03) {
                float2 uv = e.x > 0.5 ? X.zw : e.y > 0.5 ? X.wx : X.xy;
                float lod = log2(max(fw * 512.0 * 2.2, 1e-3));
                float4 sk = Skin.SampleLevel(Wrap, uv * 2.2 + float2(0.013, 0.021) * Now + 0.31 * e.yz, lod);
                so = film(0.32 + 0.26 * sk.x + 0.9 * edge + 0.05 * sin(Now * 0.4 + kr), co);
                if (there > 0.0) {
                    fr = 0.045 + 0.60 * pow(1.0 - co, 4.0);
                    float4 mw = mul(m, T);
                    float3 nn = mw.xyz + mw.w * p, rf = reflect(r.d, nn);
                    // (what is mirrored in it: a large soft light above, a blue one below, small sharp ones all around)
                    float3 lights = sky(rf) + lch(0.93, 0.09, 0.12) * 3.0 * ease(0.78, 0.97, dot(rf, normalize(float3(0.4, 0.8, -0.45)))) + lch(0.72, 0.15, 0.68) * 2.4 * ease(0.70, 0.98, dot(rf, normalize(float3(-0.5, -0.75, 0.3))));
                    float3 ax = abs(rf); ax = ax.x > ax.y && ax.x > ax.z ? ax.xyz : ax.y > ax.z ? ax.yzx : ax.zxy;
                    lights += 14.0 * exp(-dot(ax.yz - 0.33, ax.yz - 0.33) * 300.0);
                    line_ = ease(0.44, 0.56, sk.x);
                    add += there * (so * lights * fr * 0.9 + tone * line_ * (0.004 + 0.20 * loud * loud));
                }
                add += waves(p, inv_) * (0.10 * there + seam * 1.5);
            }
            add *= shows;
            col += left * add;
            float seen_ = luma(left * add) + 0.02 * shows * luma(left);
            if (seen_ > most) { most = seen_; best = p; }
            float thick = saturate(shows * (there * (0.16 + 0.30 * fr + 0.25 * line_) + saturate(seam) * 0.8));
            if (thick > 0.0) left *= 1.0 - thick * (1.12 - so * 0.4 - tone * 0.5);
        }
        // ---- through the mirror
        float4 v = 2.0 * mul(e, G);
        b -= v * bj; c -= v * dot(c, e);
        if (e.w > 0.5) {
            g -= 2.0 * dot(g, m) * m;
            kr = ring(g); tone = voiceOf(kr); loud = loudOf(kr);
            who = singerAt(g, T, o, d, invD2);
        }
        M -= float4x4(v.x * m, v.y * m, v.z * m, v.w * m);
        last = e;
        if (max3(left) < 0.02) break;
    }
    if (out_) {
        col += left * sky(r.d);
        float away = ease(0.9, 2.4, length(o)) * saturate(1.0 - W[22].z * 5.0) * (1.0 - W[10].x);
        if (away > 0.0) {
            float3 add = left * beyond(r.d) * away;
            col += add;
            outside = luma(add) > most * 0.6;
        }
    }
    else if (to < 1e8 && max3(left) >= 0.02) s.left = left;
    s.col = col;
    // where the clearest of all these walls was in the last picture
    float3 pw = wasAt(best);
    s.was = outside ? skyWas(r.d) : pointWas((mid + (pw - mid) * exp(-W[22].x)) * WIDE);
    return s;
}
#include "lib/entry.hlsli"
