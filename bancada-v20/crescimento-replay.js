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
     !ordered(r.releases,5)||!r.releases.every(x=>x[4]>0)||!ordered(r.units,4)||
     (r.its_releases!=null&&(!ordered(r.its_releases,5)||!r.its_releases.every(x=>x[4]>0)))||
     (r.extensions!=null&&(!Array.isArray(r.extensions)||!r.extensions.every(e=>
       Number.isInteger(e.unit)&&r.units[e.unit]&&ordered(e.points,4)&&e.points.length>0&&e.points[0][0]>=r.units[e.unit][0]))))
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
        gl_FragColor=vec4(vec3(.70,.42,.96)*light+vec3(.075,.035,.10),1.);}`
  });
  // Intentional display thickness only. Centerlines and hit radii are untouched.
  const displayRadius=v.W_UPRO*1.1;
  const tipGeometry=new T.SphereGeometry(displayRadius,10,8);
  // Growth-cone silhouette: rounded shoulders, taper into the logged shaft.
  // Local +z points along the last logged displacement. All dimensions here are visual.
  const growthCone=new T.LatheGeometry([
    [.72,-4.3],[.88,-3.8],[1.02,-3],[1.23,-2.05],
    [1.72,-1.1],[2.24,-.34],[2.05,.14],[1.23,.61],[0,.82]
  ].map(([rad,z])=>new T.Vector2(rad*displayRadius,z*displayRadius)),16);
  growthCone.rotateX(Math.PI/2);
  growthCone.scale(1,.58,1);
  const membrane=growthCone.getAttribute("position");
  for(let i=0;i<membrane.count;i++){
    const k=membrane.getZ(i)/displayRadius;
    membrane.setX(i,membrane.getX(i)+displayRadius*.22*Math.exp(-.6*(k+.45)**2));
  }
  growthCone.computeVertexNormals();
  // Cosmetic silhouette only. No data is written and no shaft is recorded.
  // Each set uses one shared geometry, posed by the last recorded displacement.
  const filamentMaterial=new T.MeshBasicMaterial({color:0xa989ca});
  const filamentShapes=Array.from({length:6},(_,j)=>{
    const a=j*2.39996323+.38, side=new T.Vector3(Math.cos(a),Math.sin(a),0);
    const length=displayRadius*[1.28,2.75,1.7,3.4,2.34,1.62][j];
    const pitch=[.75,.47,1.04,.57,-.16,.15][j];
    const path=new T.QuadraticBezierCurve3(
      side.clone().multiplyScalar(displayRadius*1.42).setZ(displayRadius*.08),
      side.clone().multiplyScalar(length*.67).setZ(length*(pitch*.55+.11)),
      side.clone().multiplyScalar(length).setZ(length*pitch));
    const mesh=new T.TubeGeometry(path,6,displayRadius*.15,5,false);
    const attr=mesh.attributes.position;
    for(let i=0;i<=6;i++){
      const c=path.getPointAt(i/6), fall=1-.98*i/6;
      for(let j=0;j<=5;j++){
        const k=i*6+j;
        attr.setXYZ(k,c.x+(attr.getX(k)-c.x)*fall,c.y+(attr.getY(k)-c.y)*fall,c.z+(attr.getZ(k)-c.z)*fall);
      }
    }
    return mesh;
  });
  const z=new T.Vector3(0,0,1), direction=new T.Vector3(), prior=new T.Vector3();
  const nearSoma=r.units.map(e=>new T.Vector3(e[1],e[2],e[3]));
  const rSoma=r.soma_radius_mm??v.R_UINT;
  const wires=[...r.paths,...(r.extensions??[])].map(({points:p},i)=>{
    const extending=i>=r.paths.length;
    // A recorded dendritic projection reads as a fine process, not another Upro.
    const w=volumeUpro(T,p,displayRadius*(extending ? .34 : 1),10);
    const tube=new T.Mesh(w.geometry,shell), tip=new T.Mesh(tipGeometry,shell);
    if(extending)tip.scale.setScalar(.34);
    tube.frustumCulled=false;tip.visible=false;layer.add(tube,tip);
    const filaments=extending?null:new T.Group();
    const cone=extending?null:new T.Mesh(growthCone,shell);
    if(filaments){
      cone.visible=false;layer.add(cone);
      filaments.visible=false;
      for(const shape of filamentShapes)filaments.add(new T.Mesh(shape,filamentMaterial));
      layer.add(filaments);
    }
    return {...w,tip,cone,filaments,displayFree:false,turn:0,lastN:-1};
  });
  function chemical(rows,{radius_mm:radius,expiry_ms:expiry,decay_ms:decay},color){
  if(![radius,expiry,decay].every(x=>Number.isFinite(x)&&x>0))throw Error("Parâmetros do campo ausentes");
  
  let cap=1;for(let j=0;j<rows.length;j++)cap=Math.max(cap,j+1-upper(rows,rows[j][0]-expiry));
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
    uniforms:{radius:{value:radius},tint:{value:new T.Vector3(...color)}},
    vertexShader:`attribute vec3 centro; attribute float massa; uniform float radius;
      varying vec3 vC,vRay; varying float vM;
      void main(){
        vec4 c=modelViewMatrix*vec4(centro,1.0);
        vec4 p=c;
        float guard=(-c.z>radius)? (length(c.xyz)+radius)/max(.0001,-c.z-radius): 1.0;
        p.xy+=position.xy*radius*guard;
        vC=c.xyz;vRay=p.xyz;vM=massa;gl_Position=projectionMatrix*p;
      }`,
    fragmentShader:`uniform float radius;uniform vec3 tint; varying vec3 vC,vRay; varying float vM;
      void main(){
        vec3 ray=normalize(vRay);
        float along=dot(vC,ray);
        vec3 delta=vC-along*ray;
        float a=max(1.0-dot(delta,delta)/(radius*radius),0.0);
        if(a<=0.0||along<=0.0)discard;
        float intensity=vM*a*a*sqrt(a);
        gl_FragColor=vec4(tint,1.0-exp(-intensity*2.5));
      }`,
    transparent:true, depthWrite:false, blending:T.AdditiveBlending
  }));
  field.frustumCulled=false;field.renderOrder=5;layer.add(field);
  return {update(t){
    const end=upper(rows,t),start=upper(rows,t-expiry);
    for(let j=start;j<end;j++){
      const e=rows[j];centers[(j-start)*3]=e[1];centers[(j-start)*3+1]=e[2];centers[(j-start)*3+2]=e[3];
      weights[j-start]=e[4]*Math.exp(-(t-e[0])/decay);
    }
    g.instanceCount=end-start;cc.needsUpdate=ww.needsUpdate=true;
  },show(on){field.visible=on&&g.instanceCount>0;}};
  }
  const fields=[chemical(r.releases,r.release,[.21,1,.44])];
  const its=r.its_releases??r.its;
  // The historical sala traces store ITS event rows but not their kernel.
  // Both room runners use C.its = .06 mm and the same 2 ms expiry/decay.
  if(its?.length)fields.push(chemical(its,r.its_releases?r.its:{...r.release,radius_mm:.06},[1,.65,.14]));

  // Sculpted soma: decorative envelope around the logged center, no implied branches.
  const R=r.soma_radius_mm??v.R_UINT;
  const soma=new T.SphereGeometry(R,24,16);
  const a=soma.attributes.position;
  for(let i=0;i<a.count;i++){
    const x=a.getX(i)/R,y=a.getY(i)/R,z=a.getZ(i)/R;
    const local=r.world==="local-fixture";
    // Low-frequency lobes and a subtle membrane relief. In the fixture,
    // all six field receptors remain exactly on the recorded cardinal surface.
    const axisFade=local?Math.pow(Math.max(0,1-Math.max(x*x,y*y,z*z)),.56):1;
    const relief=.16*Math.sin(3.2*x+2.8*y)*Math.cos(3.1*z-y)
      +.066*Math.sin(7*y+3*z)+.033*Math.cos(9*z-4*x+2*y);
    const q=1+relief*axisFade;
    a.setXYZ(i,a.getX(i)*q,a.getY(i)*q*(local?1:.9),a.getZ(i)*q*(local?1:.95));
  }
  soma.computeVertexNormals();
  const units=r.units.map(e=>{
    const m=new T.Mesh(soma,shell);m.position.set(e[1],e[2],e[3]);m.visible=false;layer.add(m);return m;
  });
  let last=-1;
  return {update(seconds){
    const t=seconds*1000;
    if(t!==last){
      for(const w of wires){
        const n=upper(w.points,t);if(n===w.lastN)continue;w.lastN=n;
        w.geometry.setDrawRange(0,Math.max(0,n-1)*w.stride);
        w.tip.visible=n>0;if(n>0)w.tip.position.copy(w.centers[n-1]);
        if(w.filaments){
          w.displayFree=false;
          // Avoid visually suggesting contact with a soma; an extension is never decorated.
          if(n>=2&&n<w.points.length&&!nearSoma.some((c,i)=>
            r.units[i][0]<=t&&c.distanceToSquared(w.tip.position)<(rSoma+displayRadius*6)**2)){
            direction.subVectors(w.centers[n-1],w.centers[n-2]).normalize();
            w.turn=n>2?1-Math.max(-1,Math.min(1,prior.subVectors(w.centers[n-2],w.centers[n-3]).normalize().dot(direction))):0;
            w.filaments.position.copy(w.tip.position);
            w.filaments.quaternion.setFromUnitVectors(z,direction);
            w.displayFree=true;
          }
        }
      }
      const born=upper(r.units,t);
      units.forEach((unit,i)=>{unit.visible=i<born;});
      fields.forEach(field=>field.update(t));last=t;
    }
    // The recorded chemical signal is not an acoustic particle emitter.
    const close=(r.world==="local-fixture"||cameraEmCabeca(v.camera.position))&&v.camera.position.distanceTo(v.ctrl.target)<25;
    fields.forEach(field=>field.show(close));
    const inspect=v.camera.position.distanceTo(v.ctrl.target)<4;
    for(const w of wires)if(w.filaments){
      const lastPoint=w.points[w.lastN-1];
      const active=inspect&&w.displayFree&&!!lastPoint&&t-lastPoint[0]<=Math.max(1.2,(r.chunk_ms??0)*1.5);
      w.filaments.visible=w.cone.visible=active;
      w.tip.visible=w.lastN>0&&!active;
      if(active){
        w.cone.position.copy(w.filaments.position);
        w.cone.quaternion.copy(w.filaments.quaternion);
        // Visual opening and closing only, synchronized to recorded steps.
        const previous=w.points[w.lastN-2][0];
        const p=Math.max(0,Math.min(1,(t-lastPoint[0])/Math.max(.1,lastPoint[0]-previous)));
        w.filaments.children.forEach((f,k)=>{
          const envelope=Math.sin(Math.PI*Math.min(1,p*(1+.08*k)));
          const extension=.36+.47*envelope+(k%2?.09:0)+Math.min(.22,w.turn*.9);
          // Keep filament roots linked to the widened membrane as their ends flex.
          f.scale.set(.84+.2*extension,.60+.25*extension,.64+.44*extension);
          f.rotation.z=Math.sin((p+k*.17)*Math.PI*2)*.13;
        });
      }
    }
  },dispose(){
    layer.removeFromParent();
    const geometries=new Set(),materials=new Set();
    layer.traverse(o=>{if(o.isMesh){geometries.add(o.geometry);materials.add(o.material);}});
    geometries.forEach(g=>g.dispose());materials.forEach(m=>m.dispose());
  }};
}
