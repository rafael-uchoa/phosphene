// Carved balls, one inside the other, as people used to turn them from a single piece. All cuts lead towards the middle, so that
// light from there gets out. A direction is folded into one of the triangles that the mirrors of a crystal cut the sphere into
// (120 of them, or 48), and in there a cut is nothing but a plane through the middle: its distance is one product.
#include "lib/math.hlsli"

float3 fold5(float3 p) {
    const float3 N = float3(-0.5, -0.80901699, 0.30901699);
    [unroll] for (int i = 0; i < 5; i++) { p.xy = abs(p.xy); p -= 2.0 * min(0.0, dot(p, N)) * N; }
    return p;
}
float3 fold4(float3 p) {
    const float3 N = float3(-0.5, -0.70710678, 0.5);
    [unroll] for (int i = 0; i < 3; i++) { p.xy = abs(p.xy); p -= 2.0 * min(0.0, dot(p, N)) * N; }
    return p;
}
// Above zero in the wood, below zero in a hole; as far as it is to the edge. l: length of p
// stars of five points and of three
float cutStar(float3 p, float l) {
    float3 q = fold5(p);
    return smin(dot(q, float3(-0.6022020, 0.7961193, 0.0595547)), dot(q, float3(0.8352529, -0.5476473, 0.0493466)), 0.03 * l);
}
// leaves in fours, and round holes where three of them meet
float cutLeaf(float3 p, float l) {
    float3 q = fold4(p);
    float a = dot(q, float3(0.3707867, -0.2474040, 0.8951584)), b = dot(q, float3(0.0, 0.5773503, 0.8164966));
    float leaf = sqrt(max(l * l - a * a, 0.0)) * 0.9284544 - a * 0.3714464;
    float hole = sqrt(max(l * l - b * b, 0.0)) * 0.9306 - b * 0.3660;
    return min(leaf, hole);
}
// six rings, woven
float cutRing(float3 p, float l) { return 0.085 * l - abs(dot(fold5(p), float3(0.8506508, -0.5257311, 0.0))); }
float cut(int kind, float3 p, float l) { return kind == 0 ? cutStar(p, l) : kind == 1 ? cutLeaf(p, l) : cutRing(p, l); }
// a ball of that kind, `r` large
float carved(int kind, float3 p, float l, float r) {
    float skin_ = abs(l - r) - 0.045 * r;
    if (skin_ > 0.25 * r) return skin_;
    return smax(skin_, -cut(kind, p, l), 0.03 * r) * 0.92;
}
// What they are made of: ivory, enamel, lacquer, each with a line of gold along every cut. f: how far from the edge, as an angle
float3 turned(int kind, float f, float hu, float foot, out float gold) {
    float w = 0.0085 + foot;
    gold = saturate((w - abs(f - 0.030)) / (foot + 0.002) + 0.5) * 0.0085 / w;
    gold = max(gold, saturate((w * 0.4 - abs(f - 0.052)) / (foot + 0.0015) + 0.5) * 0.6 * 0.0085 / w);
    return kind == 0 ? lch(0.88, 0.045, 0.14 + hu) : kind == 1 ? lch(0.68, 0.115, 0.46 + hu) : lch(0.62, 0.155, 0.02 + hu);
}
