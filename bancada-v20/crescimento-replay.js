// Observação da PCRT: sem buscar alvo, completar trajetos ou criar unidades.
// GPU positions are Float32; encoding preserves those bits, and all clocks.
export function abrirCrescimento(r){
  if(r?.encoding!=="f32-varint-delta-v1")return validarCrescimento(r);
  for(const path of r.paths){
    const raw=atob(path.f32_deltas), initial=path.first;
    if(!Number.isInteger(path.point_count)||path.point_count<1||!(initial?.length===4))throw Error("Caminho incompleto");
    const p=new Float32Array(initial.slice(1));
    const words=new Int32Array(p.buffer);
    let at=0,tick=0;
    function read(){
      let n=0;
      for(let shift=0;shift<=28;shift+=7){
        if(at>=raw.length)throw Error("Caminho truncado");
        const b=raw.charCodeAt(at++);n|=(b&127)<<shift;
        if(b<128)return n>>>0;
      }
      throw Error("Registro inválido");
    }
    const points=[initial];
    for(let i=1;i<path.point_count;i++){
      tick+=read();
      for(let k=0;k<3;k++){const u=read();words[k]+=(u>>>1)^-(u&1);}
      points.push([tick/10,...p]);
    }
    if(at!==raw.length)throw Error("Dados além do caminho");
    path.points=points;
  }
  return validarCrescimento(r);
}
export function validarCrescimento(r){
  const ordered=(xs,n)=>Array.isArray(xs)&&xs.every((x,i)=>
    x.length===n&&x.every(Number.isFinite)&&x[0]>=0&&x[0]<=r.duration_ms&&(!i||x[0]>=xs[i-1][0]));
  if(r?.schema!=="emergence.crescimento.v1"||
     !Number.isFinite(r.duration_ms)||r.duration_ms<=0||
     ![r.release?.radius_mm,r.release?.expiry_ms,r.release?.decay_ms].every(v=>Number.isFinite(v)&&v>0)||
     !Array.isArray(r.focus_mm)||r.focus_mm.length!==3||!r.focus_mm.every(Number.isFinite)||
     !Array.isArray(r.paths)||(r.paths.length===0&&!r.pilotSensor)||
     !r.paths.every(p=>ordered(p.points,4)&&p.points.length>=1)||
     !ordered(r.releases,5)||!r.releases.every(x=>x[4]>0)||!ordered(r.units,4))
    throw Error("Registro da formação inválido");
  return r;
}
export function upper(rows,t){
  let lo=0,hi=rows.length;
  while(lo<hi){const m=(lo+hi)>>>1;if(rows[m][0]<=t)lo=m+1;else hi=m;}
  return lo;
}
function cameraEmCabeca(p){
  // Same enclosure as the SDOM's displayed head; not a sound boundary.
  return p.y>=-23&&(p.x/56)**2+((p.y-19)/64)**2+((p.z+2)/65)**2<=1;
}
// Use the logged polyline as the centerline. No spline, added bends, or new time samples.
export function volumeUpro(T,records,radius,sides=8){
  const points=records.filter((p,i)=>!i||Math.hypot(p[1]-records[i-1][1],p[2]-records[i-1][2],p[3]-records[i-1][3])>1e-9);
  const centers=points.map(p=>new T.Vector3(p[1],p[2],p[3]));
  const vertices=new Float32Array(points.length*sides*3),normals=new Float32Array(vertices.length),indices=[];
  const t=new T.Vector3(), inDir=new T.Vector3(),outDir=new T.Vector3(),u=new T.Vector3(),v=new T.Vector3();
  for(let i=0;i<points.length;i++){
    const p=centers[i];
    inDir.subVectors(p,centers[Math.max(0,i-1)]).normalize();
    outDir.subVectors(centers[Math.min(i+1,points.length-1)],p).normalize();
    t.addVectors(inDir,outDir);
    if(t.lengthSq()<1e-10)t.copy(outDir.lengthSq()?outDir:inDir);
    if(!t.lengthSq())t.set(0,0,1);
    t.normalize();
    u.addScaledVector(t,-u.dot(t));
    if(u.lengthSq()<1e-10){
      u.set(Math.abs(t.x)<.8?1:0,Math.abs(t.x)<.8?0:1,0);
      u.addScaledVector(t,-u.dot(t));
    }
    u.normalize();v.crossVectors(t,u).normalize();
    for(let j=0;j<sides;j++){
      const alpha=2*Math.PI*j/sides, c=Math.cos(alpha),s=Math.sin(alpha),k=(i*sides+j)*3;
      normals[k]=c*u.x+s*v.x;normals[k+1]=c*u.y+s*v.y;normals[k+2]=c*u.z+s*v.z;
      vertices[k]=p.x+radius*normals[k];vertices[k+1]=p.y+radius*normals[k+1];vertices[k+2]=p.z+radius*normals[k+2];
      if(i+1<points.length){
        const a=i*sides+j,b=i*sides+(j+1)%sides,d=a+sides,e=b+sides;
        indices.push(a,b,d,b,e,d);
      }
    }
  }
  const geometry=new T.BufferGeometry();
  geometry.setAttribute("position",new T.BufferAttribute(vertices,3));
  geometry.setAttribute("normal",new T.BufferAttribute(normals,3));
  geometry.setIndex(indices);geometry.setDrawRange(0,0);
  return {geometry,points,centers,stride:sides*6};
}
export function replayCrescimento(v,group,r){
  abrirCrescimento(r);
  const T=v.THREE, layer=new T.Group();
  group.add(layer);
  const shell=new T.ShaderMaterial({
    vertexShader:`varying vec3 n;
      void main(){n=normalize(normalMatrix*normal);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
    fragmentShader:`varying vec3 n;
      void main(){vec3 u=normalize(n);float light=.28+.63*max(0.,dot(u,normalize(vec3(-.38,.66,.64))));
        gl_FragColor=vec4(vec3(.34,.73,.96)*light+vec3(.035,.075,.10),1.);}`
  });
  const tipGeometry=new T.SphereGeometry(v.W_UPRO/2,8,6);
  const wires=r.paths.map(({points:p})=>{
    const w=volumeUpro(T,p,v.W_UPRO/2), tube=new T.Mesh(w.geometry,shell), tip=new T.Mesh(tipGeometry,shell);
    tube.frustumCulled=false;tip.visible=false;layer.add(tube,tip);
    return {...w,tip,lastN:-1};
  });
  const {radius_mm:radius,expiry_ms:expiry,decay_ms:decay}=r.release;
  let cap=1;for(let j=0;j<r.releases.length;j++)cap=Math.max(cap,j+1-upper(r.releases,r.releases[j][0]-expiry));
  const centers=new Float32Array(cap*3), weights=new Float32Array(cap);
  const g=new T.InstancedBufferGeometry();
  g.setAttribute("position",new T.Float32BufferAttribute([-1,-1,0,1,-1,0,1,1,0,-1,1,0],3));g.setIndex([0,1,2,0,2,3]);
  const cc=new T.InstancedBufferAttribute(centers,3).setUsage(T.DynamicDrawUsage);
  const ww=new T.InstancedBufferAttribute(weights,1).setUsage(T.DynamicDrawUsage);
  g.setAttribute("centro",cc);g.setAttribute("massa",ww);g.instanceCount=0;
  // An optically thin projection of the actual compact spatial kernel.
  // Integral of (1-r²/R²)^2 through the sphere, normalized by 16R/15.
  // It changes intensity with age/magnitude; the model does not expand R.
  const field=new T.Mesh(g,new T.ShaderMaterial({
    uniforms:{radius:{value:radius}},
    vertexShader:`attribute vec3 centro; attribute float massa; uniform float radius;
      varying vec3 vC,vRay; varying float vM;
      void main(){
        vec4 c=modelViewMatrix*vec4(centro,1.0);
        vec4 p=c;
        float guard=(-c.z>radius)? (length(c.xyz)+radius)/max(.0001,-c.z-radius): 1.0;
        p.xy+=position.xy*radius*guard;
        vC=c.xyz;vRay=p.xyz;vM=massa;gl_Position=projectionMatrix*p;
      }`,
    fragmentShader:`uniform float radius; varying vec3 vC,vRay; varying float vM;
      void main(){
        vec3 ray=normalize(vRay);
        float along=dot(vC,ray);
        vec3 delta=vC-along*ray;
        float a=max(1.0-dot(delta,delta)/(radius*radius),0.0);
        if(a<=0.0||along<=0.0)discard;
        float intensity=vM*a*a*sqrt(a);
        gl_FragColor=vec4(.22,1.0,.57,1.0-exp(-intensity*.68));
      }`,
    transparent:true, depthWrite:false, blending:T.AdditiveBlending
  }));
  field.frustumCulled=false;layer.add(field);
  const units=v.bolas(Float32Array.from(r.units.flatMap(p=>p.slice(1))),v.R_UINT,1.8,v.cor("--uint"),v.cor("--nova"));
  units.luz.fill(.85);units.aLuz.needsUpdate=true;units.geometry.instanceCount=0;layer.add(units);
  let last=-1;
  return {update(seconds){
    const t=seconds*1000;
    if(t!==last){
      for(const w of wires){
        const n=upper(w.points,t);if(n===w.lastN)continue;w.lastN=n;
        w.geometry.setDrawRange(0,Math.max(0,n-1)*w.stride);
        w.tip.visible=n>0;if(n>0)w.tip.position.copy(w.centers[n-1]);
      }
      units.geometry.instanceCount=upper(r.units,t);
      const end=upper(r.releases,t),start=upper(r.releases,t-expiry);
      for(let j=start;j<end;j++){
        const e=r.releases[j];centers.set(e.slice(1,4),(j-start)*3);
        weights[j-start]=e[4]*Math.exp(-(t-e[0])/decay);
      }
      g.instanceCount=end-start;cc.needsUpdate=ww.needsUpdate=true;last=t;
    }
    // No chemical field shader outside the close structural view; it is not
    // an acoustic particle emitter. The bench records no air propagation.
    field.visible=g.instanceCount>0&&cameraEmCabeca(v.camera.position)&&v.camera.position.distanceTo(v.ctrl.target)<25;
  }};
}
