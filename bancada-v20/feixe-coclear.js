// Static Cpro guides, not paths traversed by incidences or constituted Upros.
// Points are in Three.js mm: right, up, posterior. One guide per frequency band.
import {placeCochlea} from "./geometria-coclear.js";

export function feixeCoclear(reference, cochlea, nucleus, side, lateralRadius) {
  const xyz=placeCochlea(reference,cochlea,side);
  const groups=Array.from({length:64},()=>({sum:[0,0,0],n:0,index:-1,d:Infinity}));
  const {bands}=reference;
  for(let i=0;i<bands.length;i++){
    const g=groups[bands[i]];
    g.n++;
    for(let k=0;k<3;k++)g.sum[k]+=xyz[3*i+k];
  }
  const centers=groups.map(g=>g.sum.map(v=>v/g.n));
  // Start at a real point of the corresponding band, nearest its center.
  for(let i=0;i<bands.length;i++){
    const g=groups[bands[i]],c=centers[bands[i]];
    const d=(xyz[3*i]-c[0])**2+(xyz[3*i+1]-c[1])**2+(xyz[3*i+2]-c[2])**2;
    if(d<g.d){g.index=i;g.d=d;}
  }
  const [x,y,z]=cochlea,sg=side===0?1:-1;
  const [nx,ny,nz]=nucleus;
  const lerp=(a,b,t)=>a+(b-a)*t;
  const go=(a,b,c,d,n)=>{
    const result=[];
    for(let i=1;i<=n;i++){
      const t=i/n,s=1-t;
      result.push(a.map((v,k)=>s**3*v+3*s*s*t*b[k]+3*s*t*t*c[k]+t**3*d[k]));
    }
    return result;
  };
  return groups.flatMap((g,band)=>{
    if(!g.n)return [];
    const p=Array.from(xyz.subarray(3*g.index,3*g.index+3));
    // Preserve the ordering as the separated bands gather into the fascicle.
    // All shaping distances are visual, not an anatomical or PCRT parameter.
    const theta=2*Math.PI*band/64;
    const oy=Math.sin(theta)*.23, oz=Math.cos(theta)*.23;
    const trunk=[x+sg*4.2,z+oy,-y+oz];
    const end=[nx-sg*(lateralRadius+.25),nz+oy*1.65,-ny+oz*1.65];
    const fan=go(p,[p[0]+sg*1.4,p[1],p[2]],
      [trunk[0]-sg*1.35,trunk[1],trunk[2]],trunk,14);
    const bundle=go(trunk,[trunk[0]+sg*4.3,trunk[1],trunk[2]],
      [lerp(trunk[0],end[0],.69),end[1]+.35,end[2]],end,24);
    return [{band,points:[p,...fan,...bundle]}];
  });
}
