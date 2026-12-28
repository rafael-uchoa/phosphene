//! cs_player cs_5_0
//! ps_world ps_5_0
// ROOMS, and the space they are in. Every room is a cube, and every door leads into another one. How many of them meet around an
// edge is up to the wheel: four, and space is flat; more, and there is more space than there should be, rooms without number;
// three, and there are only eight rooms, and whoever looks far enough ahead sees the back of their own head.
//
// Inside of a room straight lines are straight (Klein's picture of curved space); at a door they are bent over into the next one.
// In the middle of every room hangs a carved ball with a light in it.
// W0: how much space is curved (-1/3 .. 0 .. 1), the same as the kink at a door, how bright the lamp is, how thick the air is
// W1: the ball: how large, 1: it is a door by now, how closed space is, how large it was in the last picture
// W4..: how its three shells are turned   W44..: and how they were in the last picture
// W8..: where I was, ever longer ago   W20..: where the other one was   W32..: how many doors I had come through by then, along each axis
// W3: doors one has just come through (it fades)
// Me.ext[0]: how space was curved in the last picture (xy) and is in this one (zw)   Me.ext[1]: how many doors one has come through
#define NO_CONE
#define CURVED
#define OWN_STEP
#define OWN_GAZE
#include "lib/seen.hlsli"
#include "lib/being.hlsli"
#include "lib/carve.hlsli"
#define FAR 160.0
#define H 4.0
#define Bend W[0].x
#define Kink W[0].y
#define Curve (Bend / (H * H))
#define ECHO 12

#define Ball W[1].x
#define SHELL 1.75

static bool Bare = false;    // without the ball: it belongs to another place by now, or it is too far away to be carved
float room(float3 x) {
    float3 a = abs(x);
    float m = max3(a);
    float2 q = a.x >= a.y && a.x >= a.z ? a.yz : a.y >= a.z ? a.xz : a.xy;
    // a round hole in every wall; its rim is thick, and soft
    float hole = pow(pow(q.x, 3.0) + pow(q.y, 3.0), 1.0 / 3.0);
    float d = smax(3.50 - m, 2.45 - hole, 0.55);
    // a bead, all the way round
    return smin(d, length(float2(hole - 3.05, m - 3.44)) - 0.12, 0.10);
}
float3 shell(int k, float3 x) { return qinv(W[4 + k], x); }
float ball(float3 x) {
    float l = length(x), r = Ball;
    if (Bare) return 1e9;
    if (l > r * 1.3) return l - r * 1.06;
    float d = carved(0, shell(0, x), l, r);
    d = min(d, carved(1, shell(1, x), l, r / SHELL));
    d = min(d, carved(2, shell(2, x), l, r / (SHELL * SHELL)));
    return min(d, l - r * 0.13);
}
float map(float3 x) { return min(room(x), ball(x)); }
#include "lib/march.hlsli"

#define AFTER
static bool Once = false;
void after(inout Player m, float3 from, bool fresh) {
    if (!Once) m.ext[0] = fresh ? W[0].xyxy : float4(m.ext[0].zw, W[0].xy);
    Once = true;
}

// ---- from steps one takes to numbers in the picture, and back. Both are the same where space is flat
float3 toPicture(float3 x, float3 v) {
    float r2 = dot(x, x), g = sqrt(max(1.0 + Curve * r2, 1e-3));
    return g * (v + (g - 1.0) * x * dot(x, v) / max(r2, 1e-6));
}
float3 toSteps(float3 x, float3 d, float curve) {
    float r2 = dot(x, x), g = sqrt(max(1.0 + curve * r2, 1e-3));
    return (d - (1.0 - 1.0 / g) * x * dot(x, d) / max(r2, 1e-6)) / g;
}
float3 toSteps(float3 x, float3 d) { return toSteps(x, d, Curve); }
// through the door of wall `a`: into the numbers of the next room, for a place and for directions there
float3 nextRoom(float3 x, int a, float s, inout float3 v0, inout float3 v1, inout float3 v2) {
    float k = Bend;
    float3 f = 1.0; f[a] = s; x *= f;
    float xa = x[a], D = (1.0 - k) + 2.0 * k * xa / H, N = (1.0 - k) * xa - 2.0 * H;
    float3 y = x * (1.0 + k) / D; y[a] = N / D;
    float3 e = 0; e[a] = 1.0;
    float3 along = -x * (1.0 + k) * (2.0 * k / H) / (D * D); along[a] = ((1.0 - k) * D - N * 2.0 * k / H) / (D * D);
    float side = (1.0 + k) / D;
    v0 *= f; v1 *= f; v2 *= f;
    v0 = (v0 * side) * (1.0 - e) + along * v0[a];
    v1 = (v1 * side) * (1.0 - e) + along * v1[a];
    v2 = (v2 * side) * (1.0 - e) + along * v2[a];
    v0 *= f; v1 *= f; v2 *= f;
    return y * f;
}
float4 carry(float3 x, float4 rot, int a, float s, out float3 y) {
    float3 i = toPicture(x, qrot(rot, float3(1, 0, 0))), j = toPicture(x, qrot(rot, float3(0, 1, 0))), k = toPicture(x, qrot(rot, float3(0, 0, 1)));
    y = nextRoom(x, a, s, i, j, k);
    i = normalize(toSteps(y, i)); j = normalize(toSteps(y, j)); k = normalize(toSteps(y, k));
    return qfrom(i, j, k);
}
void step1(inout Player m, float dt) {
    float3 x = m.pos.xyz, v = m.vel.xyz;
    float3 w = qrot(m.rot, float3(S1.x, S1.y, S1.z));
    float l = length(w);
    w *= S2.x * S1.w / max(l, 1.0);
    float fast = length(w);
    if (fast > 0.01) {
        // nobody means to fly into a wall: one is led to the door next to it
        float3 dir = w / fast, a = abs(dir), e = a.x >= a.y && a.x >= a.z ? float3(1, 0, 0) : a.y >= a.z ? float3(0, 1, 0) : float3(0, 0, 1);
        float3 q = x * (1.0 - e);
        float off = pow(pow(abs(q.x), 3.0) + pow(abs(q.y), 3.0) + pow(abs(q.z), 3.0), 1.0 / 3.0);
        float to = dot(x, e) * sign(dot(dir, e));               // how near one is to the wall one flies to
        w -= q / max(length(q), 1e-3) * fast * 1.1 * smoothstep(1.55, 2.7, off) * smoothstep(-1.5, 2.2, to) * dot(a, e);
        // and around the ball in the middle, not through it
        float b = length(x), along = dot(x, dir);
        float3 beside = x - dir * along;
        beside = normalize(beside + 0.02 * float3(dir.y, dir.z, dir.x));
        if (W[1].y < 0.5 && along < 0.3) w += beside * fast * 1.2 * smoothstep(1.9, 0.85, b) * smoothstep(1.0, 0.45, length(x - dir * along));
    }
    v += (w - v) * (1.0 - exp(-(l > 0.01 ? S2.y : S2.z) * dt));
    // (its light is hot, or so it feels: whoever drifts there without wanting to is pushed away softly)
    float core = length(x);
    if (W[1].y < 0.5 && core < 0.95) v += x / max(core, 1e-3) * (0.95 - core) * 40.0 * dt;
    float d = room(x);
    if (d < S2.w + 0.25) {
        float3 n = normal(x, 0.03);
        v -= n * min(dot(v, n), 0.0) * saturate((S2.w + 0.25 - d) * 5.0);
        if (d < S2.w) x += n * (S2.w - d) * (1.0 - exp(-20.0 * dt));
    }
    float3 go = toPicture(x, v) * dt, y = x + go;
    if (dot(go, go) > 1e-12) {
        // straight on is straight on, however space is bent: what turns is the way we write it down
        float4 q = qarc(normalize(toSteps(x, go)), normalize(toSteps(y, go)));
        m.rot = normalize(qmul(q, m.rot));
        v = qrot(q, v);
    }
    [unroll] for (int a = 0; a < 3; a++) {
        if (abs(y[a]) > H) {
            float s = sign(y[a]);
            float3 z, z2;
            float4 r = carry(y, m.rot, a, s, z);
            v = qrot(r, qinv(m.rot, v));
            m.wasRot = carry(m.was.xyz, m.wasRot, a, s, z2);
            m.was.xyz = z2;
            m.rot = r; y = z;
            m.ext[1][a] += s;
        }
    }
    m.pos.xyz = y;
    m.vel.xyz = v;
    m.up.w = d;
}


// What gets out of the ball in a direction: a lace of light, thin and bright. foot: how wide a pixel is there, as an angle
float band(float x, float w, float b) { return saturate((w - abs(x)) / b + 0.5) * saturate(w / b + 0.5); }
float3 thrown(float3 n, float foot) {
    float3 q = fold5(shell(0, n));
    float s5 = dot(q, float3(-0.6022020, 0.7961193, 0.0595547)), s3 = dot(q, float3(0.8352529, -0.5476473, 0.0493466));
    float a5 = sqrt(max(2.0 - 2.0 * dot(q, float3(0.5257311, 0.0, 0.8506508)), 0.0)), a2 = sqrt(max(2.0 - 2.0 * q.z, 0.0));
    float ar = dot(q, float3(0.8506508, -0.5257311, 0.0));
    float b = 0.007 + foot;
    float k = saturate((-0.150 - s5) / b + 0.5);                              // a star
    k += band(s5 + 0.085, 0.011, b) + band(a5 - 0.085, 0.006, b) * 0.7;       // a thinner one around it, a ring in it
    k += saturate((-0.055 - s3) / b + 0.5);                                   // three points
    k += band(a2 - 0.060, 0.007, b) + saturate((0.022 - a2) / b + 0.5);       // an eyelet where they meet
    k += band(ar, 0.004, b) * step(0.075, a2);                                // and a thread that ties them together
    float inner = smoothstep(0.10, -0.10, cutLeaf(shell(1, n), 1.0));
    return float3(k, k, k) * (0.70 + 0.30 * inner) + 0.10;
}
// ---- In every room there is somebody: I, a little while ago, and the other one. Which of my echoes is mine to see in a room must not
// change when I go through a door myself, or all of them would jump. So each of them is so many doors away from me, and stays that: it
// goes all my ways after me, from room to room, later the more doors there are between us.
static float3 Cell = 0.0;       // which room this is, counted from the one the eye is in, door by door along each axis
float doors(float3 v) { return abs(v.x) + abs(v.y) + abs(v.z); }
float3 passed() { return Through ? W[32].xyz : Me[0].ext[1].xyz; }
float3 since(int a) { return passed() - W[32 + a].xyz; }
// The other one: in the room next door it does what it does in here, in every further one a little later. w: how bright
float4 other() {
    if (doors(Cell) < 0.5) return float4(Guide[0].xyz, 1.0);
    float a = clamp(doors(Cell + W[3].xyz + passed() - W[32].xyz) - 1.0, 0.0, ECHO - 1.01), k = floor(a);
    return lerp(W[20 + (int)k], W[21 + (int)k], a - k);
}
// the light in here depends on how space is: peach where it is flat, a green lagoon where it has no end, and where it closes, night
float mood() { return 0.38 * ease(0.0, -0.33, Bend) - 0.44 * ease(0.02, 0.85, Bend); }
float3 mist(float3 d) { return lch(0.40 - 0.10 * ease(0.02, 0.85, Bend), 0.14, 0.93 + 0.08 * d.y + 0.05 * d.x + mood()); }
float3 walls(float3 p, float3 n, float3 d, float far, float foot, int rooms) {
    float3 a = abs(p);
    float m = max3(a), turn_ = far * 0.011 + mood(), dusk = 1.0 - 0.30 * ease(0.02, 0.85, Bend);
    float2 q = a.x >= a.y && a.x >= a.z ? a.yz : a.y >= a.z ? a.xz : a.xy;
    float hole = pow(pow(q.x, 3.0) + pow(q.y, 3.0), 1.0 / 3.0);
    float ao = open(p, n, 1.6);
    // (the walls are ivory, and somebody has carved them, smaller and smaller)
    float4 more = closer(p, n, n, d, far, foot, 3.4, 0.0);
    n = lean(n, more.xyz, 0.45);
    float3 base = lch(0.90 + 0.055 * more.w, 0.035 + 0.045 * abs(more.w), 0.12 + turn_ + 0.16 * more.w);
    float ld = length(p);
    float3 l = -p / ld, c;
    // (for whoever rushes past close to a wall the lace melts until the wall is as bright as what lies behind the doors, or it would flash)
    float past = rush(d, n, far);
    c = lerp(thrown(-l, foot / ld + 0.10 * past), 0.28, past) * lch(0.95, 0.10, 0.20 + turn_) * (saturate(dot(n, l)) * 0.90 + 0.10) * 26.0 / (3.0 + ld * ld) * W[0].z;
    // evening, from everywhere: blue from one side, rose from the other
    float side = 0.5 + 0.5 * dot(n, normalize(float3(0.55, 0.9, -0.35)));
    c += mixlab(lch(0.40, 0.15, 0.76 + turn_), lch(0.66, 0.155, 0.97 + turn_), side) * (0.08 + 0.66 * ao) * dusk;
    c *= base;
    // light from behind the rims
    int ax = a.x >= m ? 0 : a.y >= m ? 1 : 2;
    float beat = 0.65 + 0.7 * env(3 + ax);
    float3 rc = lch(0.82, 0.12, 0.50 + 0.07 * ax + far * 0.004 - 0.9 * mood());
    c += rc * base * exp(-abs(hole - 2.96) * 3.4) * 0.42 * beat;
    c += rc * exp(-sq((hole - 2.96) / (0.013 + foot * 0.7))) * (0.013 / (0.013 + foot * 0.7)) * 1.7 * beat;
    float4 lamp = other();
    c += base * lampFrom(lamp.xyz, p, n) * lamp.w;
    if (rooms < 7) {
        // (these walls are bright. A voice that made them brighter still would be a flash, and in here every wall is close: it colours them)
        float3 v = rings(p, 0.35);
        c = lerp(c, v * luma(c) / max(luma(v), 1e-4), 0.75 * saturate(max3(v) * 1.8)) + v * 0.16;
    }
    return c;
}
float3 wood(float3 x, float3 n, float3 d, float far) {
    float l = length(x), r = Ball, up = dot(n, x / l);
    if (l < r * 0.16) return lch(0.98, 0.05, 0.20) * 7.0 * W[0].z;
    int k = l > r * 0.80 ? 0 : l > r * 0.46 ? 1 : 2;
    float gold;
    float3 v = -d, rf = reflect(d, n), a = turned(k, cut(k, shell(k, x), l) / l, 0.0, 0.004, gold), c;
    // ivory outside, with a line of gold along every edge; from within it is on fire
    float side = 0.5 + 0.5 * dot(n, normalize(float3(0.55, 0.9, -0.35)));
    c = a * mixlab(lch(0.44, 0.13, 0.78), lch(0.74, 0.12, 0.99), side) * (0.35 + 0.65 * saturate(up));
    c = lerp(c, lch(0.80, 0.15, 0.22) * (0.55 + 1.2 * pow(saturate(rf.y * 0.5 + 0.5), 3.0)), gold * saturate(up * 3.0));
    c += a * lch(0.94, 0.11, 0.18) * saturate(-up * 0.75 + 0.42) * lerp(1.2, 3.4, saturate(1.0 - l / r)) * W[0].z;
    c += lch(0.8, 0.10, 0.62) * pow(1.0 - saturate(dot(n, v)), 4.0) * 0.5;
    return c;
}
// How far apart two rays have got that left the eye one radian apart: their distance where space is flat, more where there is
// more room, and nothing at all where all of them meet again. M: where on the first straight line one is
float apart(float4 M, float t, float3 x0, float3 d0) {
    float num = M.x * t + M.y, den = M.z * t + M.w;
    float3 P = den * x0 + num * d0;
    return abs(num) / sqrt(max(den * den + Curve * dot(P, P), 1e-5));
}
static float Focus = 0.0, Flower = 0.0;
// Whoever is met on the way through the rooms. On the way it is only noted down who is where: what they look like comes afterwards, once.
// Within the loops it would be the dearest thing in here, even where nobody is
static int Met = 0;
static float4 Who[16];      // xy: where on it   z: how bright an echo is (-1: one that becomes a flower, -2: the other light)   w: how much of it one sees
void note(float3 off, float3 d, float size, float z, float w) {
    float3 x = normalize(cross(float3(0, 1, 0), d) + float3(1e-4, 0, 0)), y = cross(d, x);
    Who[min(Met, 15)] = float4(dot(off, x) / size, dot(off, y) / size, z, w);
    Met++;
}
// (whoever is somewhere else by now may be behind the walls. From there one would see nothing that makes sense)
float3 inside(float3 x) { return Through ? x * min(1.0, 3.9 / max(max3(abs(x)), 1e-3)) : x; }
void guests(inout float left, float3 o, float3 d, float end, float far, int n, float4 M, float3 x0, float3 d0) {
    if (n >= ECHO) return;
    float shut = W[1].z;
    // (the echo that is as many doors away as this room; but one of its neighbours may still be here, or already. In closed space there
    // are ways that lead back, and in the end all of them do: there it is as many doors as the light has come through)
    bool closed = shut >= 1.0, odd = closed || abs(doors(Cell) - n) > 0.5;
    int last = closed ? n : min(n + 1, ECHO - 1);
    [loop] for (int a = max(closed ? n : n - 1, 1); a <= last; a++) {
        const float size = 0.85;
        float much = (odd ? a == n : abs(doors(Cell + since(a)) - a) < 0.5) ? 1.0 - shut : 0.0;
        if (a == n) much += shut;
        if (much <= 0.0) continue;
        float3 at = lerp(W[8 + a].xyz, eyeAt(), shut);
        float t = dot(at - o, d), tc = clamp(t, 0.0, end), focus = 0.0, bright = 1.6 * W[8 + a].w * much;
        float3 off = o + d * t - at, by = o + d * tc - at;
        // all ways from here meet there again: one sees oneself in every direction, and is a flower as large as the sky
        [branch] if (far >= 4.0 && dot(by, by) < sq(1.5 * size)) focus = ease(1.6, 0.4, apart(M, tc, x0, d0) / size) * saturate(1.5 - length(by) / size);
        [branch] if (t >= 0.02 && t <= end && dot(off, off) <= size * size && bright > 0.0)
            note(off, d, size, focus > 0.0 ? -1.0 : bright, left * exp(-(far + tc) * W[0].w) * (focus > 0.0 ? (1.0 - focus) * bright : 1.0));
        Flower += left * focus;
        left *= 1.0 - focus;
        Focus = max(Focus, focus);
    }
    // (in this room it is drawn afterwards, sharper than this. And once one has left, it has left as well)
    if (n > 0) {
        float4 at = other();
        float t = dot(at.xyz - o, d), much = at.w * Guide[1].w;
        float3 off = o + d * t - at.xyz;
        [branch] if (t >= 0.02 && t <= end && dot(off, off) <= sq(Guide[0].w) && much > 0.0) note(off, d, Guide[0].w, -2.0, left * much * exp(-max(far + t - 6.0, 0.0) * W[0].w));
    }
}
float3 faces(float3 d0) {
    float3 col = 0;
    [loop] for (int i = 0; i < min(Met, 16); i++) {
        float4 w = Who[i];
        bool guide = w.z < -1.5;
        float3 c = being(w.xy, guide ? Guide[1].x : W[2].x, guide ? Guide[1].y : W[2].y, guide ? Guide[1].z : W[2].z, guide ? 1.0 : 3.0, Now);
        if (w.z > 0.0) { c *= w.z; c /= 1.0 + max3(c) * 0.25; }
        col += c * w.w;
    }
    [branch] if (Flower > 0.0) {
        float3 e = abs(d0);
        float2 q = e.x > e.y && e.x > e.z ? d0.yz / (1.0 + e.x) : e.y > e.z ? d0.xz / (1.0 + e.y) : d0.xy / (1.0 + e.z);
        col += Flower * mandala(q * 1.35, W[2].x, W[2].y, W[2].z, Now);
    }
    return col;
}
Seen look(Ray r, float from, float to, float2 px) {
    Seen s;
    s.left = 0;
    float3 x0 = inside(r.o), d = normalize(toPicture(x0, r.d)), d0 = d, o = x0;
    float4 M = float4(1, 0, 0, 1);          // where on the first straight line one is: (x t + y) / (z t + w)
    // From this room back into the one the eye is in, through all of the doors, the way space was in the last picture: whoever bends it
    // sees everything behind the next door swing around
    float4 Bx = float4(1, 0, 0, 0), By = float4(0, 1, 0, 0), Bz = float4(0, 0, 1, 0), Bw = float4(0, 0, 0, 1);
    float2 bent = Me[0].ext[0].xy;
    float t = 0.0, all_ = 0.0, end = 0.0, foot = 0.0, left = 1.0;
    float3 p = o;
    int n = 0, wall = 0, steps = 190;
    bool hit = false, turns = false, stopped = false;
    // (what is nearer is not to be seen: somebody else's ball is in the way)
    if (Through) t = from * length(toPicture(x0, r.d));
    // (the window one came in through. Then space is flat, and steps are steps)
    float stop = !Through && Door[0].x < 1.5 && to < 1e8 ? to * length(toPicture(x0, r.d)) : 1e9;
    Bare = W[1].y > 0.5;
    // One room after the other, and the steps within one in a loop of their own: so all rays that are worked on together go through their
    // doors together. If each did it whenever it gets there, the others would wait for it every time (that was twice as dear)
    [loop] for (; n <= 24 && all_ <= FAR && left >= 0.01 && steps > 0; n++) {
        float3 te = (H - o * (d < 0.0 ? -1.0 : 1.0)) / max(abs(d), 1e-6);
        end = min3(te);
        wall = te.x <= end ? 0 : te.y <= end ? 1 : 2;
        // (what one sees of this place from another one may begin some rooms further on)
        [loop] while (t < end && steps > 0) {
            steps--;
            p = o + d * t;
            float m = map(p);
            if (m < 0.0008 + 0.03 * pixel() * (all_ + t)) { hit = true; break; }
            [branch] if (m < 0.02 && m < 0.8 * pixel() * apart(M, t, x0, d0)) { hit = true; break; }
            t += m * 0.96;
            if (n == 0 && t >= stop && stop < end + 0.01) { stopped = true; break; }
        }
        if (hit || stopped || t < end) break;
        // ---- through the door
        [branch] if (!Through || all_ + end > from) guests(left, o, d, end, all_, n, M, x0, d0);
        float3 e = float3(wall == 0, wall == 1, wall == 2);
        p = o + d * end;
        float over_ = t - end, da = abs(dot(d, e)), g = Kink * da / H;
        d -= Kink * (p / H) * da * (1.0 - e);
        float l = length(d);
        float4 T = float4((1.0 - g * end) / l, end, -g / l, 1.0);
        M = float4(M.x * T.x + M.y * T.z, M.x * T.y + M.y * T.w, M.z * T.x + M.w * T.z, M.z * T.y + M.w * T.w);
        M /= max(abs(M.z) + abs(M.w), 1e-6);
        d /= l;
        o = p * (1.0 - 2.0 * e);
        float sH = H * sign(dot(p, e));
        float4 Ba = Bx * e.x + By * e.y + Bz * e.z, Bn = Ba * (1.0 - bent.y) - Bw * (bent.y / sH);
        Bw = Ba * sH * (2.0 - bent.y) + Bw * (1.0 - bent.y);
        Bx = lerp(Bx, Bn, e.x); By = lerp(By, Bn, e.y); Bz = lerp(Bz, Bn, e.z);
        Cell += e * sign(dot(p, e));
        all_ += end;
        t = Through && all_ < from ? over_ : 0.0;
        Bare = false;
    }
    if (hit || stopped) guests(left, o, d, stopped ? stop : t, all_, n, M, x0, d0);
    float3 col = faces(d0);
    if (stopped) {
        s.col = col; s.left = left; s.dist = stop; s.was = skyWas(r.d);
        return s;
    }
    float3 far_ = mist(r.d);
    if (hit) {
        float far = all_ + t;
        foot = pixel() * min(apart(M, t, x0, d0), 60.0);
        float3 nn = normal(p, 0.002 + foot * 0.8);
        turns = ball(p) < room(p);
        float3 c = turns ? wood(p, nn, d, far) : walls(p, nn, d, far, foot, n);
        if (Through && OutOfBall && n == 0) c += ember((t - from * length(toPicture(x0, r.d))) / (Door[0].y * length(Gate[0].xyz)));
        col += left * lerp(far_, c, exp(-far * W[0].w));
        all_ += t;
    } else col += left * far_;
    s.col = col;
    s.dist = max(all_, 0.05);
    // ---- where it stood in the last picture: on the first straight line, seen from where the eye was
    float num = M.x * t + M.y, den = M.z * t + M.w;
    float3 was = Me[0].was.xyz;
    if (Focus > 0.5) s.was = skyWas(r.d);
    else if (Through) {
        // (in between there is another space. How the direction has changed since then is the same in both, nearly)
        was = inside(over(was));
        s.was = skyWas(normalize(r.d + normalize(toSteps(was, den * (x0 - was) + num * d0)) - normalize(toSteps(x0, d0))));
    } else {
        p = o + d * t;
        if (turns) {
            // (it has also grown)
            float l = length(p);
            int k = l > Ball * 0.80 ? 0 : l > Ball * 0.46 ? 1 : 2;
            p = qrot(W[44 + k], shell(k, p)) * (W[1].w / Ball);
        }
        float4 P = Bx * p.x + By * p.y + Bz * p.z + Bw;
        s.was = dirWas(normalize(toSteps(was, P.xyz - P.w * was, bent.x / (H * H))));
    }
    return s;
}
#include "lib/entry.hlsli"
