// Display of the recorded synthetic bench. One rigid orientation and uniform
// scale at a visual Cpro mouth; no integration, physics, or trajectory synthesis.
import {feixeCoclear} from "./feixe-coclear.js";
import {eixosNucleo} from "./ustr-iniciais.js";

const COLORS=[0x57dcc7,0x71aaff,0xb7a1fa,0xffab78];
const START_Z=-3.85, SCALE=.045, DT=.15;
export const duracaoDisputa=60*DT;
export function validarDisputas(data){
  const point=p=>Array.isArray(p)&&p.length===3&&p.every(Number.isFinite);
  if(data?.schema!=="emergence.disputas-atlas.v1"||data.steps!==60||data.cases?.length!==7||
    new Set(data.cases.map(c=>c.id)).size!==7||data.cases.some(c=>!/^disputa-[a-z-]+$/.test(c.id)||
      c.frames?.length!==61||c.frames.some(r=>r.length!==4||!r.every(point))||
      !c.targets?.every(point)||c.hits?.length!==4||c.hits.some((h,i)=>h&&(!Number.isInteger(h.tick)||h.tick<1||h.tick>60||
        !c.targets[h.target]||!point(h.at)||h.at.some((x,j)=>Math.abs(x-c.frames[h.tick][i][j])>0.000051)))||
      !c.sources?.every(s=>point(s.p)&&[s.amp,s.at,s.end].every(Number.isFinite)&&s.at<s.end)))
    throw Error("Registro da bancada inválido");
  return data;
}
export function replayDisputas(T,parent,atlas,reference,trace){
  const side=0,[ra]=eixosNucleo(atlas.cn_reference_mm3);
  const guide=feixeCoclear(reference,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra).find(r=>r.band===32);
  if(!guide)throw Error("Saída de referência indisponível");
  const origin=new T.Vector3(...guide.points.at(-1));
  const forward=origin.clone().sub(new T.Vector3(...guide.points.at(-2))).normalize();
  const vertical=new T.Vector3(0,1,0).addScaledVector(forward,-forward.y).normalize();
  const transverse=forward.clone().cross(vertical).normalize();
  const world=([x,y,z])=>origin.clone().addScaledVector(forward,(z-START_Z)*SCALE)
    .addScaledVector(vertical,x*SCALE).addScaledVector(transverse,y*SCALE);
  const group=new T.Group();group.name="Replay sintético · disputas de guiamento";parent.add(group);
  const markColor=0xffd994;
  const Y=new T.Vector3(0,1,0);
  const geomSegment=new T.CylinderGeometry(.087*SCALE,.087*SCALE,1,9);
  // Closed concave tip: the outer wall flares and turns back inside the rim.
  const geomCup=new T.LatheGeometry([[.070,-.21],[.155,-.028],[.150,0],[.108,-.009],[.047,-.075],[0,-.090]]
    .map(([x,y])=>new T.Vector2(x*SCALE,y*SCALE)),24);
  const geomUint=new T.SphereGeometry(.70*SCALE,28,20);
  const geomHit=new T.SphereGeometry(.077*SCALE,16,12);
  const markerMat=new T.MeshBasicMaterial({color:markColor});
  const cupMat=c=>new T.MeshStandardMaterial({color:c,side:T.DoubleSide,roughness:.68,emissive:c,emissiveIntensity:.36});
  const uintMat=new T.MeshStandardMaterial({color:0xb996e6,roughness:.63,emissive:0x624595,emissiveIntensity:.38});
  for(const p of trace.targets){
    const m=new T.Mesh(geomUint,uintMat);m.position.copy(world(p));group.add(m);
  }
  const rings=trace.sources.map(s=>{
    const geometry=new T.TorusGeometry(.90*SCALE,.020*SCALE,8,32);
    const material=new T.MeshBasicMaterial({color:0xf3ba74,transparent:true,opacity:Math.min(.76,s.amp*.52)});
    const m=new T.Mesh(geometry,material);m.position.copy(world(s.p));m.quaternion.setFromUnitVectors(new T.Vector3(0,0,1),forward);
    group.add(m);return {m,s};
  });
  const rows=COLORS.map((color,i)=>{
    const centers=trace.frames.map(frame=>world(frame[i]));
    const mat=cupMat(color), cap=new T.Mesh(geomCup,mat);
    const pin=new T.Mesh(geomHit,markerMat);group.add(cap,pin);
    if(trace.hits[i])pin.position.copy(world(trace.hits[i].at));
    const segments=centers.slice(1).map((end,k)=>{
      const start=centers[k],v=end.clone().sub(start),length=v.length();
      if(length<1e-8)return null;
      const m=new T.Mesh(geomSegment,mat);m.position.copy(start).addScaledVector(v,.5);
      m.quaternion.setFromUnitVectors(Y,v.normalize());m.scale.y=length;group.add(m);return m;
    });
    return {centers,cap,pin,segments};
  });
  let last=-1;
  function update(t){
    const tick=Math.min(60,Math.max(0,Math.floor(t/DT+1e-8)));if(last===tick)return;last=tick;
    rings.forEach(({m,s})=>{m.visible=s.at<=tick+24&&tick+24<s.end;});
    rows.forEach(({centers,cap,pin,segments},i)=>{
      segments.forEach((m,k)=>{if(m)m.visible=k<tick;});
      cap.position.copy(centers[tick]);
      let k=tick;while(k&&centers[k-1].distanceToSquared(centers[tick])<1e-16)k--;
      const axis=k?centers[tick].clone().sub(centers[k-1]).normalize():forward;
      cap.quaternion.setFromUnitVectors(Y,axis);
      pin.visible=!!trace.hits[i]&&trace.hits[i].tick<=tick;
    });
  }
  update(0);
  const focus=world([0,.25,1.25]);
  return {group,focus,update,dispose(){
    const geometry=new Set(),materials=new Set();
    group.traverse(n=>{if(n.geometry)geometry.add(n.geometry);if(n.material)materials.add(n.material);});
    geometry.forEach(x=>x.dispose());materials.forEach(x=>x.dispose());group.removeFromParent();
  }};
}
