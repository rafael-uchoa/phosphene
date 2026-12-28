// What every shader knows about this picture. Mirrors `src/gfx/frame.rs`: whoever changes one changes both.

cbuffer Frame : register(b0) {
    float4 F0;        // seconds in this place, seconds since the last picture, seconds since the game began, number of the picture
    float4 F1;        // size of the picture on the screen, size it is computed at
    float4 F2;        // jitter (in computed pixels), tan of half the vertical angle of view, how much the lens bends
    float4 F3;        // stillness 0..1, trip 0..1, hidden axis, its speed
    float4 F4;        // beat (counts up), loudness 0..1, which journey this belongs to (counts up)
    float4 F5;        // the last picture's: jitter, tan, lens
    float4 Env[4];    // sixteen voices of the music, 0..1
    float4 Pulse[8];  // rings of light: where they began, age in seconds (negative: none)
    float4 PulseC[8]; // strength, hue, speed, width
    float4 PulseL[8]; // the light of it: colour times strength, and how far it has come. (The first empty one is the end of the list)
    float4 Guide[8];  // the other light: [0] place, size  [1] hue, mood, voice, brightness  [2] place in the last picture  [3].. yours and echoes
    float4 W[48];     // numbers that belong to this place alone
    float4 Gate[4];   // from this place into the neighbouring one: three rows (rotation, scale, shift), then its own numbers
    float4 Door[4];   // the opening that leads there: [0] kind (0 none, 1 in a plane, 2 surface of water), half its width, how far open, 1: behind it is nothing of this place  [1] middle  [2] turn (z leads out)  [3] own numbers
    float4 GateWas[4]; // the way there in the last picture: three rows, then the middle of the opening and half its width. (Some grow, some come rolling)
};
#define Time   F0.x
#define Dt     F0.y
#define Now    F0.z
#define FrameNo ((uint)F0.w)
#define Res    F1.xy
#define IRes   F1.zw
#define Jitter F2.xy
#define TanV   F2.z
#define Lens   F2.w
#define Still  F3.x
#define Trip   F3.y
#define Axis   F3.z
#define AxisV  F3.w
#define Beat   F4.x
#define Loud   F4.y
float env(int i) { return Env[(i >> 2) & 3][i & 3]; }   // the sixteen are packed four by four

// Which part of the work this is
cbuffer Each : register(b1) {
    float4 A0;        // x: 1 when this place is only seen through another one   y: 1 when rays may leave for another place   z: cone tile size
    float4 A1;        // the rest is up to the pass
    float4 A2;
    float4 A3;
};
#define Through (A0.x > 0.5)
#define Leaving (A0.y > 0.5)

// How whoever looks is moved in this picture
cbuffer Step : register(b2) {
    float4 S0;      // yaw, pitch, roll in this picture; what else happens: 1 stand there, 2 go through
    float4 S1;      // where to: right, up, ahead (-1..1); how much faster
    float4 S2;      // speed, how quickly it is reached, how quickly one stops, how thick one is
    float4 S3;      // weight, how high one floats, how firmly, which way is up: 0 always the same, 1 away from the surface, 2 nowhere
    float4 S4;      // place
    float4 S5;      // turn
    float4 S6;      // up, how quickly one rights oneself
    float4 S7;      // steps, questions, lift, hidden speed
    float4 Ask[8];
};

// Whoever looks. Lives on the graphics chip: the same shader that draws a wall decides whether one runs into it.
struct Player {
    float4 pos;       // place, and a fourth number for places that have one more direction
    float4 rot;       // quaternion: from the eye to the world. x right, y up, z ahead
    float4 vel;
    float4 was;       // both of them in the last picture
    float4 wasRot;
    float4 up;        // which way is up, and how far the nearest surface is
    float4 gaze;      // what the middle of the view rests on, and how far away it is
    float4 ext[4];
    float4 probe[8];  // answers for the processor: which way the surface faces, how far it is
};
StructuredBuffer<Player> Me : register(t0);

SamplerState Clamp : register(s0);
SamplerState Wrap  : register(s1);
SamplerState Fine  : register(s2);
SamplerState Point : register(s3);

Texture2D<float4> RayA  : register(t1);   // where the ray goes on, how far it has come
Texture2D<float4> RayB  : register(t2);   // which way
Texture2D<float4> RayC  : register(t3);   // what colour is left of it
Texture2D<float>  Cone  : register(t4);   // how far it is certainly empty
Texture2D<float4> Field : register(t5);   // whatever the place remembers
Texture3D<float4> Noise : register(t6);   // four smooth noises, 32 cells, repeating
Texture2D<float4> Skin  : register(t7);   // living patterns: height, its slope, a second pattern
Texture2DArray<float4> Album : register(t8); // pictures of what one has seen
StructuredBuffer<float4> Line : register(t9); // where one has been
