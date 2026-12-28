// Walking along a ray. Needs `float map(float3 p)`: never more than the true distance to the nearest surface.
// (Where `map` is careful, because somebody may stand next door, there is nothing yet that could throw a shadow. A place that is careful
// says with `REAL` how far it really is, after every `map`)
#ifndef REAL
#define REAL(r) (r)
#endif

// Large steps, and back again when one was too large. `pix` is the width of a pixel at distance 1: nothing smaller is looked for.
// (A ray that has been under way before is wider: see `broad`)
float march(float3 o, float3 d, float t, float far, float pix, int most) {
    float over = 1.35, last = 0.0, stride = 0.0;
    [loop] for (int i = 0; i < most; i++) {
        float r = map(o + d * t);
        if (over > 1.0 && r + last < stride) {
            // the two balls do not touch: something may lie between them
            t += last - stride;
            stride = last;
            over = 1.0;
            continue;
        }
        if (r < pix * (Came + t * Apart) || t > far) {
            t += r;
            break;
        }
        last = r;
        stride = r * over;
        t += stride;
    }
    return t;
}
float3 slope(float3 p, float e) {
    float3 n = 0;
    // (starting at a number the compiler does not know keeps it from writing the whole place down four times)
    [loop] for (int i = min((int)FrameNo, 0); i < 4; i++) {
        float3 k = 0.5773 * (2.0 * float3((((i + 3) >> 1) & 1), ((i >> 1) & 1), (i & 1)) - 1.0);
        n += k * map(p + e * k);
    }
    return n;
}
float3 normal(float3 p, float e) { return safe(slope(p, e)); }
// how open it is along the normal: 1 free, 0 deep in a corner
float open(float3 p, float3 n, float reach) {
    float o = 0.0, w = 1.0, s = 0.0;
    [loop] for (int i = min((int)FrameNo, 0); i < 4; i++) {
        float h = reach * (0.12 + 0.88 * ((float)i + Dither) / 4.0);
        float r = map(p + n * h);
        o += w * saturate(REAL(r) / h);
        s += w;
        w *= 0.75;
    }
    return o / s;
}
// how much of a light of a certain size is left
float shade(float3 p, float3 l, float from, float to, float soft, int most) {
    float k = 1.0, t = from * (0.5 + Dither), go = 0.65 + 0.35 * Dither;
    [loop] for (int i = 0; i < most; i++) {
        float r = map(p + l * t);
        k = min(k, 0.5 + 0.5 * REAL(r) / (soft * t));
        t += clamp(r * go, 0.03 * t, to * 0.2);
        if (k < 0.0 || t > to) break;
    }
    return ease(k);
}
