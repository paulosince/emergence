// Cpro reference axes, not paths traversed by incidences or constituted Upros.
// Points are in Three.js mm: right, up, posterior. One hollow channel per frequency band.
// Dimensions are illustrative observer geometry; they are not PCRT parameters.
export const RAIO_CPRO_EXTERNO_MM=.043;
export const RAIO_CPRO_INTERNO_MM=.035;
export const PASSO_CPRO_MM=.105;

// Circular outline of densely packed, independent lumens. Select 32
// antipodal pairs of the triangular lattice closest to its centre.
// The even count stays centred; no outer wall or empty central cavity.
const SLOTS_CPRO=(()=>{
  const pairs=[];
  for(let row=-6;row<=6;row++)for(let col=-6;col<=6;col++){
    const y=col+.5+row*.5,z=row*Math.sqrt(3)/2;
    if(z>0||(row===0&&y>0))pairs.push({y,z,r:y*y+z*z});
  }
  pairs.sort((a,b)=>a.r-b.r||Math.atan2(a.z,a.y)-Math.atan2(b.z,b.y));
  return pairs.slice(0,32).flatMap(({y,z})=>[
    [y*PASSO_CPRO_MM,z*PASSO_CPRO_MM],[-y*PASSO_CPRO_MM,-z*PASSO_CPRO_MM]
  ]);
})();
export function secaoFeixe(slot){
  return [...SLOTS_CPRO[slot]];
}
import {placeCochlea} from "./geometria-coclear.js";

// Minimum-cost matching of the visual roots to the cross-section slots.
// This avoids the artificial crossing caused by mapping consecutive bands to rows.
// It only lays out the illustration; no assigned slot enters the experimental motor.
function distribuirCanais(roots,cy,cz){
  const slots=Array.from({length:roots.length},(_,i)=>secaoFeixe(i)), n=slots.length;
  const cost=roots.map(p=>slots.map(([y,z])=>(p[1]-cy-y)**2+(p[2]-cz-z)**2));
  const u=new Float64Array(n+1),v=new Float64Array(n+1),p=new Int32Array(n+1),way=new Int32Array(n+1);
  for(let i=1;i<=n;i++){
    p[0]=i;let j0=0;
    const min=new Float64Array(n+1).fill(Infinity),used=new Uint8Array(n+1);
    do{
      used[j0]=1;const i0=p[j0];let delta=Infinity,j1=0;
      for(let j=1;j<=n;j++)if(!used[j]){
        const c=cost[i0-1][j-1]-u[i0]-v[j];
        if(c<min[j]){min[j]=c;way[j]=j0;}
        if(min[j]<delta){delta=min[j];j1=j;}
      }
      for(let j=0;j<=n;j++)if(used[j]){u[p[j]]+=delta;v[j]-=delta;}else min[j]-=delta;
      j0=j1;
    }while(p[j0]!==0);
    do{const j1=way[j0];p[j0]=p[j1];j0=j1;}while(j0!==0);
  }
  const assigned=[];
  for(let j=1;j<=n;j++)assigned[p[j]-1]=slots[j-1];
  return assigned;
}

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
  if(groups.some(g=>!g.n||g.index<0))throw Error("Faixa sem origem de Cpro");
  const roots=groups.map(g=>Array.from(xyz.subarray(3*g.index,3*g.index+3)));
  const offsets=distribuirCanais(roots,z,-y);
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
    const p=roots[band];
    // Preserve the ordering as the separated bands gather into the fascicle.
    // All shaping distances are visual, not an anatomical or PCRT parameter.
    const [oy,oz]=offsets[band];
    const trunk=[x+sg*4.2,z+oy,-y+oz];
    const end=[nx-sg*(lateralRadius+.25),nz+oy*1.65,-ny+oz*1.65];
    const fan=go(p,[p[0]+sg*1.4,p[1],p[2]],
      [trunk[0]-sg*1.35,trunk[1],trunk[2]],trunk,14);
    const bundle=go(trunk,[trunk[0]+sg*4.3,trunk[1],trunk[2]],
      [lerp(trunk[0],end[0],.69),end[1]+.35,end[2]],end,24);
    return [{band,points:[p,...fan,...bundle]}];
  });
}
