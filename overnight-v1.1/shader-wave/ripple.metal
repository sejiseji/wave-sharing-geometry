#include <metal_stdlib>
using namespace metal;

struct Params {
    uint4 dims;   // N, t, output slot, number of provided events
    int4 flags;   // wall X (or -1), image slot, record heights, palette levels
    float4 style; // stencil C2, slope scale, ...
};
struct Event { uint x, y, t; float gain; };

uint linear_index(uint2 xy, uint n) { return xy.y*n+xy.x; }
float brush(uint x,uint y,constant Event &e,uint n) {
    uint dx=(x+n-e.x)%n; dx=min(dx,n-dx);
    uint dy=(y+n-e.y)%n; dy=min(dy,n-dy);
    if (dx>2||dy>2) return 0.;
    constexpr float w[3]={1.f,0.625f,0.125f};
    return w[dx]*w[dy];
}
float neighbor(device const float *u,uint x,uint y,uint xx,uint yy,uint n,int wall) {
    // Negative test only: a vertical reflecting barrier crossing x=wall.
    if (wall>=0 && ((int(x)==wall && int(xx)==wall+1)||
                    (int(x)==wall+1 && int(xx)==wall))) return u[y*n+x];
    return u[yy*n+xx];
}
kernel void advance(device const float *old [[buffer(0)]],
                    device const float *u [[buffer(1)]],
                    device float *next [[buffer(2)]],
                    device float *history [[buffer(3)]],
                    constant Event *activeAtT [[buffer(4)]],
                    constant Params &P [[buffer(5)]],
                    uint2 xy [[thread_position_in_grid]]) {
    uint n=P.dims.x;if(xy.x>=n||xy.y>=n)return;
    uint p=linear_index(xy,n), x=xy.x,y=xy.y;
    float cur=u[p];
    float l=neighbor(u,x,y,(x+1)%n,y,n,P.flags.x)
          + neighbor(u,x,y,(x+n-1)%n,y,n,P.flags.x)
          + neighbor(u,x,y,x,(y+1)%n,n,P.flags.x)
          + neighbor(u,x,y,x,(y+n-1)%n,n,P.flags.x)-4.f*cur;
    float v=2.f*cur-old[p]+P.style.x*l;
    for(uint i=0;i<P.dims.w;i++) v+=activeAtT[i].gain*brush(x,y,activeAtT[i],n);
    next[p]=v;
    if(P.flags.z!=0) history[P.dims.z*n*n+p]=v;
}
kernel void compose(device const float *K [[buffer(0)]],
                    device float *current [[buffer(1)]],
                    device float *history [[buffer(2)]],
                    constant Event *active [[buffer(3)]],
                    constant Params &P [[buffer(4)]],
                    uint2 xy [[thread_position_in_grid]]) {
    uint n=P.dims.x;if(xy.x>=n||xy.y>=n)return;
    uint p=linear_index(xy,n);float sum=0.f;
    for(uint i=0;i<P.dims.w;i++){
        Event e=active[i];
        uint age=P.dims.y-e.t;
        uint dx=(xy.x+n-e.x)%n,dy=(xy.y+n-e.y)%n;
        sum+=e.gain*K[age*n*n+dy*n+dx];
    }
    current[p]=sum;
    if(P.flags.z!=0)history[P.dims.z*n*n+p]=sum;
}
uchar4 colorize(float height,float sx,float sy,uint y,uint n,int levels) {
    float3 normal=normalize(float3(-sx,1.f,-sy));
    float3 light=normalize(float3(-0.45f,0.72f,-0.38f));
    float3 halfv=normalize(light+float3(0.f,1.f,0.f));
    float diffuse=saturate(dot(normal,light)),sp=powr(saturate(dot(normal,halfv)),18.f);
    float v=saturate(0.45f+0.14f*float(y)/float(n)+height*0.6f);
    float3 base=mix(float3(0.025f,0.16f,0.28f),float3(0.13f,0.53f,0.63f),v);
    float3 c=base*(0.62f+0.64f*diffuse)+sp*float3(0.84f,0.79f,0.55f)*0.53f;
    c=saturate(c);
    if(levels>0){float q=float(levels);c=floor(c*q+0.5f)/q;}
    uchar4 pix=uchar4(uchar3(clamp(floor(c*255.f+0.5f),0.f,255.f)),255);
    return pix;
}
kernel void shade(device const float *u [[buffer(0)]],
                  device uchar4 *rgba [[buffer(1)]],
                  constant Params &P [[buffer(2)]],
                  uint2 xy [[thread_position_in_grid]]) {
    uint n=P.dims.x;if(xy.x>=n||xy.y>=n)return;
    uint x=xy.x,y=xy.y,p=linear_index(xy,n);
    float sx=(u[y*n+(x+1)%n]-u[y*n+(x+n-1)%n])*P.style.y;
    float sy=(u[((y+1)%n)*n+x]-u[((y+n-1)%n)*n+x])*P.style.y;
    rgba[uint(P.flags.y)*n*n+p]=colorize(u[p],sx,sy,y,n,P.flags.w);
}
// Age-dependent exact support crop. Meta=(offset in float, side, radius,
// full-periodic flag). For brush radius 2, one-hop stencil means a
// coordinate displacement > age+2 is guaranteed zero.
kernel void pack_support(device const float *K [[buffer(0)]],
                         device float *packed [[buffer(1)]],
                         constant uint4 *meta [[buffer(2)]],
                         constant uint2 &size [[buffer(3)]],
                         uint3 xyz [[thread_position_in_grid]]) {
    uint n=size.x;
    if(xyz.z>=size.y)return;
    uint4 m=meta[xyz.z];
    if(xyz.x>=m.y||xyz.y>=m.y)return;
    uint xx,yy;
    if(m.w!=0){xx=xyz.x;yy=xyz.y;}
    else{
        xx=uint(int(xyz.x)-int(m.z)+int(n))%n;
        yy=uint(int(xyz.y)-int(m.z)+int(n))%n;
    }
    packed[m.x+xyz.y*m.y+xyz.x]=K[xyz.z*n*n+yy*n+xx];
}
kernel void compose_support(device const float *K [[buffer(0)]],
                            device float *current [[buffer(1)]],
                            device float *history [[buffer(2)]],
                            constant Event *active [[buffer(3)]],
                            constant Params &P [[buffer(4)]],
                            constant uint4 *meta [[buffer(5)]],
                            uint2 xy [[thread_position_in_grid]]) {
    uint n=P.dims.x;if(xy.x>=n||xy.y>=n)return;
    uint p=linear_index(xy,n);float sum=0.f;
    for(uint i=0;i<P.dims.w;i++){
        Event e=active[i];
        uint age=P.dims.y-e.t;
        uint dx=(xy.x+n-e.x)%n,dy=(xy.y+n-e.y)%n;
        uint4 m=meta[age];
        if(m.w!=0){sum+=e.gain*K[m.x+dy*n+dx];}
        else{
            int sx=int(dx);if(dx>=n/2)sx-=int(n);
            int sy=int(dy);if(dy>=n/2)sy-=int(n);
            int r=int(m.z);
            if(abs(sx)<=r&&abs(sy)<=r) {
                sum+=e.gain*K[m.x+uint(sy+r)*m.y+uint(sx+r)];
            }
        }
    }
    current[p]=sum;
    if(P.flags.z!=0)history[P.dims.z*n*n+p]=sum;
}

float sample_packed(device const float*K, uint4 m,uint x,uint y,uint n,Event e){
    uint dx=(x+n-e.x)%n,dy=(y+n-e.y)%n;
    if(m.w!=0)return K[m.x+dy*n+dx];
    int sx=int(dx);if(dx>=n/2)sx-=int(n);
    int sy=int(dy);if(dy>=n/2)sy-=int(n);
    int r=int(m.z);
    if(abs(sx)<=r&&abs(sy)<=r)return K[m.x+uint(sy+r)*m.y+uint(sx+r)];
    return 0.f;
}
// Directly shade by superposing five translated samples per active brush.
// No materialized height field is needed outside the optional audit record.
kernel void fused_support(device const float *K [[buffer(0)]],
                          device uchar4 *rgba [[buffer(1)]],
                          device float *history [[buffer(2)]],
                          constant Event *active [[buffer(3)]],
                          constant Params &P [[buffer(4)]],
                          constant uint4 *meta [[buffer(5)]],
                          uint2 xy [[thread_position_in_grid]]) {
    uint n=P.dims.x;if(xy.x>=n||xy.y>=n)return;
    uint x=xy.x,y=xy.y,p=linear_index(xy,n);
    float c=0.f,l=0.f,r=0.f,u=0.f,d=0.f;
    for(uint i=0;i<P.dims.w;i++){
        Event e=active[i];uint4 m=meta[P.dims.y-e.t];
        c+=e.gain*sample_packed(K,m,x,y,n,e);
        l+=e.gain*sample_packed(K,m,(x+n-1)%n,y,n,e);
        r+=e.gain*sample_packed(K,m,(x+1)%n,y,n,e);
        u+=e.gain*sample_packed(K,m,x,(y+n-1)%n,n,e);
        d+=e.gain*sample_packed(K,m,x,(y+1)%n,n,e);
    }
    rgba[uint(P.flags.y)*n*n+p]=colorize(c,(r-l)*P.style.y,(d-u)*P.style.y,y,n,P.flags.w);
    if(P.flags.z!=0)history[P.dims.z*n*n+p]=c;
}
