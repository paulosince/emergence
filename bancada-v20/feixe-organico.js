// Observer-only skin of the packed fascicle. No new path or signal enters the PCRT.
import {feixeCoclear} from "./feixe-coclear.js?v=circular1";
export const luzCpro={shadow:[.035,.13,.24],body:[.10,.36,.56],light:[.44,.81,.94],peak:[.74,.97,1]};
const TO=32;
const lerp=(a,b,t)=>a+(b-a)*t;
export function suave(a,b,v){
  const x=Math.max(0,Math.min(1,(v-a)/(b-a)));
  return x*x*(3-2*x);
}
export function envelopeCpro(ref,cochlea,nucleus,side,ra){
  const guides=feixeCoclear(ref,cochlea,nucleus,side,ra);
  const sg=side? -1:1, total=guides[0].points.length;
  const boca=guides[0].points.at(-1)[0];
  const position=[],alpha=[],index=[],outlines=[[],[]];
  let ring=0,entrada;
  // One common surface per ear, not 64 superimposed walls. Use the packed
  // portion of the actual observer guides to read the axis and its outline.
  const density=6,last=(total-14)*density;
  for(;ring<=last;ring++){
    const i=13+Math.floor(ring/density),fpart=(ring%density)/density;
    const vertices=guides.map(g=>{
      const a=g.points[i],b=g.points[Math.min(i+1,total-1)];
      return a.map((v,k)=>lerp(v,b[k],fpart));
    });
    const center=[0,1,2].map(k=>vertices.reduce((v,p)=>v+p[k],0)/vertices.length);
    if(!ring)entrada=center[0];
    const axial=(boca-center[0])*sg;
    const f=ring/last;
    const reach=Math.max(...vertices.map(p=>Math.hypot(p[1]-center[1],p[2]-center[2])));
    const edge=Math.max(0,axial);
    const neck=lerp(.81,1, suave(0,2.4,edge));
    // The last few millimetres dissolve into the actually occupied exits.
    // No opaque cap or ring marks where one representation gives way to the next.
    const fade=suave(0,.11,f)*suave(.08,1.5,edge);
    const base=(reach+.055)*neck;
    outlines[0].push([center[0],center[1]+base,center[2]]);
    outlines[1].push([center[0],center[1]-base,center[2]]);
    for(let j=0;j<TO;j++){
      const a=j/TO*Math.PI*2;
      const surface=base*(1+.092*Math.sin(f*9+a*3)+.045*Math.cos(f*17-a*2)+.026*Math.sin(f*21+a*5));
      position.push(center[0],center[1]+surface*Math.cos(a),center[2]+surface*.93*Math.sin(a));
      alpha.push(fade);
      if(ring){
        const p=(ring-1)*TO+j,q=(ring-1)*TO+(j+1)%TO;
        if(sg>0)index.push(p,q,p+TO,q,q+TO,p+TO);
        else index.push(p,p+TO,q,q,p+TO,q+TO);
      }
    }
  }
  return {position,alpha,index,outlines,boca,entrada};
}
// An occupied outlet is rendered on the same recorded centreline as its Upro.
// Distance is from the actual band outlet, signed positive toward the nucleus.
export function aspectoSaidaCpro(distal,proximal=Infinity){
  return {
    brilho:Math.max(1-suave(-.45,.55,proximal),suave(-1.55,-.28,distal)),
    largura:1+16*suave(-1.48,-.73,distal)*(1-suave(-.62,.023,distal))
  };
}
export function materialFeixe(T){
  const {shadow,body,light,peak}=luzCpro;
  return new T.ShaderMaterial({
    transparent:true,depthWrite:false,side:T.DoubleSide,
    uniforms:{},
    vertexShader:`attribute float aAlpha; varying float vAlpha; varying vec3 n,v;
      void main(){vAlpha=aAlpha;vec4 p=modelViewMatrix*vec4(position,1.); v=-p.xyz;
      n=normalMatrix*normal;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying float vAlpha; varying vec3 n,v;
      void main(){
        vec3 N=normalize(n);
        if(!gl_FrontFacing)N=-N;
        float rim=pow(1.-abs(dot(N,normalize(v))),2.4);
        float light=clamp(.25+.75*max(0.,dot(N,normalize(vec3(-.65,.8,.28)))),0.,1.);
        vec3 c=mix(vec3(${shadow}),vec3(${body}),light)
          + rim*mix(vec3(${light}),vec3(${peak}),.18)*.43;
        gl_FragColor=vec4(c,vAlpha*(.51+.29*rim)*(gl_FrontFacing?1.:.36));
      }`
  });
}
