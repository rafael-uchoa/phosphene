// What the game calls. The place itself has defined by now:
//   float map(float3 p)                              how far the nearest surface is
//   Seen  look(Ray r, float from, float to, float2 px)   what one sees along a ray; from `to` on it is in another place
// and maybe
//   #define NO_CONE                                  rays are not straight here
//   #define OWN_STEP / void step1(inout Player m, float dt)   its own way to move
//   #define FLOW / float3 flow(Player m)             what carries one along

//   #define PREPARE / void prepare(Player m)         before anything else, everywhere: whatever `map` needs to know of whoever looks

#ifndef FAR
#define FAR 200.0
#endif
#ifndef PREPARE
void prepare(Player m) {}
#endif
#ifndef AFTER
void after(inout Player m, float3 from, bool fresh) {}   // keeps whatever else the place wants to know of its guest
#endif

// ---- the picture
struct Sheet {
    float4 col : SV_Target0;
    float2 mov : SV_Target1;
    float dist : SV_Target2;
};
Sheet ps_world(float4 sv : SV_Position) {
    Ray r;
    Sheet o;
    float from = 0.0, to = 1e9, gone = 0.0, rim = 0.0;
    float3 left = 1.0;
    Dither = ign(sv.xy);
    prepare(Me[0]);
    if (Through) {
        float4 a = RayA[uint2(sv.xy)];
        if (a.w <= 0.0) discard;
        gone = a.w;
        r.o = over(a.xyz);
        r.d = normalize(overDir(RayB[uint2(sv.xy)].xyz));
        left = RayC[uint2(sv.xy)].rgb;
        OnBall = safe(a.xyz - Door[1].xyz);
        Came = gone * length(Gate[0].xyz);
        if (Mouth) Apart += 2.0 * gone / Door[0].y;
#ifndef NO_CONE
        from = Cone[uint2(sv.xy) >> 3];
#endif
        if (IntoBall) {
            // one looks into a ball that this place is in: from the rim of it to the other rim
            float3 q = r.o - over(Door[1].xyz);
            float R = Door[0].y * length(Gate[0].xyz), b = dot(q, r.d);
            to = -b + sqrt(max(b * b - dot(q, q) + R * R, 0.0));
        }
#ifdef CURVED
        if (OutOfBall) {
            // Straight on is not straight on out here, in the ball it is. But a moment ago one saw all of this as if the ball were not
            // there, and that is how it stays: from the eye on, and not from wherever the soft rim of the ball is for this pixel
            float3 e = eyeAt();
            rim = from = dot(r.o - e, r.d);
            r.o = e;
            Came = 0.0;
        }
#endif
    } else {
        r = eye(sv.xy);
#ifndef NO_CONE
        from = Cone[uint2(sv.xy) >> 3];
#endif
        if (Leaving) {
#ifdef CURVED
            Ray k = r;
            k.d = toPicture(r.o, r.d);
            Cross c = crossing(k);
#else
            Cross c = crossing(r);
#endif
            if (IntoBall) {
                // this place is drawn as if the ball were not there: whatever is in it will cover it
#ifdef CURVED
                float3 at = r.o + k.d * c.t;
                if (!c.past && c.t < 1e8) leave(sv.xy, at, normalize(toSteps(at, k.d)), 1.0, c.t);
#else
                if (!c.past && c.t < 1e8) leave(sv.xy, r.o + r.d * c.t, r.d, 1.0, c.t);
#endif
                if (c.past) leave(sv.xy, r.o, r.d, 1.0, 1e-3);
            } else if (Mouth) {
                if (!c.past) to = c.t;
                else {
                    // (inside of it already, for a picture or two: one is on the other side, and may look back)
                    float3 q = r.o - Door[1].xyz, n = normalize(q), e = n * (2.0 * Door[0].y - length(q)), d = reflect(r.d, n);
                    float b = dot(e, d), k = dot(e, e) - sq(Door[0].y);
                    if (b > 0.0 || b * b < k) {
                        leave(sv.xy, Door[1].xyz + e, d, 1.0, 1e-3);
                        o.col = 0; o.mov = 9; o.dist = 0;
                        return o;
                    }
                    b = dot(q, r.d);
                    from = -b + sqrt(max(b * b - dot(q, q) + sq(Door[0].y), 0.0));
                }
            } else if (!c.past) to = c.t;
            else if (c.t < 1e8) from = c.t;
            else {
                leave(sv.xy, r.o, r.d, 1.0, 1e-3);
                o.col = float4(0, 0, 0, 1);
                o.mov = 9;
                o.dist = 0;
                return o;
            }
        }
    }
    Onward = r.d;
    Seen s = look(r, from, to, sv.xy);
    if (Through && IntoBall && s.left.x > 0.5) discard;
    if (!Through && Mouth && to < 1e8) Onward = reflect(r.d, normalize(r.o + r.d * to - Door[1].xyz));
    if (!Through && to < 1e8 && max3(s.left) > 0.002) {
        leave(sv.xy, r.o + r.d * to, Onward, s.left, to);
        // (the other light goes ahead, and one can still see it behind the opening)
        if (!Mouth) s.dist = max(s.dist, to) + 60.0 * s.left.x;
    }
    // (what is not a number would stay in the picture for ever)
    float3 c = s.col * left;
    // (what is seen through an opening is added to what is there. What is in a ball covers it, little by little while the ball opens)
    o.col = float4(all(isfinite(c)) ? clamp(c, 0.0, 500.0) : 0.0, 0.0);
    if (Through && IntoBall) o.col *= Door[0].z, o.col.a = Door[0].z;
    // (water bends the light, in the last picture as much as in this one: what counts is how far the thing itself has moved)
    float2 here = pxUv(sv.xy);
    if (Through && Door[0].x > 1.5 && Door[0].x < 2.5) here = placeNow(back(r.o + r.d * min(s.dist, 1e4)), here);
    float2 m = here - s.was;
    o.mov = s.was.x < -1.0 || !all(isfinite(m)) ? float2(9, 9) : m;
    // (and what is there is as large as it is here)
    o.dist = Through ? gone + max(s.dist - rim, 0.0) / length(Gate[0].xyz) : s.dist;
    return o;
}

// ---- how far eight by eight pixels can go together before anything is in their way
float ps_cone(float4 sv : SV_Position) : SV_Target0 {
#ifdef NO_CONE
    return 0.0;
#else
    prepare(Me[0]);
    Ray r;
    float wide, thick = 0.0, t = 0.0;       // none of them is further than `thick + wide * t` from the one in the middle
    if (Through) {
        // they come in through an opening, each of them at its own spot, and water bends each of them a little differently
        float3 a0 = 1e9, a1 = -1e9, b0 = 1e9, b1 = -1e9;
        [loop] for (int k = 0; k < 64; k++) {
            int3 at = int3((int2)sv.xy * 8 + int2(k & 7, k >> 3), 0);
            float4 a = RayA.Load(at);
            if (a.w > 0.0) {
                float3 b = safe(RayB.Load(at).xyz);
                a0 = min(a0, a.xyz); a1 = max(a1, a.xyz); b0 = min(b0, b); b1 = max(b1, b);
            }
        }
        if (a0.x > a1.x) discard;
        float s = length(Gate[0].xyz);
        r.o = over((a0 + a1) * 0.5);
        r.d = overDir((b0 + b1) * 0.5) / s;
        thick = length(a1 - a0) * 0.5 * s;
        wide = length(b1 - b0) * 0.5;
    } else {
        r.o = Me[0].pos.xyz;
        r.d = normalize(qrot(Me[0].rot, lensOut(fromUv(sv.xy * 8.0 / IRes))));
        // the corners are 4 * sqrt(2) pixels away, and the jitter moves them by half of one
        wide = pixel() * 6.6;
    }
    [loop] for (int i = 0; i < 40; i++) {
        float d = map(r.o + r.d * t) - thick - wide * t;
        if (d < 0.004 + 0.002 * t || t > FAR) break;
        t += d / (1.0 + wide);
    }
    return max(t * 0.995 - 0.02, 0.0);
#endif
}

// ---- whoever looks
RWStructuredBuffer<Player> You : register(u0);

// Cosine and sine of what the hand did in one picture. Not the chip's own ones, and no `asin` either: they are only nearly right, and
// whatever goes through them in every picture creeps on by itself when nobody touches anything (a third of a degree per second)
float2 bit(float a) { float b = a * a; return normalize(float2(1.0 - b * (0.5 - b * (1.0 / 24.0 - b / 720.0)), a * (1.0 - b * (1.0 / 6.0 - b / 120.0)))); }
float4 bitBy(float3 n, float a) { float2 k = bit(a * 0.5); return float4(n * k.y, k.x); }
// Turns the eye by what the hand did, and keeps the horizon level if there is one
void turn(inout Player m, float dt) {
    if (S3.w > 1.5) {
        float4 q = qmul(bitBy(float3(0, 1, 0), S0.x), qmul(bitBy(float3(1, 0, 0), -S0.y), bitBy(float3(0, 0, 1), -S0.z)));
        m.rot = normalize(qmul(m.rot, q));
        m.up.xyz = qrot(m.rot, float3(0, 1, 0));
        return;
    }
    float3 f = qrot(m.rot, float3(0, 0, 1)), u = m.up.xyz, r = cross(u, f);
    // looking straight up or down there is no "right": take the one from before
    r = dot(r, r) > 1e-4 ? normalize(r) : normalize(qrot(m.rot, float3(1, 0, 0)));
    float3 h = cross(r, u);
    // how far up one looks, as cosine and sine; nearly straight up or down is as far as it goes
    float2 p = normalize(float2(max(dot(f, h), 1e-4), dot(f, u))), k = bit(S0.y);
    p = float2(p.x * k.x - p.y * k.y, p.y * k.x + p.x * k.y);
    if (p.x < 0.0308) p = float2(0.0308, p.y < 0.0 ? -0.99953 : 0.99953);
    h = qrot(bitBy(u, S0.x), h);
    r = cross(u, h);
    f = h * p.x + u * p.y;
    float4 want = qfrom(r, cross(f, r), f);
    // whoever comes from somewhere without an up is righted slowly, not at once
    float3 mine = qrot(m.rot, float3(1, 0, 0));
    float off = 1.0 - dot(mine, normalize(cross(u, qrot(m.rot, float3(0, 0, 1))) + 1e-5));
    if (off > 1e-4) {
        float4 free = qmul(m.rot, qmul(bitBy(float3(0, 1, 0), S0.x), bitBy(float3(1, 0, 0), -S0.y)));
        if (dot(free, want) < 0.0) want = -want;
        want = normalize(lerp(free, want, 1.0 - exp(-S6.w * dt)));
    }
    m.rot = want;
}
#ifndef OWN_STEP
// how far it is to the ground, straight down. (The nearest surface may be a wall, and walls carry nobody)
float below(float3 p, float3 u, float most) {
    float t = 0.0;
    [loop] for (int i = min((int)FrameNo, 0); i < 16; i++) {
        float d = map(p - u * t);
        t += d;
        if (d < 0.004 || t > most) break;
    }
    return t;
}
// which way the nearest thing faces, and how far away it really is. d: what `map` says. (That is less than the truth where a shape is
// squeezed; by how much, one knows from how slowly it grows. And the deeper one is in it, the wider one looks: in a corner and in a crack
// both walls count, or they would throw one to and fro)
float4 touch(float3 p, float d) {
    float e = 0.012 + S2.w * (0.02 + clamp(0.10 + 0.35 * (1.0 - d / S2.w), 0.0, 0.25));
    float3 s = slope(p, e) * 0.75 / e;
    float l = length(s);
    return float4(s / max(l, 0.25), d / clamp(l, 0.2, 1.0));
}
void step1(inout Player m, float dt) {
    float3 p = m.pos.xyz, v = m.vel.xyz, u = m.up.xyz;
    float3 r = qrot(m.rot, float3(1, 0, 0)), f = qrot(m.rot, float3(0, 0, 1)), w;
    bool walks = S3.x > 0.0;
    if (walks) {
        float3 h = safe(cross(r, u));
        w = r * S1.x + h * S1.z;
    } else {
        w = r * S1.x + f * S1.z + (S3.w > 1.5 ? qrot(m.rot, float3(0, 1, 0)) : u) * S1.y;
    }
    float l = length(w);
    w *= S2.x * S1.w / max(l, 1.0);
#ifdef FLOW
    float3 air = flow(m);
#else
    float3 air = 0;
#endif
    // only what goes along with the ground is steered; weight does the rest
    float3 rel = v - air, along = walks ? rel - u * dot(rel, u) : rel;
    v += (w - along) * (1.0 - exp(-(l > 0.01 ? S2.y : S2.z) * dt));
    if (walks) {
        float g = -S3.x + S1.y * S7.z;
        v += u * g * dt;
        float in_ = S3.y - below(p, u, S3.y + 0.5);
        if (in_ > 0.0) {
            // floating: a soft spring that does not bounce
            float k = S3.z, s = dot(v, u);
            float a = k * k * in_ - 2.0 * k * min(s, 0.0) - k * max(s, 0.0) * (S1.y > 0.0 ? 0.0 : 1.0);
            v += u * a * dt;
        }
        float s = dot(v, u);
        v += u * (clamp(s, -14.0, 9.0) - s);
    }
    // Nobody runs into anything. What is on the way, as far as one gets in a ninth of a second? The nearer that is, the more slowly one gets
    // nearer still, and so one always comes to rest just in time. (What one only glides along or gets away from is not in the way)
    float4 c;
    float d, fast = length(v), t = 0.0, end = fast / 9.0;
    float3 to_ = v / max(fast, 1e-4), first = p;
    [loop] for (int k = min((int)FrameNo, 0); k < 12; k++) {
        d = map(p + to_ * t);
        if (d < S2.w) {
            c = touch(p + to_ * t, d);
            float on = dot(to_, c.xyz);
            if (c.w < S2.w && on < 0.0) v += c.xyz * max(-9.0 * max(c.w - on * t - S2.w, 0.0) - dot(v, c.xyz), 0.0) * (1.0 - exp(-40.0 * dt));
        }
        if (t >= end) break;
        t = min(t + max(d - S2.w, 0.35 * S2.w), end);
    }
    p += v * dt;
    [loop] for (int i = min((int)FrameNo, 0); i < 3; i++) {
        d = map(p);
        if (d >= S2.w) break;
        c = touch(p, d);
        float in_ = S2.w - c.w;
        if (in_ <= 0.0) break;
        // Out of it again, softly: whoever only grazes a corner is nudged, and the deeper one is in it, the harder it is. Only what comes
        // along by itself and is about to go right through one pushes as hard as it has to
        p += c.xyz * max(min(in_, 0.5 * S2.w * dt + in_ * (1.0 - exp(-12.0 * dt))), in_ - 0.65 * S2.w);
        v -= c.xyz * min(dot(v, c.xyz), 0.0) * (in_ > 0.65 * S2.w ? 1.0 : 1.0 - exp(-dt * (40.0 + 300.0 * in_ / S2.w)));
        // and little by little one is as fast as that
        float push = dot(p - first, c.xyz) / dt;
        if (push < 4.0 * S2.x) v += c.xyz * max(push - dot(v, c.xyz), 0.0) * saturate(in_ / S2.w * 4.0 - 0.6) * (1.0 - exp(-10.0 * dt));
    }
    m.pos.xyz = p;
    m.pos.w += S7.w * dt;
    m.vel.xyz = v;
    float3 to = S3.w > 0.5 && S3.w < 1.5 ? normal(p, 0.02 + 0.02 * S2.w) : S6.xyz;
    if (S3.w < 1.5) {
        float3 now = safe(lerp(u, to, 1.0 - exp(-S6.w * dt)));
        m.rot = normalize(qmul(qarc(u, now), m.rot));
        m.up.xyz = now;
    }
    m.up.w = d;
}
#endif
[numthreads(1, 1, 1)]
void cs_player() {
    Body = true;
    Player m = You[0];
    if (S0.w > 1.5 && S0.w < 2.5) {
        // through an opening into this place: everything comes along. (The gate leads back to where one was, by now)
        float s = 1.0 / length(Gate[0].xyz);
        float3x3 R = transpose(float3x3(Gate[0].xyz * s, Gate[1].xyz * s, Gate[2].xyz * s));
        if (Mouth) {
            // out of the other ball at the same spot, and what led into the one leads away from the other
            float3 C = over(Door[1].xyz), e = m.pos.xyz - C, n = normalize(e);
            m.pos.xyz = C + n * (2.0 * Door[0].y / s - length(e));
            R = mul(R, float3x3(float3(1, 0, 0) - 2.0 * n.x * n, float3(0, 1, 0) - 2.0 * n.y * n, float3(0, 0, 1) - 2.0 * n.z * n));
        }
        float4 q = qfrom(mul(R, float3(1, 0, 0)), mul(R, float3(0, 1, 0)), mul(R, float3(0, 0, 1)));
        m.pos.xyz = back(m.pos.xyz);
        m.vel.xyz = mul(R, m.vel.xyz) * s;
        m.rot = normalize(qmul(q, m.rot));
        m.up.xyz = mul(R, m.up.xyz);
        m.pos.w = S4.w;
    } else if (S0.w > 3.5) {
        // everything is so many times as large as before, and whoever is in it, too
        m.pos.xyz *= S4.x;
        m.vel.xyz *= S4.x;
    } else if (S0.w > 2.5) {
        // the numbers of this place are turned, and whoever is in it with them: nobody sees anything
        m.pos.xyz = qrot(S5, m.pos.xyz);
        m.vel.xyz = qrot(S5, m.vel.xyz);
        m.rot = normalize(qmul(S5, m.rot));
    } else if (S0.w > 0.5) {
        m = (Player)0;
        m.pos = S4;
        m.rot = S5;
        m.up = float4(S6.xyz, 1.0);
    }
    m.was = m.pos;
    m.wasRot = m.rot;
    after(m, m.pos.xyz, S0.w > 0.5 && S0.w < 2.5);
    prepare(m);
    float dt = Dt / max(S7.x, 1.0);
    turn(m, Dt);
    [loop] for (int i = 0; i < (int)S7.x; i++) step1(m, dt);
    after(m, m.was.xyz, false);
    prepare(m);
    if (!all(isfinite(m.pos)) || !all(isfinite(m.vel)) || !all(isfinite(m.rot))) {
        // never seen, but whoever is nowhere would stay there for ever
        m = You[0];
        m.vel = 0;
        if (!all(isfinite(m.pos)) || !all(isfinite(m.rot))) { m.pos = S4; m.rot = float4(0, 0, 0, 1); m.up = float4(0, 1, 0, 1); }
    }
#ifndef OWN_GAZE
    Ray r;
    r.o = m.pos.xyz;
    r.d = qrot(m.rot, float3(0, 0, 1));
    float t = march(r.o, r.d, 0.0, FAR, 0.002, 96);
    m.gaze = float4(r.o + r.d * min(t, FAR), t);
#endif
    m.ext[3].w = F4.z;
    You[0] = m;
    [loop] for (int k = 0; k < (int)S7.y; k++) You[0].probe[k] = float4(normal(Ask[k].xyz, 0.05), map(Ask[k].xyz));
}
