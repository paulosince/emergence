import {dimensoesEntrada} from "./pele-continua-cpro.js?v=5";
import {abrirRamoPai} from "./abertura-local.mjs?v=1";
import {montarSubfeixes} from "./subfeixes-cpro.js?v=9";
import {saidaVisual,foraDoFeixe,larguraSaida,suave,luzDaMembrana} from "./feixe-organico.js?v=pele-continua1";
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
     (["colisao-tateio","exploracao-local-colisao"].includes(r.fixture)&&!(Number.isFinite(r.skin_radius_mm)&&r.skin_radius_mm>r.soma_radius_mm&&r.soma_radius_mm>0))||
     (r.fixture==="exploracao-local-colisao"&&!(Number.isFinite(r.shaft_radius_mm)&&r.shaft_radius_mm>0))||
     !ordered(r.releases,5)||!r.releases.every(x=>x[4]>0)||!ordered(r.units,4)||
     (r.its_releases!=null&&(!ordered(r.its_releases,5)||!r.its_releases.every(x=>x[4]>0)))||
     (r.extensions!=null&&(!Array.isArray(r.extensions)||!r.extensions.every(e=>
       Number.isInteger(e.unit)&&r.units[e.unit]&&ordered(e.points,4)&&e.points.length>0&&e.points[0][0]>=r.units[e.unit][0]))))
    throw Error("Registro da formação inválido");
  if(r.ramificacoes!=null){
    const trilhas=r.paths.map(p=>p.points);
    if(!Array.isArray(r.ramificacoes))throw Error("Registro de ramos inválido");
    for(const ramo of r.ramificacoes){
      if(!Number.isInteger(ramo?.pai)||!trilhas[ramo.pai]||
         !ordered(ramo.points,4)||!ramo.points.length||
         !abrirRamoPai(ramo.points,trilhas[ramo.pai],1))
        throw Error("O ramo precisa de pai anterior e origem já percorrida");
      trilhas.push(ramo.points);
    }
  }
  return r;
}
export function upper(rows,t){
  let lo=0,hi=rows.length;
  while(lo<hi){const m=(lo+hi)>>>1;if(rows[m][0]<=t)lo=m+1;else hi=m;}
  return lo;
}
// Rendering only: exact on samples; linear on the very same segment between
// samples. Do not advance before birth, past the last sample or across a hold.
export function intervaloVisualUpro(rows,t,n=upper(rows,t)){
  if(!n)return null;
  const i=n-1,a=rows[i],b=rows[n];
  const frac=b&&b[0]>a[0]?(t-a[0])/(b[0]-a[0]):0;
  return {i,frac};
}
function cameraEmCabeca(p){
  // Same enclosure as the SDOM's displayed head; not a sound boundary.
  return p.y>=-23&&(p.x/56)**2+((p.y-19)/64)**2+((p.z+2)/65)**2<=1;
}
// The visual sleeves are confined to the bulb/mouth; the replay clock,
// solver coordinates and measured distal Upro remain untouched.
function aspecto(p,saida,radius){
  const d=foraDoFeixe(saida,p.x,p.y,p.z);
  return {d,r:larguraSaida(d,(p.x-saida.boca)*saida.sinal,radius)};
}
export function volumeUpro(T,records,radius,sides=8,projection=false,detail=1,saida=null,porta=null){
  const points=[],recordedRings=new Uint32Array(records.length);
  for(let i=0;i<records.length;i++){
    const p=records[i],a=points.at(-1);
    if(!a||Math.hypot(p[1]-a[1],p[2]-a[2],p[3]-a[3])>1e-9)points.push(p);
    recordedRings[i]=points.length-1;
  }
  const centers=points.map(p=>new T.Vector3(p[1],p[2],p[3]));
  const visual=p=>porta?new T.Vector3(...porta.visual(p.x,p.y,p.z)):
    saida?new T.Vector3(...saidaVisual(saida,p.x,p.y,p.z)):p;
  const passo=new Uint32Array(centers.length);
  const rings=[visual(centers[0])];
  for(let i=1;i<centers.length;i++){
    const a=centers[i-1],p=centers[i];
    const closest=Math.min(a.x* (saida?.sinal??1),p.x*(saida?.sinal??1));
    const furthest=Math.max(a.x*(saida?.sinal??1),p.x*(saida?.sinal??1));
    const zona=saida&&closest<saida.sinal*saida.boca+.20&&furthest>saida.sinal*saida.bulbo-3.3;
    const n=zona?Math.max(1,Math.ceil(p.distanceTo(a)/.047)):detail;
    for(let j=1;j<=n;j++)rings.push(visual(a.clone().lerp(p,j/n)));
    passo[i]=rings.length-1;
  }
  if(projection&&rings.length>=2){
    const sleeve=rings[0].clone().sub(rings[1]).normalize().multiplyScalar(.0033);
    rings.unshift(rings[0].clone().add(sleeve));
  }
  const raiz=porta?rings.findIndex(p=>(p.x-porta.root[0])*saida.sinal>=0):0;
  // The first ring is the exact perimeter of the removed bulb patch.
  if(porta){if(raiz<0)throw Error("Corneta sem saída registrada");sides=porta.borda.length;}
  const capRings=rings.length>centers.length*detail-detail+1?1:0;
  const vertices=new Float32Array(rings.length*sides*3),normals=new Float32Array(vertices.length),indices=[];
  const t=new T.Vector3(), inDir=new T.Vector3(),outDir=new T.Vector3(),u=new T.Vector3(),v=new T.Vector3();
  const brilho=new Float32Array(rings.length*sides);
  let ordem=null, deltaRaiz=null;
  const v0=new T.Vector3();
  let arc=0;
  for(let i=0;i<rings.length;i++){
    const p=rings[i], acabamento=saida?aspecto(p,saida,radius):null;
    if(i)arc+=p.distanceTo(rings[i-1]);
    inDir.subVectors(p,rings[Math.max(0,i-1)]).normalize();
    outDir.subVectors(rings[Math.min(i+1,rings.length-1)],p).normalize();
    const turn=i>0&&i+1<rings.length?(1-Math.max(-1,Math.min(1,inDir.dot(outDir)))):0;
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
    if(porta&&i===raiz){
      const harmonica=porta.borda.map((q,j)=>{
        v0.fromArray(q).sub(p);
        return {j,a:Math.atan2(v0.dot(v),v0.dot(u))};
      });
      ordem=harmonica;
      // A corneta conserva a ordem cíclica da borda da pele.
      deltaRaiz=ordem.map(o=>new T.Vector3().fromArray(porta.borda[o.j]).sub(p));
    }
    for(let j=0;j<sides;j++){
      const alpha=(ordem?.[0]?.a??0)+2*Math.PI*j/sides, c=Math.cos(alpha),s=Math.sin(alpha),k=(i*sides+j)*3;
      normals[k]=c*u.x+s*v.x;normals[k+1]=c*u.y+s*v.y;normals[k+2]=c*u.z+s*v.z;
      // Clay-like folds, locked to distance along the measured centerline.
      // Fold depth varies around the cross-section instead of forming uniform rings.
      const phase=arc/.0015+.74*Math.sin(alpha*2+.5)+.32*Math.sin(alpha*3-arc/.0041);
      const crease=Math.pow(.5+.5*Math.cos(phase),7);
      const bulge=.10*Math.sin(arc/.0067+alpha*2)+.065*Math.cos(arc/.0039-alpha*3);
      // Corneta côncava do prolongamento: base sob a membrana; afunila
      // até a espessura da haste sem um aro nem outro mesh sobre o soma.
      const root=projection?1+4.1*(1-Math.min(1,arc/.0085))**2.15:1;
      const textura=saida?suave(-.06,.24,(p.x-saida.boca)*saida.sinal):1;
      const distal=saida?(p.x-saida.boca)*saida.sinal:0;
      const curso=porta?.raioFolha?(p.x-porta.root[0])*saida.sinal/porta.trechoFolha:0;
      const haste=porta?.raioFolha?radius+(porta.raioFolha-radius)*(1-suave(.41,.96,curso)):
        porta?radius*(1+13*(1-suave(-.48,.045,distal))):acabamento?.r??radius;
      const surface=haste*root*(1+textura*(bulge-(.24+.20*turn)*crease));
      vertices[k]=p.x+surface*normals[k];vertices[k+1]=p.y+surface*normals[k+1];vertices[k+2]=p.z+surface*normals[k+2];
      if(porta&&i>=raiz){
        const afastamento=Math.max(0,(p.x-rings[raiz].x)*saida.sinal);
        const f=(1-Math.min(1,afastamento/(porta.raioTransicao??.92)))**2.55;
        for(let k1=0;k1<3;k1++)vertices[k+k1]+=f*(deltaRaiz[j].getComponent(k1)-surface*normals[k+k1]);
      }
      brilho[i*sides+j]=porta?1:saida?foraDoFeixe(saida,vertices[k],vertices[k+1],vertices[k+2]):1;
      if(i+1<rings.length){
        const a=i*sides+j,b=i*sides+(j+1)%sides,d=a+sides,e=b+sides;
        indices.push(a,b,d,b,e,d);
      }
    }
  }
  const geometry=new T.BufferGeometry();
  geometry.setAttribute("position",new T.BufferAttribute(vertices,3));
  geometry.setAttribute("normal",new T.BufferAttribute(normals,3));
  geometry.setAttribute("aEmergencia",new T.BufferAttribute(brilho,1));
  geometry.setIndex(indices);if(indices.length)geometry.computeVertexNormals();
  if(porta){
    const n=geometry.attributes.normal;
    for(let i=raiz;i<rings.length;i++){
      const d=(rings[i].x-rings[raiz].x)*saida.sinal;
      if(d>.48)break;
      const blend=suave(0,.48,d);
      for(let j=0;j<sides;j++){
        const k=i*sides+j;
        v0.fromArray(porta.normais[ordem[j].j]).lerp(new T.Vector3().fromBufferAttribute(n,k),blend).normalize();
        n.setXYZ(k,v0.x,v0.y,v0.z);
      }
    }
  }
  geometry.setDrawRange(0,0);
  return {geometry,points,centers,passo,visual,raiz,porta,radius,records,recordedRings,stride:sides*6,detail,capRings};
}
// Observer of registered source incidences. Same propagation velocity as the
// pilot; stop at the measured growing tip, never light an empty Cpro.
export function criarPulsos(v,layer,paths,raw,feixes,porCaminho=new Map(),porSinal=new Map()){
  if(raw.velocity_mm_ms!==.3)throw Error("Velocidade de condução incompatível");
  const tracks=paths.map(path=>{
    const rows=raw.byOrigin[[path.side,path.band,path.point].join(":")];
    if(!ArrayBuffer.isView(rows)||rows.length%2)throw Error("Incidências por origem incompletas");
    const points=path.points, dist=new Float64Array(points.length);
    for(let i=1;i<points.length;i++)dist[i]=dist[i-1]+Math.hypot(...points[i].slice(1).map((x,k)=>x-points[i-1][k+1]));
    const lastTime=dist.at(-1)/raw.velocity_mm_ms;
    return {rows,points,dist,lastTime,visualizar:porSinal.get(path),porta:porCaminho.get(path),feixe:feixes?.[path.side]};
  });
  const cutoff=(rows,t)=>{
    let l=0,h=rows.length/2;
    while(l<h){const m=(l+h)>>>1;if(rows[2*m]<=t)l=m+1;else h=m;}return l;
  };
  let capacity=0;
  for(const {rows,lastTime} of tracks){
    let start=0,peak=0;for(let j=0;j<rows.length/2;j++){
      while(rows[2*j]-rows[2*start]>lastTime)start++;
      peak=Math.max(peak,j-start+1);
    }capacity+=peak;
  }
  const glow=v.particulas(capacity,.016,5.4,new v.THREE.Color(0x9ee6f0));
  glow.material.fragmentShader=glow.material.fragmentShader.replace('1.5 * vFog','1.35');
  // Os sinais são uma leitura do interior; a máscara da pele só ordena as superfícies.
  glow.material.depthTest=false;
  glow.renderOrder=20;
  glow.name="Incidências registradas · mesma luz no feixe e nas saídas";layer.add(glow);
  function posicao(dist,l,lim){
    let a=0,b=lim;
    while(a<b){const m=(a+b)>>>1;if(dist[m]<l)a=m+1;else b=m;}
    return Math.max(1,a);
  }
  return {update(t,on){
    if(!on){glow.visible=false;return;}
    let n=0;
    for(const {rows,points,dist,lastTime,feixe,porta,visualizar} of tracks){
      const lim=upper(points,t)-1;
      if(lim<1)continue;
      for(let j=cutoff(rows,t-lastTime),end=cutoff(rows,t);j<end;j++){
        const l=(t-rows[2*j])*raw.velocity_mm_ms;
        if(l<=0||l>=dist[lim])continue;
        const i=posicao(dist,l,lim),d=dist[i]-dist[i-1];
        if(d<=0)continue;
        const z=(l-dist[i-1])/d;
        const p=points[i-1].slice(1).map((a,k)=>a+z*(points[i][k+1]-a));
        const q=visualizar?visualizar(...p):porta?porta.visual(...p):feixe?saidaVisual(feixe,...p):p;
        if(!q)continue;
        glow.pos.set(q,3*n);
        glow.luz[n]=.40+.40*Math.min(1,Math.sqrt(rows[2*j+1]));
        n++;
      }
    }
    glow.geometry.setDrawRange(0,n);v.marcar(glow);glow.visible=n>0;
  }};
}
export function replayCrescimento(v,group,r,feixes){
  abrirCrescimento(r);
  const T=v.THREE, layer=new T.Group(), shown={upro:true,uint:true,sinais:true};
  group.add(layer);
  const shell=new T.ShaderMaterial({
    vertexShader:`varying vec3 n;
      #include <common>
      #include <morphtarget_pars_vertex>
      void main(){
        #include <begin_vertex>
        #include <morphtarget_vertex>
        n=normalize(normalMatrix*normal);
        gl_Position=projectionMatrix*modelViewMatrix*vec4(transformed,1.);
      }`,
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
    [.91,-3.45],[.98,-2.85],[1.10,-2.0],[1.27,-1.26],
    [1.54,-.60],[1.66,-.08],[1.39,.29],[.76,.52],[0,.68]
  ].map(([rad,z])=>new T.Vector2(rad*displayRadius,z*displayRadius)),16);
  growthCone.rotateX(Math.PI/2);
  growthCone.scale(1,.50,1);
  const tip203=r.fixture==="v203-auditivo"?new T.LatheGeometry([
    [.88,-2.7],[.97,-1.8],[1.14,-.85],[1.52,-.22],[1.64,.02],
    [1.56,.16],[1.37,.11],[.88,-.08],[.34,-.32],[0,-.38]
  ].map(([rad,z])=>new T.Vector2(rad*displayRadius,z*displayRadius)),20):null;
  tip203?.rotateX(Math.PI/2);
  const membrane=growthCone.getAttribute("position");
  for(let i=0;i<membrane.count;i++){
    const k=membrane.getZ(i)/displayRadius;
    const x=membrane.getX(i)/displayRadius,y=membrane.getY(i)/displayRadius;
    const grain=1-.085*Math.pow(.5+.5*Math.cos(4.6*k+1.3*Math.atan2(y,x)),5);
    membrane.setX(i,(x*grain+.13*Math.exp(-.6*(k+.45)**2))*displayRadius);
    membrane.setY(i,y*grain*displayRadius);
  }
  growthCone.computeVertexNormals();
  // Cosmetic silhouette only. No data is written and no shaft is recorded.
  // Each set uses one shared geometry, posed by the last recorded displacement.
  // Longer asymmetric feelers, animated in their own phase. These are visual
  // membrane shapes only: never feed their length or pose to PCRT.
  const filamentShapes=[
    [-1.17,-.12,-.25,-.91,-.25,.44,8.4],
    [-.88,.29,-.03,-.67,.50,.55,10.3],
    [-.46,.43,.23,-.38,.63,.66,11.1],
    [.03,.46,.36,-.09,.44,.89,8.5],
    [.48,.38,.29,.32,.53,.79,12.3],
    [.91,.21,.05,.73,.34,.60,9.5],
    [1.15,-.13,-.22,.86,-.28,.45,8.7],
    [.56,-.36,.12,.40,-.57,.70,10.4],
    [-.43,-.41,.10,-.32,-.64,.69,9.2]
  ].map(([x,y,z,sx,sy,sz,len],j)=>{
    const root=new T.Vector3(x,y,z).multiplyScalar(displayRadius);
    const heading=new T.Vector3(sx,sy,sz).normalize();
    const side=new T.Vector3(-heading.y,heading.x,0).normalize();
    const lift=new T.Vector3().crossVectors(heading,side).normalize();
    const length=displayRadius*len;
    const path=new T.QuadraticBezierCurve3(new T.Vector3(),
      heading.clone().multiplyScalar(.46*length).addScaledVector(side,.19*length*(j%2?1:-1)),
      heading.clone().multiplyScalar(length).addScaledVector(lift,.13*length));
    const steps=13,sides=6;
    const mesh=new T.TubeGeometry(path,steps,displayRadius*.34,sides,false);
    const attr=mesh.attributes.position;
    const flex=new Float32Array(attr.count*3),roll=new Float32Array(attr.count*3),reach=new Float32Array(attr.count*3);
    for(let i=0;i<=steps;i++){
      const u=i/steps,c=path.getPointAt(u);
      const taper=Math.pow(1-u,.50)*.96+.04;
      const bend=u*u*length*.32, twist=u*u*length*.23;
      for(let j=0;j<=sides;j++){
        const k=i*(sides+1)+j, b=k*3;
        attr.setXYZ(k,c.x+(attr.getX(k)-c.x)*taper,c.y+(attr.getY(k)-c.y)*taper,c.z+(attr.getZ(k)-c.z)*taper);
        flex[b]=side.x*bend;flex[b+1]=side.y*bend;flex[b+2]=side.z*bend;
        roll[b]=lift.x*twist;roll[b+1]=lift.y*twist;roll[b+2]=lift.z*twist;
        reach[b]=c.x*.46;reach[b+1]=c.y*.46;reach[b+2]=c.z*.46;
      }
    }
    mesh.computeVertexNormals();
    mesh.morphTargetsRelative=true;
    const morph=data=>new T.Float32BufferAttribute(data,3);
    mesh.morphAttributes.position=[morph(flex),morph(roll),morph(reach)];
    return {mesh,root};
  });
  const z=new T.Vector3(0,0,1), direction=new T.Vector3(), prior=new T.Vector3();
  const tactile=r.fixture==="colisao-tateio";
  const corrected=r.fixture==="exploracao-local-colisao";
  const roundCell=tactile||corrected;
  const benchmarkCollision=r.fixture==="colisao-local"||tactile;
  const palette=[".52,.57,.96",".55,.85,.72",".83,.52,.63",".92,.64,.29",".64,.53,.86"];
  const nearSoma=r.units.map(e=>new T.Vector3(e[1],e[2],e[3]));
  const rSoma=r.soma_radius_mm??v.R_UINT;
  const temUintCiano=Boolean(tip203||r.extensions?.length||r.ramificacoes?.length);
  const unitCoat=temUintCiano?shell.clone():shell;
  const cyan=tip203?unitCoat:null;
  if(temUintCiano){
    unitCoat.transparent=true;unitCoat.depthWrite=false;
    unitCoat.vertexShader=unitCoat.vertexShader.replace("varying vec3 n;","varying vec3 n,v;")
      .replace("gl_Position=projectionMatrix*modelViewMatrix*vec4(transformed,1.);",
        "vec4 p=modelViewMatrix*vec4(transformed,1.);v=-p.xyz;gl_Position=projectionMatrix*p;");
    unitCoat.fragmentShader=`varying vec3 n,v;
      ${luzDaMembrana}
      void main(){gl_FragColor=membrana(n,v);}`;
  }
  const porCaminho=new Map(), porPorta=new Map(), porSinal=new Map();
  const profundidade=(mesh,parent)=>{
    const m=mesh.material.clone();
    m.colorWrite=false;m.transparent=false;m.depthWrite=true;
    m.uniforms=mesh.material.uniforms;
    const o=new T.Mesh(mesh.geometry,m);
    o.name="Ordenação de superfície · "+mesh.name;
    o.frustumCulled=false;parent.add(o);return o;
  };
  const raioPrimario=feixes?.length ? .95*feixes.reduce((a,f)=>a+dimensoesEntrada(f).raio,0)/feixes.length : undefined;
  const peles=tip203&&feixes?.map((f,side)=>{
    const membros=r.paths.filter(p=>p.side===side);
    const arvore=montarSubfeixes(T,f,membros,{parent:layer,profundidade,raioPrimario});
    for(const [path,p] of arvore.folhas)porCaminho.set(path,p);
    for(const [path,visual] of arvore.sinais)porSinal.set(path,visual);
    return {arvore};
  });
  const trilhasRamificadas=[...r.paths];
  for(const ramo of r.ramificacoes??[]){
    const pai=trilhasRamificadas[ramo.pai];
    const curva=abrirRamoPai(ramo.points,pai.source??pai.points,displayRadius*.82);
    if(!curva)throw Error("Origem de ramo sem contato no registro");
    const mapa=porCaminho.get(pai)?.visual;
    const p=curva.raiz;
    const desenhada=pai.ramo?pai.mapPoint(p):mapa?mapa(...p):p;
    const recuo=desenhada.map((v,j)=>v-p[j]);
    const tempoOrigem=ramo.points[0][0], final=ramo.points.at(-1)[0];
    const visual=(xyz,i,f,t)=>{
      const delta=final>tempoOrigem?1-suave(tempoOrigem,final,t):0;
      return curva.deslocar(xyz,i,f).map((v,k)=>v+recuo[k]*delta);
    };
    // Samples are interpolated on recorded segments only, with the same
    // times. Physical coordinates stay in source and are never rewritten.
    const points=ramo.points.flatMap((p,i)=>{
      const q=ramo.points[i+1],out=[[p[0],...visual(p.slice(1),i,0,p[0])]];
      if(q&&q[0]>p[0])for(let f=.125;f<1;f+=.125){
        const x=p.map((v,k)=>v+(q[k]-v)*f);
        out.push([x[0],...visual(x.slice(1),i,f,x[0])]);
      }
      return out;
    });
    const mapPoint=xyz=>{
      const sourceIndex=ramo.points.findIndex(p=>Math.hypot(...xyz.map((x,k)=>x-p[k+1]))<=1e-8);
      return sourceIndex<0?xyz:visual(xyz,sourceIndex,0,ramo.points[sourceIndex][0]);
    };
    trilhasRamificadas.push({points,source:ramo.points,ramo:true,mapPoint});
  }
  const wires=[...trilhasRamificadas,...(r.extensions??[])].map((path,i)=>{
    const {points:p,side,ramo}=path,porta=porCaminho.get(path);
    const extending=i>=trilhasRamificadas.length;
    // A recorded dendritic projection reads as a fine process, not another Upro.
    // Match the occupied capsule even at the thickest point of the illustrative folds.
    const shaftRadius=corrected&&!extending?Math.min(displayRadius,r.shaft_radius_mm/1.165):displayRadius;
    const saida=tip203&&!extending&&Number.isFinite(feixes?.[side]?.boca)?{...feixes[side],sinal:side?-1:1}:null;
    const w=volumeUpro(T,p,shaftRadius*(extending ? .34 : ramo ? .82 : 1),r.world==="local-fixture"?16:10,extending||Boolean(ramo),r.world==="local-fixture"&&!extending?5:1,saida,porta);
    const coat=extending||ramo?unitCoat:benchmarkCollision?new T.ShaderMaterial({
      vertexShader:shell.vertexShader,
      fragmentShader:shell.fragmentShader.replace(".70,.42,.96",palette[i%palette.length])
    }):(cyan??shell);
    const smooth=Boolean(tip203)&&!extending&&!ramo;
    let shaftCoat=coat;
    if(smooth){
      const pos=w.geometry.getAttribute("position").count;
      w.geometry.setAttribute("aRing",new T.Float32BufferAttribute(
        Float32Array.from({length:pos},(_,k)=>Math.floor(k/(w.stride/6))),1));
      shaftCoat=coat.clone();
      shaftCoat.uniforms.uRing={value:0};
      shaftCoat.transparent=Boolean(saida);shaftCoat.depthWrite=!saida;
      shaftCoat.vertexShader="attribute float aRing,aEmergencia; varying float vRing,vEmergencia;\n"+
        coat.vertexShader.replace("void main(){","void main(){vRing=aRing;vEmergencia=aEmergencia;");
      shaftCoat.fragmentShader="uniform float uRing; varying float vRing,vEmergencia;\n"+
        coat.fragmentShader.replace("void main(){","void main(){if(vRing>uRing||vEmergencia<=0.)discard;")
          .replace("gl_FragColor=membrana(n,v);","gl_FragColor=membrana(n,v);gl_FragColor.a*=.92*smoothstep(0.,.045,vEmergencia);");
    }
    const tube=new T.Mesh(w.geometry,shaftCoat), tip=new T.Mesh(!extending&&tip203?tip203:tipGeometry,coat);
    if(extending||ramo)tip.scale.setScalar(extending?.34:.82);
    else if(corrected)tip.scale.setScalar(Math.min(1,r.shaft_radius_mm/displayRadius));
    tube.frustumCulled=false;tip.visible=false;layer.add(tube,tip);
    const filaments=extending||ramo||benchmarkCollision||r.fixture==="v203-auditivo"?null:new T.Group();
    const cone=filaments?new T.Mesh(growthCone,shell):null;
    if(filaments){
      cone.visible=false;layer.add(cone);
      filaments.visible=false;
      for(const {mesh,root} of filamentShapes){const f=new T.Mesh(mesh,shell);f.position.copy(root);f.frustumCulled=false;filaments.add(f);}
      layer.add(filaments);
    }
    const mascara=porta?profundidade(tube,layer):null;
    const wire={...w,mascara,body:tube,tip,cone,filaments,extending,smooth,saida,displayFree:false,turn:0,lastN:-1};
    if(porta)porPorta.set(porta,wire);
    return wire;
  });
  const impulsos=r.pulsosCpro?criarPulsos(v,layer,r.paths,r.pulsosCpro,feixes,porCaminho,porSinal):null;
  function chemical(rows,{radius_mm:radius,expiry_ms:expiry,decay_ms:decay},color){
  if(![radius,expiry,decay].every(x=>Number.isFinite(x)&&x>0))throw Error("Parâmetros do campo ausentes");
  
  let cap=1;for(let j=0;j<rows.length;j++)cap=Math.max(cap,j+1-upper(rows,rows[j][0]-expiry));
  const centers=new Float32Array(cap*3),weights=new Float32Array(cap),ages=new Float32Array(cap);
  const g=new T.InstancedBufferGeometry();
  g.setAttribute("position",new T.Float32BufferAttribute([-1,-1,0,1,-1,0,1,1,0,-1,1,0],3));g.setIndex([0,1,2,0,2,3]);
  const cc=new T.InstancedBufferAttribute(centers,3).setUsage(T.DynamicDrawUsage);
  const ww=new T.InstancedBufferAttribute(weights,1).setUsage(T.DynamicDrawUsage);
  const aa=new T.InstancedBufferAttribute(ages,1).setUsage(T.DynamicDrawUsage);
  g.setAttribute("centro",cc);g.setAttribute("massa",ww);g.setAttribute("idade",aa);g.instanceCount=0;
  // Artistic density view of logged releases, not the receiver's field.
  // Old puffs stay where emitted and fade; none outlives/exceeds the recorded kernel.
  const field=new T.Mesh(g,new T.ShaderMaterial({
    uniforms:{radius:{value:radius},tint:{value:new T.Vector3(...color)}},
    vertexShader:`attribute vec3 centro; attribute float massa, idade; uniform float radius;
      varying vec3 vC,vRay; varying float vM,vR,vAge;
      void main(){
        vec4 c=modelViewMatrix*vec4(centro,1.0);
        float R=radius*mix(.45,1.0,sqrt(idade));
        vec4 p=c;
        float guard=(-c.z>R)?(length(c.xyz)+R)/max(.0001,-c.z-R):1.0;
        p.xy+=position.xy*R*guard;
        vC=c.xyz;vRay=p.xyz;vM=massa;vR=R;vAge=idade;gl_Position=projectionMatrix*p;
      }`,
    fragmentShader:`uniform vec3 tint; varying vec3 vC,vRay; varying float vM,vR,vAge;
      void main(){
        vec3 ray=normalize(vRay);
        float along=dot(vC,ray);
        vec3 q=(along*ray-vC)/vR;
        float a=max(1.0-dot(q,q),0.0);
        if(a<=0.0||along<=0.0)discard;
        float chord=sqrt(a);
        vec3 p=q+ray*(chord*.35);
        float folds=.80+.11*sin(dot(p,vec3(6.1,4.7,5.4))+vAge)
                         +.08*sin(dot(p,vec3(-5.8,7.4,-4.1))-vAge);
        // Smooth the *display* inside each active release, not its timing,
        // range or sampling. No fog before first release or after expiry.
        float envelope=smoothstep(0.,.28,vAge)*(1.-smoothstep(.46,1.,vAge));
        float opacity=.31*(1.0-exp(-vM))*envelope*a*chord*folds;
        gl_FragColor=vec4(tint,opacity);
      }`,
    transparent:true, depthWrite:false, blending:T.NormalBlending
  }));
  field.frustumCulled=false;field.renderOrder=5;layer.add(field);
  return {update(t){
    const end=upper(rows,t),start=upper(rows,t-expiry);
    for(let j=start;j<end;j++){
      const e=rows[j], age=t-e[0];centers[(j-start)*3]=e[1];centers[(j-start)*3+1]=e[2];centers[(j-start)*3+2]=e[3];
      weights[j-start]=e[4]*Math.exp(-age/decay);ages[j-start]=age/expiry;
    }
    g.instanceCount=end-start;cc.needsUpdate=ww.needsUpdate=aa.needsUpdate=true;
  },show(on){field.visible=on&&g.instanceCount>0;}};
  }
  const fields=[chemical(r.releases,r.release,[.39,.63,.49])];
  const its=r.its_releases??r.its;
  // The historical sala traces store ITS event rows but not their kernel.
  // Both room runners use C.its = .06 mm and the same 2 ms expiry/decay.
  if(its?.length)fields.push(chemical(its,r.its_releases?r.its:{...r.release,radius_mm:.06},[.75,.52,.29]));

  // Sculpted soma: decorative envelope around the logged center, no implied branches.
  const R=r.soma_radius_mm??v.R_UINT;
  const soma=new T.SphereGeometry(R,48,32);
  const a=soma.attributes.position;
  for(let i=0;i<a.count;i++){
    const x=a.getX(i)/R,y=a.getY(i)/R,z=a.getZ(i)/R;
    // Puckered, directional pull in the membrane. Recorded receptor points
    // stay at radius R; no cosmetic protrusion is added as a connection.
    if(r.fixture==='v203-auditivo'){
      const k=1+.022*(x*x-y*y)+.018*Math.sin(4*x+2*y-z)*Math.cos(3*z-x);
      a.setXYZ(i,R*x*k,R*y*k,R*z*k);continue;
    }
    if(roundCell){
      // Freehand asymmetry without lobes, corners or protruding shoulders;
      // the cosmetic cell remains strictly inside the logged passive skin.
      const q=1+.052*(x*x-y*y)+.041*Math.sin(3*x+2*y-z)*Math.cos(2*z-x)
                +.028*Math.sin(4*y-2*z+1.4*x);
      const k=Math.min(q,corrected?1:(r.skin_radius_mm/R)*.965);
      a.setXYZ(i,R*x*k,R*y*k,R*z*k);
      continue;
    }
    const axisFade=Math.pow(Math.max(0,1-Math.max(x*x,y*y,z*z)-1e-6),.66);
    // Unitary, smooth, slightly pinched body. Pull the shoulder towards
    // the longer axis instead of sculpting multiple lobes.
    const shoulder=-.26+.24*Math.sin(2.3*y+1.1*x)-.18*z*z+.10*x*z;
    const q=1+axisFade*shoulder;
    a.setXYZ(i,R*(x*q+.19*axisFade*y),R*y*q*(1+.60*axisFade),R*z*q*(1-.31*axisFade));
  }
  soma.computeVertexNormals();
  // The nucleus is an illustrative material cue, not a simulated organelle.
  // Only the close local replay needs an extra mesh per visible unit.
  const cellDetail=r.world==="local-fixture";
  const membraneMaterial=new T.ShaderMaterial({
    uniforms:{},transparent:true,depthWrite:false,
    vertexShader:`varying vec3 n,v;
      void main(){vec4 p=modelViewMatrix*vec4(position,1.);
        n=normalize(normalMatrix*normal);v=-p.xyz;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying vec3 n,v;
      void main(){
        vec3 u=normalize(n);
        float facing=max(0.,dot(u,normalize(v)));
        float light=.31+.59*max(0.,dot(u,normalize(vec3(-.38,.66,.64))));
        float rim=(1.-facing)*(1.-facing);
        gl_FragColor=vec4(vec3(${temUintCiano?'.10,.36,.56':'.67,.44,.91'})*light+vec3(${temUintCiano?'.035,.13,.24':'.06,.03,.10'})+rim*vec3(${temUintCiano?'.12,.22,.27':'.045,.025,.065'}),
                         .60+.34*rim);
      }`
  });
  const skinShape=roundCell?new T.SphereGeometry(r.skin_radius_mm,48,32):null;
  const skinCoat=roundCell?new T.ShaderMaterial({
    transparent:true,depthWrite:false,
    vertexShader:`varying vec3 n,v;
      void main(){vec4 p=modelViewMatrix*vec4(position,1.);
        n=normalize(normalMatrix*normal);v=-p.xyz;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying vec3 n,v;
      void main(){
        float edge=pow(1.-max(0.,dot(normalize(n),normalize(v))),2.1);
        gl_FragColor=vec4(mix(vec3(.39,.49,.61),vec3(.61,.76,.87),edge),.034+.34*edge);
      }`
  }):null;
  const coreShape=new T.SphereGeometry(R*.40,20,14);
  const coreMaterial=new T.ShaderMaterial({
    vertexShader:`varying vec3 n;
      void main(){n=normalize(normalMatrix*normal);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
    fragmentShader:`varying vec3 n;
      void main(){vec3 u=normalize(n);float l=.28+.63*max(0.,dot(u,normalize(vec3(-.31,.65,.69))));
        gl_FragColor=vec4(vec3(${temUintCiano?'.44,.81,.94':'.72,.38,.72'})*l+vec3(${temUintCiano?'.035,.13,.24':'.11,.04,.15'}),1.);}`
  });
  const unitTracks=r.units.map(()=>[]);
  if(cellDetail)for(const e of r.extensions??[])unitTracks[e.unit].push(e.points);
  const units=r.units.map((e,i)=>{
    const body=new T.Mesh(soma,unitCoat);
    if(r.criacao){
      const u=r.criacao[i];
      const mat=unitCoat.clone();
      mat.uniforms.uParent={value:new T.Vector3().fromArray(u.ustr)};
      mat.vertexShader="varying vec3 localWorld;\n"+mat.vertexShader.replace("n=normalize", "localWorld=(modelMatrix*vec4(transformed,1.)).xyz; n=normalize");
      mat.fragmentShader="uniform vec3 uParent; varying vec3 localWorld;\n"+mat.fragmentShader.replace("void main(){","void main(){if(length(localWorld-uParent)<.00336)discard; ");
      body.material=mat;body.visible=false;layer.add(body);return {m:body,birth:u.quadros};
    }
    if(!cellDetail){body.position.set(e[1],e[2],e[3]);body.visible=false;layer.add(body);return {m:body};}
    const m=new T.Group();
    m.position.set(e[1],e[2],e[3]);m.visible=false;layer.add(m);m.add(body);
    const core=cellDetail?new T.Mesh(coreShape,coreMaterial):null;
    if(core){core.visible=false;m.add(core);}
    if(roundCell){const skin=new T.Mesh(skinShape,skinCoat);skin.renderOrder=2;m.add(skin);}
    return {m,body,core,tracks:unitTracks[i]};
  });
  const offset=new T.Vector3();
  function floatCore(unit,t,detail){
    if(!unit.core||!unit.m.visible)return;
    unit.core.visible=detail;unit.body.material=detail?membraneMaterial:unitCoat;
    if(!detail)return;
    offset.set(-R*.07,R*.045,0);
    // Damped, seekable motion keyed to recent recorded extension steps.
    // Center and tip coordinates used by the replay never change.
    for(const rows of unit.tracks){
      const start=Math.max(1,upper(rows,t-2.4)),end=upper(rows,t);
      for(let j=start;j<end;j++){
        const a=rows[j-1],b=rows[j],age=t-b[0];
        const w=-.44*Math.sin(age*2.75)*Math.exp(-age*1.38)*(1-age/2.4);
        offset.x+=(b[1]-a[1])*w;
        offset.y+=(b[2]-a[2])*w;
        offset.z+=(b[3]-a[3])*w;
      }
    }
    if(offset.lengthSq()>(R*.22)**2)offset.setLength(R*.22);
    unit.core.position.copy(offset);
  }
  const sep=new T.Vector3(), rel=new T.Vector3();
  function otherShaftClearance(w){
    let clearance=Infinity;
    for(const other of wires)if(other!==w&&!other.extending){
      for(let i=0;i<other.lastN;i++){
        const a=other.centers[i],b=other.centers[Math.max(0,i-1)];
        sep.subVectors(b,a);rel.subVectors(w.tip.position,a);
        const q=sep.lengthSq();
        if(q>0)rel.addScaledVector(sep,-Math.max(0,Math.min(1,rel.dot(sep)/q)));
        clearance=Math.min(clearance,rel.length()-r.shaft_radius_mm);
      }
    }
    return clearance;
  }
  let last=-1;
  return {setLayer(id,on){if(Object.hasOwn(shown,id))shown[id]=Boolean(on);},update(seconds){
    const t=seconds*1000;
    if(t!==last){
      for(const w of wires){
        if(w.smooth){
          // Preserve the timestamps of holds even when coincident rings are
          // shared in the mesh. Never turn a hold into a slow crawl.
          const sample=intervaloVisualUpro(w.records,t);
          w.lastN=sample?sample.i+1:0;
          w.tip.visible=Boolean(sample);
          if(!sample){w.geometry.setDrawRange(0,0);w.aberta=false;continue;}
          const from=w.recordedRings[sample.i],to=w.recordedRings[sample.i+1]??from;
          const ring=w.passo[from]+(w.passo[to]-w.passo[from])*sample.frac;
          w.aberta=ring>w.raiz;
          w.geometry.setDrawRange(w.raiz*w.stride,Math.max(0,Math.ceil(ring)-w.raiz)*w.stride);
          w.body.material.uniforms.uRing.value=ring;
          w.tip.position.copy(w.centers[from]);
          if(to!==from)w.tip.position.lerp(w.centers[to],sample.frac);
          w.tip.position.copy(w.visual(w.tip.position));
          const acabamento=w.saida?aspecto(w.tip.position,w.saida,w.radius):null;
          w.tipEmergiu=w.porta?(w.aberta&&ring>w.raiz+4):!acabamento||acabamento.d>.016;
          w.tip.visible=w.tipEmergiu;
          if(w.porta)w.tip.scale.setScalar((1+.8*(1-suave(-.48,.045,(w.tip.position.x-w.saida.boca)*w.saida.sinal)))*suave(w.raiz+4,w.raiz+8,ring));
          else if(acabamento)w.tip.scale.setScalar(Math.min(1.8,acabamento.r/w.radius)*suave(.016,.075,acabamento.d));
          if(to!==from||from){
            direction.subVectors(w.centers[to],w.centers[to===from?from-1:from]).normalize();
            w.tip.quaternion.setFromUnitVectors(z,direction);
          }
          continue;
        }
        const n=upper(w.points,t);
        if(n===w.lastN)continue;w.lastN=n;
        w.geometry.setDrawRange(0,n>1?((n-1)*w.detail+w.capRings)*w.stride:0);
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
      units.forEach((unit,i)=>{
        unit.m.visible=i<born;
        if(unit.m.visible&&unit.birth){
          const j=upper(unit.birth,t)-1,a=unit.birth[j],b=unit.birth[Math.min(j+1,unit.birth.length-1)];
          const f=a===b?0:(t-a[0])/(b[0]-a[0]);
          unit.m.position.set(...a.slice(1,4).map((x,k)=>x+(b[k+1]-x)*f));
          unit.m.scale.setScalar((a[4]+(b[4]-a[4])*f)/R);
        }
      });
      fields.forEach(field=>field.update(t));last=t;
    }
    // The recorded chemical signal is not an acoustic particle emitter.
    const close=(r.world==="local-fixture"||cameraEmCabeca(v.camera.position))&&v.camera.position.distanceTo(v.ctrl.target)<25;
    fields.forEach(field=>field.show(close&&shown.sinais));
    impulsos?.update(t,shown.upro&&shown.sinais);
    const inspect=v.camera.position.distanceTo(v.ctrl.target)<4;
    if(cellDetail){const detail=(!benchmarkCollision||tactile)&&v.camera.position.distanceTo(v.ctrl.target)<.9;for(const unit of units)floatCore(unit,t,detail);}
    for(const w of wires)if(w.filaments){
      const lastPoint=w.points[w.lastN-1];
      let active=inspect&&w.displayFree&&!!lastPoint&&t-lastPoint[0]<=Math.max(1.2,(r.chunk_ms??0)*1.5);
      let clearance=Infinity;
      if(active){
        const surface=corrected?r.skin_radius_mm:rSoma;
        for(let i=0;i<nearSoma.length;i++)if(r.units[i][0]<=t){
          clearance=Math.min(clearance,nearSoma[i].distanceTo(w.tip.position)-surface);
        }
        // Cosmetics cannot change an observed collision. Compress the cone near
        // other occupied volumes, and only show feelers that fit in free space.
        if(corrected){
          clearance=Math.min(clearance,otherShaftClearance(w));
          active=clearance>2.5*displayRadius;
        }
      }
      w.filaments.visible=w.cone.visible=active;
      w.tip.visible=w.lastN>0&&!active;
      if(active){
        w.cone.position.copy(w.filaments.position);
        w.cone.quaternion.copy(w.filaments.quaternion);
        // Motion stays continuous across recorded axial steps. Individual
        // fingers curl and extend asynchronously from fixed membrane roots.
        if(corrected)w.cone.scale.setScalar(Math.min(1,clearance/(4*displayRadius)));
        const reach=Math.min(1,Math.max(0,(clearance/displayRadius-2)/20));
        w.filaments.children.forEach((f,k)=>{
          f.scale.setScalar(reach);
          const phase=t*(1.35+.13*k)+k*2.41;
          const w0=f.morphTargetInfluences;
          w0[0]=1.05*Math.sin(phase)+Math.min(.18,w.turn*.65);
          w0[1]=.89*Math.cos(phase*.81+k*.46);
          w0[2]=.12+.80*Math.sin(phase*.64+.41);
        });
      }
    }
    if(peles)for(const p of peles)p.arvore.atualizar(t,shown.upro,porta=>porPorta.get(porta)?.aberta);
    for(const w of wires){if(w.mascara)w.mascara.visible=shown.upro;w.body&&(w.body.visible=shown.upro);if(!shown.upro){w.tip.visible=false;if(w.filaments)w.filaments.visible=false;if(w.cone)w.cone.visible=false;}else if(!w.filaments)w.tip.visible=w.lastN>0&&(!w.smooth||w.tipEmergiu);}
    const born=upper(r.units,t);
    units.forEach((unit,i)=>{unit.m.visible=shown.uint&&i<born;});
  },dispose(){
    if(peles)for(const p of peles)p.arvore.restaurar();
    layer.removeFromParent();
    const geometries=new Set([coreShape]),materials=new Set([membraneMaterial,coreMaterial]);
    layer.traverse(o=>{if(o.isMesh){geometries.add(o.geometry);materials.add(o.material);}});
    geometries.forEach(g=>g.dispose());materials.forEach(m=>m.dispose());
  }};
}

