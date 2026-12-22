cbuffer Params : register(b3) {
 float bloom, radius, corner, vignette;
 float fringe, scan, persistence, decay;
 float2 stepUV; float2 sizePx;
 float curvature;
};
Texture2D scene : register(t4);
Texture2D glow : register(t5);
Texture2D history : register(t6);
SamplerState linearClamp : register(s0);
struct Output { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; };
Output screen(uint i:SV_VertexID) {
 Output o; o.uv=float2((i<<1)&2,i&2);
 o.pos=float4(o.uv*float2(2,-2)+float2(-1,1),0,1); return o;
}
float3 bright(float2 uv) {
 float3 c=scene.SampleLevel(linearClamp,uv,0).rgb;
 return c*smoothstep(.22,.68,max(c.r,max(c.g,c.b)));
}
float4 extract(Output i):SV_TARGET {
 float2 a=stepUV,b=float2(a.x,-a.y);
 return float4((bright(i.uv+a)+bright(i.uv-a)+bright(i.uv+b)+bright(i.uv-b))*.25,1);
}
float4 blur(Output i):SV_TARGET {
 float3 c=0;
 [unroll] for(int k=-4;k<=4;k++){
   c+=glow.SampleLevel(linearClamp,i.uv+float2(k*radius*.55*stepUV.x,0),0).rgb*exp(-.18*k*k);
 }
 return float4(c*.241,1);
}
float4 composite(Output i):SV_TARGET {
 float2 screenPos=i.uv*2-1;
 float2 p=screenPos*(1+curvature*screenPos.yx*screenPos.yx);
 float2 uv=p*.5+.5;
 if(any(abs(p)>1.0))return float4(0,0,0,1);
 float4 c=scene.SampleLevel(linearClamp,uv,0);
 float2 delta=p*dot(p,p)*.5*fringe*stepUV;
 if(fringe>0){
 c.r=scene.SampleLevel(linearClamp,uv+delta,0).r;
 c.b=scene.SampleLevel(linearClamp,uv-delta,0).b;
 }
 if(bloom>0) {
 float3 g=0;
 [unroll] for(int k=-4;k<=4;k++){
   g+=glow.SampleLevel(linearClamp,uv+float2(0,k*radius*.55*stepUV.y),0).rgb*exp(-.18*k*k);
 }
 c.rgb+=g*.241*bloom*2.7*(1-c.rgb);
 }
 if(decay>0)c.rgb+=max(0,history.SampleLevel(linearClamp,uv,0).rgb-c.rgb)*persistence*decay;
 c.rgb*=(1-scan*(.5+.5*cos(i.pos.y*3.141593-1.570796)))*(1-vignette*smoothstep(.15,1.9,dot(p,p)));
 float r=min(corner,min(sizePx.x,sizePx.y)*.45);
 float2 d=max(0,(abs(p)-1)*sizePx*.5+r);
 if(r>0)c.rgb*=smoothstep(-.6,.6,r-length(d));
 return c;
}
