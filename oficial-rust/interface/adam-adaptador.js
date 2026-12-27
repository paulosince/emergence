import {criarAmbienteAdam} from "./adam-ambiente.js?v=16";
import {componentesV19} from "../../bancada-v20/v19-componentes.js?v=coclea19";
import {mapaSdom} from "./adam-atlas.js?v=15";
import {loadCochlearReference} from "../../bancada-v20/geometria-coclear.js";
const raw = async name => {
  const response=await fetch(new URL(name,new URL("../../bancada-v20/",import.meta.url)));
  if(!response.ok)throw new Error("Recurso da cena: "+name);
  return response.arrayBuffer();
};
// Mantém os triângulos e suas posições. Mistura a normal suave com a de cada face.
function facetarRegioes(T,grupo,dados){
  const regioes=grupo.children.filter(o=>o.isMesh&&o.material.isMeshStandardMaterial&&o.geometry.boundingBox);
  for(const [i,r] of dados.meshes.entries()){
    const o=regioes[i];
    if(!o?.geometry.index||o.geometry.index.count!==atob(r.index).length/2)continue;
    const original=o.geometry,geo=original.toNonIndexed(),suave=geo.attributes.normal.clone();
    geo.computeVertexNormals();
    const n=geo.attributes.normal,a=new T.Vector3(),b=new T.Vector3();
    for(let j=0;j<n.count;j++){
      a.fromBufferAttribute(suave,j).lerp(b.fromBufferAttribute(n,j),.56).normalize();
      n.setXYZ(j,a.x,a.y,a.z);
    }
    o.geometry=geo;original.dispose();
    o.material.roughness=.55;
  }
}
export async function createScene(placeholder) {
  const palco=placeholder.parentElement;
  placeholder.remove();
  palco.id="palco";
  const v=await componentesV19(palco), {THREE,cena,camera,ctrl,cor,bolas,tubos}=v;
  const ambiente=await criarAmbienteAdam(THREE,v).catch(error=>{
    console.warn("Ambiente de referência indisponível:",error);
    return null;
  });
  if(ambiente)ctrl.maxDistance=18000;
  const cochlearReference=await loadCochlearReference();
  const {positions:esq,bands:bandas,n}=cochlearReference;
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
  const replayLabels=[
    v.rotulo("Cóclea E",-v.meia,5,0,380),
    v.rotulo("Cóclea D",v.meia,5,0,380),
    v.rotulo("Microfone E",v.MIC_ESP.x-1,-3,0,130),
    v.rotulo("Microfone D",-v.MIC_ESP.x+1,-3,0,130),
    v.rotulo("Fonte sonora E",v.ALTO[0].x,70,0),
    v.rotulo("Fonte sonora D",v.ALTO[1].x,70,0)
  ];
  v.canvas.setAttribute("aria-label","Cena tridimensional original do EMERGENCE");v.canvas.setAttribute("role","img");
  const sala=[400,900,1900];
  const nucleiLabels=[v.rotulo("Núcleo coclear E",0,0,0),v.rotulo("Núcleo coclear D",0,0,0)];
  nucleiLabels.forEach(label=>{label.oculto=true;});
  let integral=null;
  let ondas=false;
  let growth=null, localGrowth=null, disputes=null, nascimento=null, atlasData=null, pilot=null, transduction=null, soundOutside=false, lastWaves=null, brilhoAuditivo=0;
  let initialPoints=[], overview=true, atlas=null, atlasActive=false, atlasFocus="mapa", hidden=[];
  let follow=null;
  let frame=0, visible=true, model, objetos=[], dynamic={}, audioData, audioClock=0, simClock=0, lastStamp="";
  const deck=new Map();
  const stage=(x,y,z)=>[x/2.45,z/2.45,-y/2.45];
  function mesh(centres,r,min,c,active,form=0){
    const m=bolas(Float32Array.from(centres),r,min,c,active,form);cena.add(m);objetos.push(m);return m;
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
    if(atlasActive){
      nascimento?.update(simClock,camera,ctrl);
      if(follow){
        if(simClock*1000>follow.end||simClock*1000<follow.start-750)follow=null;
        else {
          const at=simClock*1000,a=follow.points;
          let l=0,h=a.length;while(l<h){const i=(l+h)>>>1;if(a[i][0]<=at)l=i+1;else h=i;}
          const b=a[Math.min(l,a.length-1)], c=a[Math.max(0,l-1)], f=b===c?0:Math.max(0,Math.min(1,(at-c[0])/(b[0]-c[0])));
          const target=new THREE.Vector3(...c.slice(1).map((x,j)=>x+(b[j+1]-x)*f));
          camera.position.add(target.clone().sub(ctrl.target));ctrl.target.copy(target);camera.lookAt(ctrl.target);
        }
      }
      atlas.update();atlas.marcarCriadoras(simClock*1000);growth?.update(simClock);pilot?.update(simClock);disputes?.update(simClock);
      const d=transduction;
      const frame=d&&simClock>0&&simClock<d.dur?Math.min(d.NF-1,Math.floor(simClock/d.FR)):-1;
      atlas.luzV18(d,frame);
      brilhoAuditivo=0;
      if(frame>=0&&d?.green)for(const ear of d.green)for(const dose of ear.subarray(frame*64,(frame+1)*64))brilhoAuditivo=Math.max(brilhoAuditivo,dose);
      const p=camera.position;
      soundOutside=ondas&&Boolean(frame>=0&&atlas.exterior(p.x,p.y,p.z));
      if(soundOutside&&lastWaves!==simClock){
        v.tempo(simClock);v.moverOndas(simClock,{...d,foraDaCabeca:atlas.exterior,escala:.8});lastWaves=simClock;
      }
      return;
    }
    if(!model)return;
    const stamp=[simClock,audioClock].join("/");
    if(stamp===lastStamp)return;lastStamp=stamp;
    overwrite(dynamic.tips,model.tips??[],12,3,true);
    overwrite(dynamic.ustr,model.newStructural,model.newStructural.length/3,3,false);
    const time=simClock;
    for(let i=0;i<dynamic.uint.luz.length;i++){
      const d=time-model.units[4*i+3];
      dynamic.uint.luz[i]=d<0?-1:d<1.5?.85:0;
    }
    dynamic.uint.aLuz.needsUpdate=true;
    for(const l of [dynamic.nerve,dynamic.links])if(l)l.material.uniforms.uT.value=time;
    light();
  }
  function fitBothNuclei(){
    // Fit the actual initial centres, not a guessed default orbit. Side labels
    // are included in the bounds so portrait screens still retain both nuclei.
    const points=[...initialPoints,[-v.meia,5,0],[v.meia,5,0]];
    for(const l of nucleiLabels)if(!l.oculto)points.push(l.v.toArray());
    const back=new THREE.Vector3(0,.22,1).normalize();
    const up=new THREE.Vector3(0,back.z,-back.y);
    const point=new THREE.Vector3();
    let xmin=Infinity,xmax=-Infinity,ymin=Infinity,ymax=-Infinity;
    for(const p of points){
      const y=point.fromArray(p).dot(up);
      xmin=Math.min(xmin,p[0]);xmax=Math.max(xmax,p[0]);
      ymin=Math.min(ymin,y);ymax=Math.max(ymax,y);
    }
    const target=new THREE.Vector3((xmin+xmax)/2,0,0).addScaledVector(up,(ymin+ymax)/2-3);
    const tan=Math.tan(camera.fov*Math.PI/360), aspect=Math.max(.20,camera.aspect);
    let distance=35;
    for(const p of points){
      point.fromArray(p).sub(target);
      const depth=point.dot(back);
      distance=Math.max(distance,depth+(Math.abs(point.x)+4)/(.83*tan*aspect),
        depth+(Math.abs(point.dot(up))+3)/(.61*tan));
    }
    ctrl.target.copy(target);camera.position.copy(target).addScaledVector(back,distance);
    ctrl.update();
  }
  function focusGrowthFixture(){
    const d=localGrowth.camera_span_mm;
    overview=false;ctrl.target.fromArray(localGrowth.focus_mm);
    const k=Math.max(1,1.2/Math.max(.35,camera.aspect));
    // Tilt the collision fixture enough to read the Z clearance between
    // the ascending and descending shafts before the first orbit.
    const view=localGrowth.fixture==="exploracao-local-colisao"?new THREE.Vector3(-.10,-.53,1):
      ["colisao-local","colisao-tateio"].includes(localGrowth.fixture)?
      new THREE.Vector3(-.16,1.13,1).setLength(Math.hypot(.10,.28,1)):
      new THREE.Vector3(-.10,.28,1);
    camera.position.copy(ctrl.target).addScaledVector(view,d*k);
    ctrl.update();schedule();
  }
  function focus(name){
    nascimento?.releaseCamera();
    if(atlasActive&&name==="sala"&&ambiente){overview=false;ambiente.enquadrar();schedule();return;}
    if(localGrowth){focusGrowthFixture();return;}
    if(atlasActive){overview=true;atlasFocus=name==="tronco"?"tronco":"mapa";atlas.focus(atlasFocus);schedule();return;}
    overview=name!=="sala";
    if(overview)fitBothNuclei();
    else {
      const target=[400,0,0], k=Math.max(1,1.45/Math.max(.25,camera.aspect));
      ctrl.target.set(...target);camera.position.set(...sala.map((v,i)=>target[i]+(v-target[i])*k));ctrl.update();
    }
    schedule();
  }
  function centerAt(x,y){
    nascimento?.releaseCamera();
    overview=false;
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
  const zoomLevel=()=>atlasActive?v.zoomSdomDaCamera():null;
  let lastNotifiedZoom=null;
  function schedule(){if(visible&&!frame)frame=requestAnimationFrame(()=>{
    frame=0;update();ambiente?.atualizar(atlasActive);v.quadroV19(atlasActive,soundOutside?atlas.exterior:null,brilhoAuditivo);
    const z=zoomLevel(),code=z==null?null:Math.round(100*z);
    if(code!==lastNotifiedZoom){
      lastNotifiedZoom=code;window.dispatchEvent(new Event("emergence:camera"));
    }
  });}
  if(ambiente) window.emergenceAmbiente=Object.freeze({
    estado:()=>({...ambiente.estado(),atlas:atlas?.medidas(),direcao:camera.getWorldDirection(new THREE.Vector3()).toArray()}),
    inspecionar:(d=285,perfil=false)=>{if(atlasActive&&Number.isFinite(d)){overview=false;nascimento?.releaseCamera();ambiente.inspecionar(Math.max(1,d),perfil);schedule();}},
    retrato:(perfil=false)=>{if(atlasActive){overview=false;nascimento?.releaseCamera();ambiente.retrato(perfil);schedule();}},
    alternar:()=>{ambiente.alternar();schedule();},
    irParaSala:()=>{if(atlasActive)focus("sala");}
  });
  ctrl.addEventListener("change",schedule);
  ctrl.addEventListener("start",()=>{overview=false;follow=null;nascimento?.releaseCamera();});
  new ResizeObserver(()=>{v.tamanho();if(overview&&!atlasActive)fitBothNuclei();schedule();}).observe(palco);
  v.tamanho();focus("geral");
  function enquadrarV204(lado){
    const f=atlas?.regioesFeixe?.[lado];if(!f)return;
    overview=false;follow=null;
    const x=f.entrada+(f.boca-f.entrada)*.71;
    const p=f.perfil.reduce((a,b)=>Math.abs(a.x-x)<Math.abs(b.x-x)?a:b);
    ctrl.target.set(x,p.y,p.z);
    const d=Math.max(12,Math.min(35,Math.abs(f.boca-f.entrada)*.69));
    camera.position.copy(ctrl.target).add(new THREE.Vector3(0,.25,1).normalize().multiplyScalar(d));
    ctrl.update();schedule();
  }
  return {
    camadas({robo,sala,ondas:exibir,regioes}){
      ambiente?.camadas(robo,sala);ondas=exibir;atlas?.setRegions(regioes);schedule();
    },
    setAtlasRegions(on){if(atlas){atlas.setRegions(on);schedule();}},
    setCocleaCompartilhada(versao){atlas?.setCocleaCompartilhada(versao);schedule();},
    statusCoclea(){return atlas?.statusCoclea();},
    setAtlas(data){
      integral?.dispose();integral=null;
      follow=null;disputes?.dispose();disputes=null;nascimento?.dispose();nascimento=null;atlasData=data;
      pilot?.dispose();pilot=null;transduction=null;lastWaves=null;simClock=0;
      growth?.dispose();growth=null;localGrowth=null;
      ctrl.atlasPinchLivre=true;ctrl.birthNavigation=false;
      atlas?.carregarCriadoras([]);
      ctrl.localGrowthNavigation=false;ctrl.growthFine=false;v.ajustarSensibilidadeCamera();
      if(!atlasActive){
        hidden=cena.children.filter(x=>x!==atlas?.group && x!==ambiente?.grupo).map(x=>[x,x.visible]);
        for(const [x] of hidden)x.visible=false;
      }
      replayLabels.concat(nucleiLabels).forEach(r=>{r.oculto=true;});
      atlasActive=true;
      if(!atlas){atlas=mapaSdom(THREE,v,data,cochlearReference,ambiente);facetarRegioes(THREE,atlas.group,data);}
      atlas.setVisible(true);focus("geral");
    },
    setIntegral(registro,criar){
      if(!atlasActive||!atlas)throw Error("Atlas indisponível");
      integral?.dispose();integral=criar(THREE,atlas.group,registro,atlas.regioesFeixe,on=>atlas.setLayer("cpro",on));
      schedule();
    },
    modoIntegral(interno){integral?.mostrarTrilhas(interno);atlas?.inspecionarCoclea(interno);schedule();},
    mostrarOuvidoIntegral(lado){integral?.setOuvido(lado);if(lado===null)focus("geral");else enquadrarV204(lado);schedule();},
    setTransduction(d){
      transduction=d;lastWaves=null;simClock=0;
      schedule();
    },
    focusCochlea(){follow=null;if(atlasActive){nascimento?.releaseCamera();overview=false;atlas.focusCochlea();schedule();}},
    focusNucleus(side){follow=null;if(atlasActive){nascimento?.releaseCamera();overview=false;atlas.focusNucleus(side);schedule();}},
    async setPilot(trace){
      if(!atlasActive||!atlas)throw Error("Atlas indisponível");
      const {replayPilotoVm}=await import("../../bancada-v20/piloto-vm-replay.js?v=1");
      const next=replayPilotoVm(v,atlas.group,trace);pilot?.dispose();pilot=next;
      transduction=null;simClock=0;overview=false;
      ctrl.target.fromArray(trace.focus_mm);
      camera.position.copy(ctrl.target).add(new THREE.Vector3(...(trace.intervals.length?[.10,.19,.45]:[-.64,1.4,2.4])));
      ctrl.update();schedule();
    },
    async setDispute(trace){
      if(!atlasActive||!atlas)throw Error("Atlas indisponível");
      const {replayDisputas}=await import("../../bancada-v20/disputas-atlas.js?v=1");
      disputes?.dispose();disputes=replayDisputas(THREE,atlas.group,atlasData,cochlearReference,trace);
      simClock=0;overview=false;ctrl.target.copy(disputes.focus);
      const distance=Math.max(.84,.61/Math.max(.24,camera.aspect));
      camera.position.copy(ctrl.target).add(new THREE.Vector3(-.20,.34,1).normalize().multiplyScalar(distance));
      ctrl.update();schedule();
    },
    async setNascimento(data,trace){
      if(!atlasActive||!atlas)throw Error("Atlas indisponível");
      const {replayNascimento}=await import("../../bancada-v20/nascimento-atlas.js?v=8");
      nascimento?.dispose();nascimento=replayNascimento(THREE,atlas.group,atlas,data,trace);
      simClock=0;overview=false;ctrl.birthNavigation=true;
      nascimento.update(0,camera,ctrl);schedule();
    },
    async setGrowth(trace){
      if(!atlasActive||!atlas)throw Error("Mapa indisponível para o registro");
      const {replayCrescimento}=await import(trace.fixture==="v203-auditivo"?"../../bancada-v20/crescimento-replay.js?v=irmas1":"../../bancada-v20/crescimento-replay.js?v=irmas1");
      const local=trace.world==="local-fixture";
      const next=replayCrescimento(v,local?cena:atlas.group,trace,atlas.regioesFeixe);
      growth?.dispose();growth=next;transduction=null;
      localGrowth=local?trace:null;
      atlas.setVisible(!local);
      if(local)focusGrowthFixture();
      atlas.carregarCriadoras(trace.criacao?.map(e=>[e.t,...e.ustr])??(trace.meta?.positions_m?trace.units:[]),!!trace.criacao);
      ctrl.localGrowthNavigation=local;ctrl.growthFine=trace.fixture!=="v203-auditivo";v.ajustarSensibilidadeCamera();
      schedule();
    },
    setLayer(id,on){atlas?.setLayer(id,on);growth?.setLayer?.(id,on);schedule();},
    followUpro(points,start,end,close){
      if(!growth||points.length<2)return;
      const at=points.findLast(row=>row[0]<=start)??points[0];
      overview=false;ctrl.target.fromArray(at,1);
      camera.position.copy(ctrl.target).add(new THREE.Vector3(...(close?[-.06,.05,.30]:[-.6,1.2,3.6])));
      ctrl.update();follow={points,start,end};schedule();
    },
    inspectGrowth(p,close=false){
      follow=null;
      if(!growth)return;
      overview=false;
      ctrl.target.fromArray(p);
      camera.position.copy(ctrl.target).add(new THREE.Vector3(...(close?[-.08,.09,.39]:[-.64,1.4,2.4])));
      ctrl.update();schedule();
    },
    setModel(m){
      integral?.dispose();integral=null;
      disputes?.dispose();disputes=null;nascimento?.dispose();nascimento=null;
      growth?.dispose();growth=null;localGrowth=null;
      ctrl.atlasPinchLivre=false;ctrl.birthNavigation=false;
      ctrl.localGrowthNavigation=false;ctrl.growthFine=false;v.ajustarSensibilidadeCamera();
      if(atlasActive){
        atlasActive=false;atlas.setVisible(false);
        for(const [x,on] of hidden)x.visible=on;
        hidden=[];replayLabels.forEach(r=>{r.oculto=false;});
      }
      for(const e of objetos){cena.remove(e);e.geometry.dispose();e.material.dispose();}
      objetos=[];model=m;lastStamp="";
      dynamic={
       str:mesh(allPoints(m.structural,3),v.R_USTR,4.2,cor("--ustr"),cor("--ustr"),1),
       ustr:mesh(new Float32Array(m.ustr.length*3),v.R_USTR,3.4,cor("--ustr"),cor("--ustr"),1),
       uint:mesh(allPoints(m.units,4),v.R_UINT,1.8,cor("--uint"),cor("--nova")),
       tips:mesh(new Float32Array(36),v.R_UN,2.3,cor("--nova"),cor("--nova")),
       nerve:lines(m.nerve,false),links:lines(m.branches,true)
      };
      // The original star mesh shows a fixed sample of initial Ustrs from frame zero.
      for(const [g,luz] of [[dynamic.str,.32],[dynamic.ustr,.30]]){
        g.luz.fill(luz);g.aLuz.needsUpdate=true;g.material.uniforms.semNevoa.value=.45;
      }
      dynamic.ustr.geometry.instanceCount=0;
      const centres=dynamic.str.geometry.attributes.centro.array;
      initialPoints=Array.from({length:centres.length/3},(_,i)=>Array.from(centres.slice(i*3,i*3+3)));
      for(const [i,sign] of [-1,1].entries()){
        const side=initialPoints.filter(p=>Math.sign(p[0])===sign);
        const label=nucleiLabels[i]; label.oculto=!side.length;
        if(side.length){
          let nearest=Infinity,farthest=-Infinity,upper=-Infinity;
          for(const [x,y] of side){nearest=Math.min(nearest,x);farthest=Math.max(farthest,x);upper=Math.max(upper,y);}
          label.v.set((nearest+farthest)/2,upper+7,0);
        }
      }
      v.tamanho();focus("geral");schedule();
    },
    async audio(work){
      if(!deck.has(work))deck.set(work,raw(work+".nivel.bin").then(makeTexture));
      audioData=await deck.get(work);lastStamp="";schedule();
    },
    time(t,clock=t){integral?.setTempo(t);simClock=t;audioClock=clock;update();schedule();},
    show(on){visible=on;schedule();},refresh:schedule,
    focus,centerAt,zoom(f){overview=false;nascimento?.releaseCamera();
      camera.position.sub(ctrl.target).multiplyScalar(f).add(ctrl.target);ctrl.update();schedule();
    },
    zoomLevel,canvas:v.canvas
  };
}

