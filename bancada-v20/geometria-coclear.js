// Static placement of the original V19 cochlear point cloud in the V20 atlas.
// Source coordinates are already mm in Three axes [right, up, posterior].
// Only translation and bilateral reflection: no rescaling or simulated events.
const ANCHOR_X_MM=-49; // nominal center between basal x=-48 and apical x=-50
let reference;
export function loadCochlearReference(){
  if(!reference)reference=fetch(new URL("./v19-origens.bin",import.meta.url)).then(r=>{
    if(!r.ok)throw Error("Geometria coclear: "+r.status);
    return r.arrayBuffer();
  }).then(parseCochlearReference).catch(e=>{reference=null;throw e;});
  return reference;
}
export function parseCochlearReference(buffer){
  const n=buffer.byteLength/13; // 3 float32 (position) + 1 uint8 (band)
  if(n!==21731)throw Error("Geometria coclear incompatível");
  return {positions:new Float32Array(buffer,0,3*n),bands:new Uint8Array(buffer,12*n,n),n};
}
export function placeCochlea({positions},[right,anterior,superior],side){
  const xyz=new Float32Array(positions.length),mirror=side===0?1:-1;
  for(let j=0;j<xyz.length;j+=3){
    xyz[j]=right+mirror*(positions[j]-ANCHOR_X_MM);
    xyz[j+1]=superior+positions[j+1];
    xyz[j+2]=-anterior+positions[j+2];
  }
  return xyz;
}

// Physical point coordinates are unchanged. The same V19 fan now terminates
// on the centers of the 64 bands in the coordinate frame of the V20 atlas.
export function entradaCoclear(xyz,bands,mic,side){
  const groups=Array.from({length:64},()=>({n:0,p:[0,0,0]}));
  for(let i=0;i<bands.length;i++){
    const g=groups[bands[i]];g.n++;
    for(let j=0;j<3;j++)g.p[j]+=xyz[3*i+j];
  }
  if(groups.some(g=>g.n===0))throw Error("Faixa sem ponto transdutivo");
  const ends=groups.map(g=>g.p.map(x=>x/g.n));
  const front=side<0?Math.min(...ends.map(p=>p[0])):Math.max(...ends.map(p=>p[0]));
  const [cy,cz]=[1,2].map(j=>ends.reduce((sum,q)=>sum+q[j],0)/64);
  const hub=[front+side*.60,cy,cz];
  const ctrl=[(mic[0]+hub[0])/2,(mic[1]+hub[1])/2-.65,mic[2]*.4+hub[2]*.6];
  const controls=ends.map(q=>[hub[0]-side*.30,(hub[1]+q[1])*.5,(hub[2]+q[2])*.5]);
  return {mic,hub,ctrl,ends,controls};
}
export function bordasEspiral(xyz,cy,cz){
  // The native sweep already has one x per angular step. Connect the existing
  // inner and outer points to finish the same spiral, not draw a new anatomy.
  const slices=new Map();
  for(let i=0;i<xyz.length;i+=3){
    const p=[xyz[i],xyz[i+1],xyz[i+2]],r=(p[1]-cy)**2+(p[2]-cz)**2;
    let v=slices.get(p[0]);
    if(!v){slices.set(p[0],{inner:p,outer:p,lo:r,hi:r});continue;}
    if(r<v.lo){v.inner=p;v.lo=r;}
    if(r>v.hi){v.outer=p;v.hi=r;}
  }
  return [...slices.values()].sort((a,b)=>a.inner[0]-b.inner[0]);
}

/** Roteamento visual nos eixos da V19: um cabo no eixo, 64 saídas para as faixas. */
export function entradaPeloEixo(entrada,centro){
  const {mic,ends}=entrada;
  const hub=[ends.reduce((a,q)=>a+q[0],0)/ends.length,centro[1],centro[2]];
  const ctrl=mic.map((v,i)=>(v+hub[i])*0.5);
  const controls=ends.map(q=>q.map((v,i)=>hub[i]+(v-hub[i])*(i===0?.46:.21)));
  return {...entrada,hub,ctrl,controls};
}
