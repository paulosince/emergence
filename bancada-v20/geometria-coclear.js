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
