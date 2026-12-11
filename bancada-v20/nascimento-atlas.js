// Read-only renderer of an isolated bench, in atlas millimeters. Clock stretched
// for inspection. The creator's animated surface and nucleus are visual only.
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
  // Cut small caps from the drawn surface only where an actual acceptance
  // exists. Their replacement collars meet the sphere with matching normals.
  const R=.032, lip=.00935, cut=.00925, capCos=Math.sqrt(1-(cut/R)**2);
  const caps=Array.from({length:4},()=>new T.Vector3());
  somaMat.onBeforeCompile=shader=>{
    shader.uniforms.uJoinCaps={value:caps};
    shader.uniforms.uJoinCos={value:capCos};
    shader.vertexShader="varying vec3 vJoinPosition;\n"+shader.vertexShader.replace("#include <begin_vertex>",
      "#include <begin_vertex>\nvJoinPosition=position;");
    shader.fragmentShader="varying vec3 vJoinPosition;\nuniform vec3 uJoinCaps[4];\nuniform float uJoinCos;\n"+
      shader.fragmentShader.replace("#include <clipping_planes_fragment>",`#include <clipping_planes_fragment>
      vec3 joinDir=normalize(vJoinPosition);
      for(int j=0;j<4;j++){if(dot(joinDir,uJoinCaps[j])>uJoinCos)discard;}`);
  };
  const cell=new T.Mesh(new T.SphereGeometry(1,112,72),somaMat), nucleus=new T.Mesh(sphere,nucleusMat);
  cell.renderOrder=4;nucleus.scale.setScalar(.42);nucleus.position.copy(bornAxis).multiplyScalar(-.12);
  born.add(nucleus,cell);
  const parentMat=material(pink);
  const creator=new T.Group();group.add(creator);
  const body=new T.Mesh(sphere,parentMat);body.scale.set(.0091,.0080,.0087);creator.add(body);
  const Y=new T.Vector3(0,1,0);
  const n=bornAxis.clone().cross(new T.Vector3(0,1,0)).normalize(), b=bornAxis.clone().cross(n).normalize();
  const tentacles=[];
  // Drawn locally only while the corresponding real atlas instance is hidden.
  const spikeGeo=new T.LatheGeometry([[.0031,0],[.00255,.002],[.00155,.0062],[.00071,.0105],[0,.0118]]
    .map(([r,h])=>new T.Vector2(r,h)),14);
  for(let i=0;i<12;i++){
    const phi=i*Math.PI*(3-Math.sqrt(5)), h=1-2*(i+.5)/12, w=Math.sqrt(1-h*h);
    const axis=bornAxis.clone().multiplyScalar(h).addScaledVector(n,w*Math.cos(phi)).addScaledVector(b,w*Math.sin(phi));
    const side=axis.clone().addScaledVector(bornAxis,-h).normalize();
    const m=new T.Mesh(spikeGeo,parentMat);creator.add(m);tentacles.push({m,axis,side,h});
  }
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
  let tick=-1, hides=false;
  function update(t){
    const q=Math.max(0,Math.min(d.steps,t*d.steps/d.duration));
    const i=Math.floor(q+1e-8), f=c.frames[i], next=c.frames[Math.min(d.steps,i+1)];
    const making=!!birth&&q>=birth.tick&&q<birth.tick+13;
    if(making!==hides){atlas.hideBenchCreator(d.index,making);hides=making;}
    creator.visible=making;
    if(making)for(const {m,axis,side,h} of tentacles){
      const p=Math.sin(Math.PI*Math.min(1,(q-birth.tick)/13));
      const dir=axis.clone().addScaledVector(side,p*Math.max(0,h)*1.55).normalize();
      m.position.copy(dir).multiplyScalar(.0072);m.quaternion.setFromUnitVectors(Y,dir);
    }
    born.visible=!!f.u;
    if(f.u){
      born.position.copy(vec(f.u)).lerp(vec(next.u),q-i);
      const rad=f.u[3]+(next.u[3]-f.u[3])*(q-i);
      born.scale.setScalar(rad);
      const phase=Math.max(0,Math.min(1,(q-birth.tick-6)/6));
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
  return {group,focus:anchor.clone().add(new T.Vector3(0,0,.09)),update,dispose(){
    if(hides)atlas.hideBenchCreator(d.index,false);
    const geoms=new Set(),mats=new Set();
    group.traverse(o=>{if(o.geometry)geoms.add(o.geometry);if(o.material)mats.add(o.material);});
    geoms.forEach(x=>x.dispose());mats.forEach(x=>x.dispose());group.removeFromParent();
  }};
}
