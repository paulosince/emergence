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

// Visual link only. Shares the endpoints of this Utrd, never the Cpro path.
export function caboMicrofone(xyz,bands,mic){
  const base=Math.max(...bands);
  let idx=-1, distance=Infinity;
  for(let k=0;k<bands.length;k++){
    if(bands[k]!==base)continue;
    const d=(xyz[3*k]-mic[0])**2+(xyz[3*k+1]-mic[1])**2+(xyz[3*k+2]-mic[2])**2;
    if(d<distance){idx=k;distance=d;}
  }
  if(idx<0)throw Error("Ponto basal da cóclea ausente");
  const end=Array.from(xyz.slice(3*idx,3*idx+3));
  const interp=(f,dy,dz)=>[mic[0]+f*(end[0]-mic[0]),mic[1]+f*(end[1]-mic[1])+dy,mic[2]+f*(end[2]-mic[2])+dz];
  return [mic,interp(.30,-.52,.32),interp(.73,-.16,.22),end];
}
export function amostrarCabo(c,n=24){
  return Array.from({length:n+1},(_,i)=>{
    const t=i/n,s=1-t;
    return c[0].map((x,j)=>s**3*x+3*s*s*t*c[1][j]+3*s*t*t*c[2][j]+t**3*c[3][j]);
  });
}
