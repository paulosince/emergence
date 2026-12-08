import {replayCrescimento} from "./crescimento-replay.js?v=2";
// Only the detector intervals. Not marks of acceptance or new units.
export function sensorsAt(pilot, ms){
  const tick=Math.floor(ms/pilot.tick_ms+1e-8), active=new Set();
  for(const [start,end,index] of pilot.intervals)
    if(tick>=start&&tick<end)active.add(index);
  return active;
}
export function replayPilotoVm(v,group,p){
  if(p?.pilotSensor!==true||p.paths?.length!==0||p.units?.length!==0||
     !Number.isFinite(p.tick_ms)||p.tick_ms<=0||!Array.isArray(p.positions)||
     !Array.isArray(p.intervals)||!p.intervals.every(([a,b,c])=>Number.isInteger(a)&&Number.isInteger(b)&&
       Number.isInteger(c)&&a>=0&&b>a&&b*p.tick_ms<=p.duration_ms&&c>=0&&c<p.positions.length))
    throw Error("Registro de detecção inválido");
  const layer=new v.THREE.Group();group.add(layer);
  const glut=replayCrescimento(v,layer,p), amber=new v.THREE.Color("#ffbd61");
  const marks=v.bolas(new Float32Array(Math.max(1,p.positions.length)*3),.004,1.8,amber,amber);
  marks.luz.fill(.92);marks.aLuz.needsUpdate=true;marks.geometry.instanceCount=0;
  marks.material.uniforms.semNevoa.value=.40;layer.add(marks);
  let last=-1;
  return {
    update(t){
      glut.update(t);
      if(t===last)return;
      last=t;
      const active=sensorsAt(p,t*1000), a=marks.geometry.attributes.centro;
      let n=0;
      for(const j of active)a.setXYZ(n++,...p.positions[j]);
      a.needsUpdate=true;
      marks.geometry.instanceCount=n;
    },
    dispose(){group.remove(layer);layer.traverse(o=>{o.geometry?.dispose();o.material?.dispose();});}
  };
}
