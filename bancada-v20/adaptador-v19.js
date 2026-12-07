import {componentesV19} from "./v19-componentes.js?v=9";
const raw = async name => {
  const response=await fetch(new URL(name,import.meta.url));
  if(!response.ok)throw new Error("Recurso da cena: "+name);
  return response.arrayBuffer();
};
export async function createScene(placeholder) {
  const palco=placeholder.parentElement;
  placeholder.remove();
  palco.id="palco";
  const v=await componentesV19(palco), {THREE,cena,camera,ctrl,cor,bolas,tubos}=v;
  const original=await raw("v19-origens.bin"), n=original.byteLength/13;
  const esq=new Float32Array(original,0,3*n), bandas=new Uint8Array(original,12*n,n);
  const dupla=new Float32Array(esq.length*2);dupla.set(esq);
  dupla.set(esq,n*3);for(let j=n*3;j<dupla.length;j+=3)dupla[j]*=-1;
  const anc=new Float32Array(192),nb=new Uint32Array(64);
  for(let i=0;i<n;i++){
    const b=bandas[i];nb[b]++;
    for(let j=0;j<3;j++)anc[b*3+j]+=esq[3*i+j];
  }
  for(let b=0;b<64;b++)for(let j=0;j<3;j++)anc[3*b+j]/=Math.max(1,nb[b]);
  const o=bolas(dupla,v.R_UN,1.6,cor("--ponto"),cor("--excit"));
  const fE=v.fiosEspiral(anc), fD=v.fiosEspiral(anc);
  fE.visible=fD.visible=true;fD.scale.x=-1;
  const col=fD.geometry.attributes.coluna;
  for(let k=0;k<col.count;k++)col.setX(k,col.getX(k)+65);col.needsUpdate=true;
  const mic=v.mics.geometry.attributes.centro;
  mic.setXYZ(0,v.MIC_ESP.x,v.MIC_ESP.y,v.MIC_ESP.z);mic.setXYZ(1,-v.MIC_ESP.x,v.MIC_ESP.y,v.MIC_ESP.z);mic.needsUpdate=true;
  v.pontos.visible=v.ustr.visible=v.grade.visible=v.fios.visible=false;
  cena.add(o);
  v.rotulo("Cóclea E",-v.meia,5,0,380);
  v.rotulo("Cóclea D",v.meia,5,0,380);
  v.rotulo("Microfone E",v.MIC_ESP.x-1,-3,0,130);
  v.rotulo("Microfone D",-v.MIC_ESP.x+1,-3,0,130);
  v.rotulo("Fonte sonora E",v.ALTO[0].x,70,0);
  v.rotulo("Fonte sonora D",v.ALTO[1].x,70,0);
  v.canvas.setAttribute("aria-label","Cena tridimensional original do EMERGENCE");v.canvas.setAttribute("role","img");
  const geral=[0,100,195], sala=[400,900,1900];
  let frame=0, visible=true, model, objetos=[], dynamic={}, audioData, audioClock=0, simClock=0, lastStamp="";
  const deck=new Map();
  const stage=(x,y,z)=>[x/2.45,z/2.45,-y/2.45];
  function mesh(centres,r,min,c,active,form=0){
    const m=bolas(Float32Array.from(centres),r,min,c,active,form);cena.add(m);objetos.push(m);return m;
  }
  // Display-only bridge. The source band comes from the sampled input;
  // the centreline is illustrative and ends exactly where each trace starts.
  function cochlearBundle(bands, origins) {
    if(!bands.length || origins.length !== 8*bands.length ||
       bands.some(b=>!Number.isInteger(b)||b<0||b>=64||!nb[b]))return;
    const p=[],q=[];
    for(let i=0;i<2*bands.length;i++){
      const b=bands[i%bands.length], side=i<bands.length?-1:1;
      const start=new THREE.Vector3(side*Math.abs(anc[3*b]),anc[3*b+1],anc[3*b+2]);
      const end=new THREE.Vector3(...stage(...origins.slice(4*i,4*i+3)));
      const center=new THREE.Vector3(50*side,0,0);
      const bundleExit=new THREE.Vector3(46*side,0,0);
      const curve=new THREE.CatmullRomCurve3([start,center,bundleExit,end]);
      const pts=curve.getPoints(18);
      for(let j=1;j<pts.length;j++){p.push(...pts[j-1].toArray());q.push(...pts[j].toArray());}
    }
    const mesh=tubos(Float32Array.from(p),Float32Array.from(q),v.W_UPRO,.95,[],
      "gl_FragColor=vec4(vec3(0.73,0.86,0.93)*vFog,.58);",{decl:"",corpo:""});
    cena.add(mesh);objetos.push(mesh);
  }
  function allPoints(a,step){
    const v=[];for(let i=0;i<a.length;i+=step)v.push(...stage(a[i],a[i+1],a[i+2]));return v;
  }
  function lines(a, accepted){
    if(!a.length)return null;const p=[],q=[],times=[];
    for(let i=0;i<a.length;i+=7){
      p.push(...stage(a[i],a[i+1],a[i+2]));q.push(...stage(a[i+3],a[i+4],a[i+5]));times.push(a[i+6]);
    }
    const c=accepted?"0.33,0.62,1.0":"0.65,0.34,1.0";
    const m=tubos(Float32Array.from(p),Float32Array.from(q),v.W_UPRO,accepted?1.1:.6,
      [["instante",Float32Array.from(times),1]], 
      "if (vOculto>.5) discard; gl_FragColor=vec4(vec3("+c+")*vFog,"+(accepted?".82":".4")+");",
      {decl:"varying float vOculto;",corpo:"vOculto=float(instante>uT);"});
    cena.add(m);objetos.push(m);return m;
  }
  function overwrite(target,arr,len,arity,tipshade){
    const centre=target.geometry.attributes.centro;
    const n=Math.min(len,arr.length/arity);
    target.geometry.instanceCount=n;
    for(let i=0;i<n;i++){
      const j=i*arity;centre.setXYZ(i,...stage(arr[j],arr[j+1],arr[j+2]));
      if(tipshade)target.luz[i]=i%2===0?.88:.7;
    }
    centre.needsUpdate=true;target.aLuz.needsUpdate=true;
  }
  function makeTexture(raw){
    const base=new Uint8Array(raw),NF=base.length/65,FR=.01,CAN=new Uint8Array(NF*2),data=new Uint8Array(NF*130);
    for(let i=0;i<NF;i++){
      const row=base.subarray(i*65,i*65+65);
      data.set(row,i*130);data.set(row,i*130+65);
      CAN[i]=CAN[NF+i]=row[64];
    }
    const tex=new THREE.DataTexture(data,130,NF,THREE.RedFormat,THREE.UnsignedByteType);
    tex.unpackAlignment=1;tex.magFilter=tex.minFilter=THREE.NearestFilter;tex.needsUpdate=true;
    return {base,NF,FR,CAN,tex};
  }
  const neutral=makeTexture(new Uint8Array(65*2).buffer);
  function light(){
    const F=audioData||neutral, fr=Math.max(0,Math.min(F.NF-1,Math.floor(audioClock/F.FR)));
    const u=v.fios.material.uniforms;
    u.tex.value=F.tex;u.nq.value=F.NF;u.quadro.value=F.FR;u.uT.value=audioClock;u.uTv.value=audioClock;
    v.tempo(audioClock);
    v.moverOndas(audioClock,{...F,escala:.7});
    for(let i=0;i<n;i++)o.luz[i]=o.luz[i+n]=.6*F.base[fr*65+bandas[i]]/255;
    o.aLuz.needsUpdate=true;
    const r=F.CAN[fr]/255;
    v.mics.luz.fill(.30+.7*r);v.mics.aLuz.needsUpdate=true;
    v.altos.luz.fill(.13+.75*r);v.altos.aLuz.needsUpdate=true;
  }
  function update(){
    if(!model)return;
    const stamp=[simClock,audioClock,model.probe?.length??0].join("/");
    if(stamp===lastStamp)return;lastStamp=stamp;
    overwrite(dynamic.tips,model.tips??[],12,3,true);
    overwrite(dynamic.ustr,model.structural,model.structural.length/3,3,false);
    const time=simClock;
    for(let i=0;i<dynamic.uint.luz.length;i++){
      const d=time-model.units[4*i+3];
      dynamic.uint.luz[i]=d<0?-1:d<1.5?.85:0;
    }
    dynamic.uint.aLuz.needsUpdate=true;
    const amber=[],green=[];
    for(let i=0;i<(model.probe??[]).length;i+=4){
      const a=model.probe; (a[i+3]?green:amber).push(a[i],a[i+1],a[i+2]);
    }
    overwrite(dynamic.amber,amber,480,3,false);overwrite(dynamic.green,green,480,3,false);
    dynamic.amber.luz.fill(.71);dynamic.green.luz.fill(.76);
    for(const l of [dynamic.nerve,dynamic.links])if(l)l.material.uniforms.uT.value=time;
    light();
  }
  function focus(name){
    const target=name==="sala"?[400,0,0]:[0,0,0],p=name==="sala"?sala:geral;
    const k=Math.max(1,(name==="sala"?1.45:1.1)/Math.max(.25,camera.aspect));
    ctrl.target.set(...target);camera.position.set(...p.map((v,i)=>target[i]+(v-target[i])*k));ctrl.update();schedule();
  }
  function centerAt(x,y){
    const box=v.canvas.getBoundingClientRect();
    if(!box.width||!box.height)return;
    camera.updateMatrixWorld();
    const ray=new THREE.Raycaster(), normal=camera.getWorldDirection(new THREE.Vector3());
    ray.setFromCamera(new THREE.Vector2((x-box.left)*2/box.width-1,1-(y-box.top)*2/box.height),camera);
    const plane=new THREE.Plane().setFromNormalAndCoplanarPoint(normal,ctrl.target);
    const hit=ray.ray.intersectPlane(plane,new THREE.Vector3());
    if(!hit)return;
    camera.position.add(hit.clone().sub(ctrl.target));
    ctrl.target.copy(hit);ctrl.update();schedule();
  }
  function schedule(){if(visible&&!frame)frame=requestAnimationFrame(()=>{frame=0;update();v.quadroV19();});}
  ctrl.addEventListener("change",schedule);
  new ResizeObserver(()=>{v.tamanho();schedule();}).observe(palco);
  v.tamanho();focus("geral");
  return {
    setModel(m){
      for(const e of objetos){cena.remove(e);e.geometry.dispose();e.material.dispose();}
      objetos=[];model=m;lastStamp="";
      cochlearBundle(m.cochlearBands??[],m.origins);
      dynamic={
       str:mesh(allPoints(m.structural,3),v.R_USTR,2.0,cor("--ustr"),cor("--ustr"),1),
       ustr:mesh(new Float32Array((m.structural.length/3+m.ustr.length)*3),v.R_USTR,2.2,cor("--ustr"),cor("--ustr"),1),
       uint:mesh(allPoints(m.units,4),v.R_UINT,1.8,cor("--uint"),cor("--nova")),
       tips:mesh(new Float32Array(36),v.R_UN,2.3,cor("--excit"),cor("--excit")),
       amber:mesh(new Float32Array(480*3),v.R_UN,2.05,new THREE.Color("#ef9b48"),new THREE.Color("#ef9b48")),
       green:mesh(new Float32Array(480*3),v.R_UN,2.25,new THREE.Color("#53cdb0"),new THREE.Color("#53cdb0")),
       nerve:lines(m.nerve,false),links:lines(m.branches,true)
      };
      dynamic.str.visible=false;dynamic.amber.geometry.instanceCount=0;dynamic.green.geometry.instanceCount=0;
      focus("geral");schedule();
    },
    async audio(work){
      if(!deck.has(work))deck.set(work,raw(work+".nivel.bin").then(makeTexture));
      audioData=await deck.get(work);lastStamp="";schedule();
    },
    time(t,clock=t){simClock=t;audioClock=clock;update();schedule();},
    show(on){visible=on;schedule();},refresh:schedule,
    focus,centerAt,zoom(f){camera.position.sub(ctrl.target).multiplyScalar(f).add(ctrl.target);ctrl.update();schedule();},
    canvas:v.canvas
  };
}
