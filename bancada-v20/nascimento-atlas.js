// Read-only renderer of an isolated bench, in atlas millimeters. Clock stretched
// for inspection. The creator's animated surface and nucleus are visual only.
import {RAIO_SOMA_VISUAL_USTR_MM,RAIO_GUIA_USTR_MM,RAIO_INICIAL_UINT_MM} from "./nascimento-medidas.js";
export function validarNascimento(d){
  const point=p=>Array.isArray(p)&&p.length===3&&p.every(Number.isFinite);
  if(d?.schema!=="emergence.v20.2.v1"||!point(d.anchor)||!Number.isInteger(d.index)||d.index<0||
    !Number.isInteger(d.steps)||d.duration<=0||d.cases?.length!==3)throw Error("Registro V20.2 inválido");
  const seen=new Set();
  for(const c of d.cases){
    if(!/^nasce-[a-z]+$/.test(c.id)||seen.has(c.id)||c.frames.length!==d.steps+1||c.frames[0].u!==null)
      throw Error("Ensaio V20.2 inválido");
    seen.add(c.id);
    let birth=null, last=0;const hits=new Set();
    for(const e of c.events){
      const f=c.frames[e.tick];
      if(!Number.isInteger(e.tick)||e.tick<last||!f||!point(e.at))throw Error("Ordem V20.2 inválida");
      last=e.tick;
      if(e.kind==="nascimento"){
        if(birth!==null||!f.u||c.frames[e.tick-1].u)throw Error("Gênese V20.2 inconsistente");
        birth=e.tick;
      }else if(e.kind==="contato"){
        if(!f.u||!f.p[e.upro]||hits.has(e.upro)||
          Math.abs(Math.hypot(...e.at.map((x,i)=>x-f.u[i]))-f.u[3])>2e-6)throw Error("Contato V20.2 inválido");
        hits.add(e.upro);
      }else if((e.kind==="aceite"||e.kind==="recusa")&&!hits.has(e.upro))throw Error("Decisão sem contato");
    }
    c.frames.forEach((f,t)=>{
      if(f.p.length!==4||!f.p.every(point)||(f.u!==null&&(!Array.isArray(f.u)||f.u.length!==4||!f.u.every(Number.isFinite)||f.u[3]<=0))||
         Boolean(f.u)!==(birth!==null&&t>=birth))throw Error("Quadro V20.2 inválido");
      if(f.u&&f.p.some(p=>Math.hypot(...p.map((v,i)=>v-f.u[i]))<f.u[3]-2e-6))throw Error("Penetração V20.2");
    });
  }
  return d;
}

// Presentation clock. The trace and its causal ordering are unchanged.
// Hold more screen time around the recorded birth, in all three controls.
const ENQUADRAMENTO_EXTRA=2.8, AFASTAMENTO_EXTRA=4.9;
export const NASCIMENTO_TEMPO_EXTRA=ENQUADRAMENTO_EXTRA+AFASTAMENTO_EXTRA;
export function passoNascimento(d,t){
  const first=22*d.duration/d.steps, last=36*d.duration/d.steps;
  const rate=(last-first+ENQUADRAMENTO_EXTRA)/(last-first);
  // The six steps around early emergence get additional screen time.
  // The camera and accept cues keep their prior pacing after this interval.
  const start=first+(24-22)*d.duration/d.steps*rate;
  const stop=first+(30-22)*d.duration/d.steps*rate;
  const base=t<=start?t:t>=stop+AFASTAMENTO_EXTRA?t-AFASTAMENTO_EXTRA:
    start+(t-start)*(stop-start)/(stop-start+AFASTAMENTO_EXTRA);
  const raw=base<=first?base:base>=last+ENQUADRAMENTO_EXTRA?base-ENQUADRAMENTO_EXTRA:
    first+(base-first)/rate;
  return Math.max(0,Math.min(d.steps,raw*d.steps/d.duration));
}
export function replayNascimento(T,parent,atlas,d,c){
  const anchor=new T.Vector3(...d.anchor), vec=p=>new T.Vector3(...p.slice(0,3));
  const real=atlas.benchCreator(d.index);
  if(!real||real.distanceTo(anchor)>2e-6)throw Error("Ustr do registro não está no atlas");
  const group=new T.Group();group.name="V20.2 · Nascimento e acoplamento";group.position.copy(anchor);parent.add(group);
  const material=(color,opt={})=>new T.MeshStandardMaterial({color,roughness:.48,metalness:0,...opt});
  const purple=0xb08cf0, pink=atlas.ustrPigment?.getHex()??0x956975;
  const common=material(purple,{emissive:0x7952b8,emissiveIntensity:.20});
  const somaMat=material(purple,{transparent:true,opacity:.86,emissive:0x7952b8,emissiveIntensity:.20});
  const nucleusMat=material(0x9168c4,{roughness:.53});
  const sphere=new T.SphereGeometry(1,40,28);
  const birth=c.events.find(e=>e.kind==="nascimento"), bornAxis=birth?vec(birth.at).normalize():new T.Vector3(0,0,1);
  const born=new T.Group();group.add(born);
  // A world-space annotation, anchored to the existing instance, not a new Ustr.
  const halo=new T.Mesh(new T.RingGeometry(.011,RAIO_GUIA_USTR_MM,56),
    new T.MeshBasicMaterial({color:0xffdfc8,transparent:true,opacity:.72,depthTest:false,depthWrite:false}));
  halo.name="Marca visual da Ustr criadora";halo.renderOrder=8;group.add(halo);
  let autoView=true, prevView=-1, prevAspect=-1;
  const ease=x=>{x=Math.max(0,Math.min(1,x));return x*x*(3-2*x);};
  const wideFocus=anchor.clone().add(new T.Vector3(0,0,.09));
  const nearFocus=anchor.clone().addScaledVector(bornAxis,.025);
  const forward=new T.Vector3(-1,-.45,.08).addScaledVector(bornAxis,
    -new T.Vector3(-1,-.45,.08).dot(bornAxis)).normalize();
  const wideDir=new T.Vector3(-.74,.21,.46).normalize();
  function updateView(q,camera,ctrl){
    if(!camera||!ctrl)return;
    const mix=birth?ease((q-birth.tick-10)/5):1;
    if(autoView&&(mix!==prevView||camera.aspect!==prevAspect)){
      const aspect=Math.max(.24,camera.aspect);
      const nearDist=Math.min(.155,.065/(Math.tan(camera.fov*Math.PI/360)*aspect));
      const wideDist=Math.max(.41,.22/aspect);
      ctrl.target.copy(nearFocus).lerp(wideFocus,mix);
      const offset=forward.clone().multiplyScalar(nearDist).lerp(wideDir.clone().multiplyScalar(wideDist),mix);
      camera.position.copy(ctrl.target).add(offset);ctrl.update();
      prevView=mix;prevAspect=camera.aspect;
    }
    halo.quaternion.copy(camera.quaternion);
  }
  // Cut small caps from the drawn surface only where an actual acceptance
  // exists. Their replacement collars meet the sphere with matching normals.
  const R=.032, lip=.00935, cut=.00925, capCos=Math.sqrt(1-(cut/R)**2);
  const caps=Array.from({length:4},()=>new T.Vector3());
  somaMat.onBeforeCompile=shader=>{
    shader.uniforms.uJoinCaps={value:caps};
    shader.uniforms.uJoinCos={value:capCos};
    shader.uniforms.uBudAnchor={value:anchor};
    shader.uniforms.uParentSurface={value:RAIO_SOMA_VISUAL_USTR_MM};
    // The newborn cap becomes visible only outside the parent's body.
    // The same recorded positions drive this occlusion and the motion.
    shader.vertexShader="varying vec3 vJoinPosition,vBudOffset;\nuniform vec3 uBudAnchor;\n"+
      shader.vertexShader.replace("#include <begin_vertex>",`#include <begin_vertex>
      vJoinPosition=position;
      vBudOffset=(modelMatrix*vec4(transformed,1.0)).xyz-uBudAnchor;`);
    shader.fragmentShader="varying vec3 vJoinPosition,vBudOffset;\nuniform vec3 uJoinCaps[4];\nuniform float uJoinCos,uParentSurface;\n"+
      shader.fragmentShader.replace("#include <clipping_planes_fragment>",`#include <clipping_planes_fragment>
      if(dot(vBudOffset,vBudOffset)<uParentSurface*uParentSurface)discard;
      vec3 joinDir=normalize(vJoinPosition);
      for(int j=0;j<4;j++){if(dot(joinDir,uJoinCaps[j])>uJoinCos)discard;}`);
  };
  const cell=new T.Mesh(new T.SphereGeometry(1,112,72),somaMat), nucleus=new T.Mesh(sphere,nucleusMat);
  cell.renderOrder=4;nucleus.scale.setScalar(.42);nucleus.position.copy(bornAxis).multiplyScalar(-.12);
  born.add(nucleus,cell);
  const Y=new T.Vector3(0,1,0);
  const tipGeo=new T.LatheGeometry([[.0034,-.008],[.00345,-.004],[.0063,-.001],[.0061,0],[.003,-.0013],[0,-.0021]]
    .map(([r,h])=>new T.Vector2(r,h)),24);
  const dome=r=>R-Math.sqrt(R*R-r*r);
  const pole=lip+.00016;
  const end=dome(lip)-.000075;
  const slope=lip/Math.sqrt(R*R-lip*lip);
  // Cubic fillet: starts tangent to the shaft and ends tangent to the soma.
  // A thin overlap follows the same sphere to cover differences in sampling.
  const curve=new T.CubicBezierCurve(new T.Vector2(.0034,-.017),
    new T.Vector2(.0034,-.0078),new T.Vector2(lip-.0017,end-.0017*slope),
    new T.Vector2(lip,end));
  const fillet=curve.getPoints(32);
  fillet.push(new T.Vector2(pole,dome(pole)-.000075));
  const socketGeo=new T.LatheGeometry(fillet,64);
  const {position:posSocket,normal:normalSocket}=socketGeo.attributes;
  const colors=[];
  for(let i=0;i<posSocket.count;i++){
    const x=posSocket.getX(i), y=posSocket.getY(i), z=posSocket.getZ(i);
    const r=Math.hypot(x,z), f=T.MathUtils.smoothstep(r,.005,cut);
    colors.push(1,1,1,1-(1-somaMat.opacity)*f);
    if(r>=cut){const normal=new T.Vector3(x,y-R,z).normalize();normalSocket.setXYZ(i,normal.x,normal.y,normal.z);}
  }
  socketGeo.setAttribute("color",new T.Float32BufferAttribute(colors,4));
  const socketMat=material(purple,{emissive:0x7952b8,emissiveIntensity:.20,transparent:true,vertexColors:true});
  const rows=c.frames[0].p.map((_,j)=>{
    const points=[vec(c.frames[0].p[j])], sizes=[0];
    for(const f of c.frames.slice(1)){
      const next=vec(f.p[j]);if(next.distanceToSquared(points.at(-1))>1e-14)points.push(next);
      sizes.push(points.length-1);
    }
    // Buffered circular sections follow the recorded centerline, with no
    // spline or repositioning of endpoints. Draw range reveals real chunks.
    const rings=12, pos=[], id=[];
    for(let i=0;i<points.length;i++){
      const p=points[i], tang=points[Math.min(i+1,points.length-1)].clone().sub(points[Math.max(i-1,0)]).normalize();
      const h=tang.clone().cross(Math.abs(tang.y)>.85?new T.Vector3(1,0,0):Y).normalize();
      const k=tang.clone().cross(h).normalize();
      for(let q=0;q<rings;q++){
        const a=2*Math.PI*q/rings;
        pos.push(...p.clone().addScaledVector(h,.0034*Math.cos(a)).addScaledVector(k,.0034*Math.sin(a)).toArray());
        if(i){const l=(i-1)*rings+q,r=(i-1)*rings+(q+1)%rings;
          id.push(l,r,l+rings,r,r+rings,l+rings);}
      }
    }
    const geom=new T.BufferGeometry();geom.setAttribute("position",new T.Float32BufferAttribute(pos,3));
    geom.setIndex(id);geom.computeVertexNormals();
    const m=new T.Mesh(geom,common), tip=new T.Mesh(tipGeo,common), socket=new T.Mesh(socketGeo,socketMat);
    socket.renderOrder=3;
    const accepted=c.events.find(e=>e.kind==="aceite"&&e.upro===j);
    const outward=accepted?vec(accepted.at).sub(vec(c.frames[accepted.tick].u)).normalize():null;
    let trim=points.length-1;
    if(accepted)while(trim>0&&points.at(-1).distanceTo(points[trim])<.010)trim--;
    group.add(m,tip,socket);
    return {points,sizes,geom,tip,socket,accepted,outward,trim};
  });
  let tick=-1, lastPose=0;
  function update(t,camera,ctrl){
    const q=passoNascimento(d,t);
    updateView(q,camera,ctrl);
    halo.visible=!!birth&&q<birth.tick+16;
    halo.material.opacity=.72*(1-ease((q-(birth?.tick??0)-11)/5));
    const i=Math.floor(q+1e-8), f=c.frames[i], next=c.frames[Math.min(d.steps,i+1)];
    // The Ustr is always the original atlas instance, never a proxy.
    const age=birth?q-birth.tick:Infinity;
    const pose=ease((age+2)/2)*(1-ease((age-6)/7));
    if(pose!==lastPose){atlas.poseBenchCreator(d.index,bornAxis,pose);lastPose=pose;}
    born.visible=!!f.u;
    if(f.u){
      born.position.copy(vec(f.u)).lerp(vec(next.u),q-i);
      const rad=f.u[3]+(next.u[3]-f.u[3])*(q-i);
      born.scale.setScalar(rad);
      const phase=Math.max(0,Math.min(1,(rad-RAIO_INICIAL_UINT_MM)/(R-RAIO_INICIAL_UINT_MM)));
      somaMat.color.setHex(pink).lerp(new T.Color(purple),phase);
      nucleus.visible=phase>.7;
    }
    if(tick===i)return;tick=i;
    for(const [j,{points,sizes,geom,tip,socket,accepted,outward,trim}] of rows.entries()){
      const count=sizes[i], p=points[count], old=points[Math.max(0,count-1)];
      const coupled=!!accepted&&accepted.tick<=i;
      geom.setDrawRange(0,(coupled?trim:count)*72);
      if(coupled)caps[j].copy(outward);else caps[j].set(0,0,0);
      tip.visible=!coupled;tip.position.copy(p);
      tip.quaternion.setFromUnitVectors(Y,count?p.clone().sub(old).normalize():new T.Vector3(0,0,-1));
      socket.visible=coupled;
      if(coupled){socket.position.copy(vec(accepted.at));socket.quaternion.setFromUnitVectors(Y,outward.clone().negate());}
    }
  }
  update(0);
  return {group,update,releaseCamera(){autoView=false;},dispose(){
    if(lastPose)atlas.poseBenchCreator(d.index,bornAxis,0);
    const geoms=new Set(),mats=new Set();
    group.traverse(o=>{if(o.geometry)geoms.add(o.geometry);if(o.material)mats.add(o.material);});
    geoms.forEach(x=>x.dispose());mats.forEach(x=>x.dispose());group.removeFromParent();
  }};
}
