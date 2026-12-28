#include "lib/frame.hlsli"

static const float PI = 3.14159265;
static const float TAU = 6.28318531;
static const float PHI = 1.61803399;

// `map` is asked by somebody who might run into things, not by a ray. A ray only wants never to be told too much: far away from a thing it
// is content with a box around it. A body would bump against that box
static bool Body = false;

float sq(float x) { return x * x; }
float2 sq(float2 x) { return x * x; }
float3 sq(float3 x) { return x * x; }
float4 sq(float4 x) { return x * x; }
float max3(float3 v) { return max(v.x, max(v.y, v.z)); }
float min3(float3 v) { return min(v.x, min(v.y, v.z)); }
float ease(float x) { x = saturate(x); return x * x * (3.0 - 2.0 * x); }
float ease(float a, float b, float x) { return ease((x - a) / (b - a)); }
float line01(float a, float b, float x) { return saturate((x - a) / (b - a)); }
float bump(float x) { return saturate(1.0 - x * x) * saturate(1.0 - x * x); }
float3 safe(float3 v) { return v / max(length(v), 1e-6); }

// ---- turning
float2x2 turn2(float a) { float s, c; sincos(a, s, c); return float2x2(c, -s, s, c); }
float2 spin(float2 p, float a) { float s, c; sincos(a, s, c); return float2(c * p.x - s * p.y, s * p.x + c * p.y); }
float3 qrot(float4 q, float3 v) { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
float3 qinv(float4 q, float3 v) { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) - q.w * v); }
float4 qmul(float4 a, float4 b) { return float4(a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz), a.w * b.w - dot(a.xyz, b.xyz)); }
float4 qaxis(float3 n, float a) { float s, c; sincos(a * 0.5, s, c); return float4(n * s, c); }
// the shortest turn from one direction to another
float4 qarc(float3 a, float3 b) {
    float4 q = float4(cross(a, b), 1.0 + dot(a, b));
    return q / max(length(q), 1e-6);
}
float4 qfrom(float3 x, float3 y, float3 z) {
    float t = x.x + y.y + z.z;
    float4 q;
    if (t > 0.0) q = float4(y.z - z.y, z.x - x.z, x.y - y.x, 1.0 + t);
    else if (x.x > y.y && x.x > z.z) q = float4(1.0 + x.x - y.y - z.z, x.y + y.x, z.x + x.z, y.z - z.y);
    else if (y.y > z.z) q = float4(x.y + y.x, 1.0 + y.y - x.x - z.z, y.z + z.y, z.x - x.z);
    else q = float4(z.x + x.z, y.z + z.y, 1.0 + z.z - x.x - y.y, x.y - y.x);
    return normalize(q);
}
float3x3 basis(float3 n) {
    float s = n.z >= 0.0 ? 1.0 : -1.0, a = -1.0 / (s + n.z), b = n.x * n.y * a;
    return float3x3(float3(1.0 + s * n.x * n.x * a, s * b, -s * n.x), float3(b, s + n.y * n.y * a, -n.y), n);
}

// ---- chance
uint3 pcg(uint3 v) {
    v = v * 1664525u + 1013904223u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    v ^= v >> 16u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    return v;
}
float3 hash33(int3 p) { return float3(pcg((uint3)p) >> 8) * (1.0 / 16777216.0); }
float3 hash32(int2 p) { return hash33(int3(p, 7)); }
float2 hash22(int2 p) { return hash33(int3(p, 7)).xy; }
float hash21(int2 p) { return hash33(int3(p, 7)).x; }
float hash31(int3 p) { return hash33(p).x; }
float hash11(int p) { return hash33(int3(p, 13, 7)).x; }
float3 hash31v(int p) { return hash33(int3(p, 13, 7)); }
// changes from pixel to pixel and from picture to picture, evenly
float ign(float2 px) {
    px += 5.588238 * (float)(FrameNo & 63u);
    return frac(52.9829189 * frac(dot(px, float2(0.06711056, 0.00583715))));
}
// another number for every pixel and every picture: whatever is only looked at in a few spots uses it, and time makes it smooth
static float Dither = 0.5;

// ---- smooth noise, -1..1. One cell is one unit; after 32 of them it repeats
float4 noise4(float3 p) { return Noise.SampleLevel(Wrap, p * (1.0 / 32.0), 0); }
float noise(float3 p) { return noise4(p).x; }
float fbm(float3 p) {
    float4 a = noise4(p), b = noise4(p * 2.03 + 17.3), c = noise4(p * 4.11 + 5.7);
    return a.x * 0.55 + b.y * 0.28 + c.z * 0.17;
}
// the same without the corners one sees when it is stretched far: skies, large slow things (eight times the price)
float4 silk4(float3 p) {
    p = p * 4.0 - 0.5;
    float3 i = floor(p), f = p - i, g = 1.0 - f;
    float3 w0 = g * g * g / 6.0, w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, w3 = f * f * f / 6.0, w2 = 1.0 - w0 - w1 - w3;
    float3 a = w0 + w1, b = w2 + w3, h0 = (i - 0.5 + w1 / a) / 128.0, h1 = (i + 1.5 + w3 / b) / 128.0;
    float4 x0 = lerp(Noise.SampleLevel(Wrap, float3(h0.x, h0.y, h0.z), 0), Noise.SampleLevel(Wrap, float3(h1.x, h0.y, h0.z), 0), b.x);
    float4 x1 = lerp(Noise.SampleLevel(Wrap, float3(h0.x, h1.y, h0.z), 0), Noise.SampleLevel(Wrap, float3(h1.x, h1.y, h0.z), 0), b.x);
    float4 x2 = lerp(Noise.SampleLevel(Wrap, float3(h0.x, h0.y, h1.z), 0), Noise.SampleLevel(Wrap, float3(h1.x, h0.y, h1.z), 0), b.x);
    float4 x3 = lerp(Noise.SampleLevel(Wrap, float3(h0.x, h1.y, h1.z), 0), Noise.SampleLevel(Wrap, float3(h1.x, h1.y, h1.z), 0), b.x);
    return lerp(lerp(x0, x1, b.y), lerp(x2, x3, b.y), b.z) * 1.25;
}
float silk(float3 p) { return silk4(p).x; }
// without a texture, for shapes one can stand right in front of
float vnoise(float3 p) {
    int3 i = (int3)floor(p);
    float3 f = frac(p), u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float4 a = float4(hash31(i), hash31(i + int3(1, 0, 0)), hash31(i + int3(0, 1, 0)), hash31(i + int3(1, 1, 0)));
    float4 b = float4(hash31(i + int3(0, 0, 1)), hash31(i + int3(1, 0, 1)), hash31(i + int3(0, 1, 1)), hash31(i + int3(1, 1, 1)));
    float4 c = lerp(a, b, u.z);
    return lerp(lerp(c.x, c.y, u.x), lerp(c.z, c.w, u.x), u.y) * 2.0 - 1.0;
}
// cheap, smooth, never the same, and its slope is known: at most 1 per unit times the sum of the weights
float ripple(float3 p) { return dot(sin(p.xyz + 1.7 * sin(p.yzx * 0.61 + float3(0.3, 1.1, 2.2))), 0.3333.xxx); }

// ---- shapes
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / max(k, 1e-5); return min(a, b) - h * h * k * 0.25; }
float smax(float a, float b, float k) { return -smin(-a, -b, k); }
// also says how much of the second one it is
float2 sminf(float a, float b, float k) { float h = saturate(0.5 + 0.5 * (a - b) / k); return float2(lerp(a, b, h) - k * h * (1.0 - h), h); }
float sdSphere(float3 p, float r) { return length(p) - r; }
float sdBox(float3 p, float3 b) { float3 q = abs(p) - b; return length(max(q, 0.0)) + min(max3(q), 0.0); }
float sdBox2(float2 p, float2 b) { float2 q = abs(p) - b; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0); }
float sdTorus(float3 p, float r, float w) { return length(float2(length(p.xz) - r, p.y)) - w; }
float sdCapsule(float3 p, float3 a, float3 b, float r) { float3 q = p - a, d = b - a; return length(q - d * saturate(dot(q, d) / dot(d, d))) - r; }
float sdCone2(float3 p, float3 a, float3 b, float ra, float rb) { float3 q = p - a, d = b - a; float h = saturate(dot(q, d) / dot(d, d)); return length(q - d * h) - lerp(ra, rb, h); }
float sdEllipsoid(float3 p, float3 r) { float a = length(p / r), b = length(p / (r * r)); return a * (a - 1.0) / max(b, 1e-5); }
float sdCylinder(float3 p, float r, float h) { float2 d = float2(length(p.xz) - r, abs(p.y) - h); return min(max(d.x, d.y), 0.0) + length(max(d, 0.0)); }
// n times around: the angle comes back between plus and minus half a slice
float2 around(float2 p, float n, out float id) {
    float a = atan2(p.y, p.x), w = TAU / n;
    id = floor(a / w + 0.5);
    a -= id * w;
    float r = length(p), s, c;
    sincos(a, s, c);
    return float2(c, s) * r;
}
float2 around(float2 p, float n) { float id; return around(p, n, id); }
float fold(float x, float w) { return abs(frac(x / w + 0.5) - 0.5) * w; }

// ---- colour. Everything is linear light
float luma(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }
float3 lab2rgb(float3 c) {
    float3 l = float3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
    l = l * l * l;
    return float3(4.0767416621 * l.x - 3.3077115913 * l.y + 0.2309699292 * l.z, -1.2684380046 * l.x + 2.6097574011 * l.y - 0.3413193965 * l.z, -0.0041960863 * l.x - 0.7034186147 * l.y + 1.7076147010 * l.z);
}
float3 rgb2lab(float3 c) {
    float3 l = float3(0.4122214708 * c.x + 0.5363325363 * c.y + 0.0514459929 * c.z, 0.2119034982 * c.x + 0.6806995451 * c.y + 0.1073969566 * c.z, 0.0883024619 * c.x + 0.2817188376 * c.y + 0.6299787005 * c.z);
    l = pow(max(l, 0.0), 1.0 / 3.0);
    return float3(0.2104542553 * l.x + 0.7936177850 * l.y - 0.0040720468 * l.z, 1.9779984951 * l.x - 2.4285922050 * l.y + 0.4505937099 * l.z, 0.0259040371 * l.x + 0.7827717662 * l.y - 0.8086757660 * l.z);
}
// lightness 0..1, strength 0..0.3, hue in turns. Equal steps look equal: no muddy yellows, no black blues
float3 lch(float l, float c, float h) { float s, k; sincos(h * TAU, s, k); return max(lab2rgb(float3(l, c * k, c * s)), 0.0); }
float3 mixlab(float3 a, float3 b, float t) { return max(lab2rgb(lerp(rgb2lab(a), rgb2lab(b), t)), 0.0); }
float3 hue(float3 c, float turns) { float3 l = rgb2lab(c); l.yz = spin(l.yz, turns * TAU); return max(lab2rgb(l), 0.0); }
// A soap film: light that comes back from its front and its rear, for the three colours. Thickness in thousandths of a millimetre
float3 film(float thick, float c) {
    float path = 2.0 * 1.33 * thick * sqrt(max(1.0 - (1.0 - c * c) / 1.7689, 0.0));
    return 0.5 - 0.5 * cos(TAU * path / float3(0.650, 0.532, 0.450));
}

// ---- the lens. 0: straight lines stay straight. 1: circles stay round. In between: a wide view without stretched corners
float3 lensOut(float2 s) {
    float d = Lens, k = dot(s, s) / sq(1.0 + d);
    float z = (-k * d + sqrt(max(1.0 + k * (1.0 - d * d), 0.0))) / (1.0 + k);
    return float3(s * (d + z) / (1.0 + d), z);
}
float2 lensIn(float3 v, float d) { return v.xy * (1.0 + d) / max(v.z + d, 1e-4); }
float2 aspect() { return float2(Res.x / Res.y, 1.0); }
float2 toUv(float2 s, float tanV) { return s / (aspect() * tanV) * float2(0.5, -0.5) + 0.5; }
float2 fromUv(float2 uv) { return (uv - 0.5) * float2(2.0, -2.0) * aspect() * TanV; }
// how far the picture has melted here: it calms down towards the border, where there is nothing to bring in
float2 melted(float2 uv, float2 far) {
    float2 e = saturate(min(uv, 1.0 - uv) * 14.0);
    return far * e.x * e.y;
}

struct Ray { float3 o, d; };
float2 pxUv(float2 px) { return (px + Jitter) / IRes; }
float3 eyeDir(float2 px) { return lensOut(fromUv(pxUv(px))); }
Ray eye(float2 px) {
    Ray r;
    r.o = Me[0].pos.xyz;
    r.d = normalize(qrot(Me[0].rot, eyeDir(px)));
    return r;
}
// where a direction or a place stood in the last picture. x < -1: behind the eye
float2 dirWas(float3 d) {
    float3 v = qinv(Me[0].wasRot, d);
    return v.z + F5.w < 0.02 ? float2(-9, -9) : toUv(lensIn(v, F5.w), F5.z);
}
float2 placeWas(float3 p) { return dirWas(normalize(p - Me[0].was.xyz)); }
// where it would stand in this one, if nothing bent the light on its way
float2 placeNow(float3 p, float2 or_) {
    float3 v = qinv(Me[0].rot, normalize(p - Me[0].pos.xyz));
    return v.z + Lens < 0.05 ? or_ : toUv(lensIn(v, Lens), TanV);
}
// how wide a pixel is at distance 1
float pixel() { return 2.0 * TanV / IRes.y; }

// ---- the other one is a lamp, too. How far it shines depends on how large it is: in some places everything is made larger or smaller
// while one is there, and nobody should notice
float3 lampFrom(float3 at, float3 p, float3 n) {
    float3 l = at - p;
    float d2 = dot(l, l);
    return lch(0.85, 0.12, Guide[1].x) * Guide[1].w * (0.35 + 0.65 * saturate(dot(n, l) / sqrt(d2 + 1e-4))) * (1.0 + 2.0 * Guide[1].z) * 3.0 / (1.0 + d2 * 0.31 / sq(Guide[0].w));
}
float3 lampAt(float3 p, float3 n) { return lampFrom(Guide[0].xyz, p, n); }
