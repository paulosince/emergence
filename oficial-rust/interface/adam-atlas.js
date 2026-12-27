import {envelopeCpro,materialFeixe} from "../../bancada-v20/feixe-organico.js?v=pele-continua1";
import {setorUstr,USTR_PONTA_FRACAO} from "../../bancada-v20/ponta-ustr.js?v=2";
import {indexarTerritorios,RAIO_TERRITORIAL_USTR_MM} from "../../bancada-v20/contatos-ustr.js?v=4";
import {eixosNucleo,ustrIniciais,ustrVisiveis,USTR_RAIO_MM} from "../../bancada-v20/ustr-iniciais.js";
import {foraDaCabeca,luzCoclearV18} from "../../bancada-v20/transducao-v18.js?v=1";
import {criarCocleaV19,doseCoclear,usaCocleaV19} from "../../bancada-v20/coclea-compartilhada.mjs?v=1";
import {placeCochlea,entradaCoclear,bordasEspiral} from "../../bancada-v20/geometria-coclear.js?v=espiral205";
// Static anatomical inspection in the shared renderer. Never feeds the PCRT.
// Read-only provenance for the recorded room pilots. The local rule records
// target = body + 60 μm to the sensor + 20 μm along the same cardinal axis.
// Require exactly one matching body; never pick the closest astrocyte.
export function criadorasDoRegistro(units,worlds,paisExatos=false){
  const key=p=>p.map(Math.fround).join("|"), candidates=new Map();
  const matches=units.map(()=>[]);
  units.forEach((row,i)=>{
    if(paisExatos){const k=key(row.slice(1));if(!candidates.has(k))candidates.set(k,[]);candidates.get(k).push(i);return;}
    for(let ax=0;ax<3;ax++)for(const d of [-.08,.08]){
      const q=row.slice(1);q[ax]+=d;
      const k=key(q);if(!candidates.has(k))candidates.set(k,[]);candidates.get(k).push(i);
    }
  });
  if(!candidates.size)return [];
  worlds.forEach((xyz,side)=>{
    for(let k=0;k<xyz.length;k+=3){
      const match=candidates.get(xyz[k]+"|"+xyz[k+1]+"|"+xyz[k+2]);
      if(match)for(const i of match)matches[i].push({side,index:k/3});
    }
  });
  return matches.flatMap((rows,i)=>rows.length===1?[{...rows[0],time:units[i][0]}]:[]);
}
export function mapaSdom(T, v, data, cochlearReference) {
  if(data.schema!=="emergence.sdom-map.v1" || data.units!=="mm")throw new Error("Mapa incompatível");
  const {cena,camera,ctrl}=v, group=new T.Group();
  const toWorld=([x,y,z])=>new T.Vector3(x,z,-y);
  const colors={frontal:0x57a9b4,parietal:0xa78bd5,temporal:0xe3a275,occipital:0x79ad88,
    insula:0xb881a0,cingulo:0xb28a72,profundo:0x7997bb,talamo:0xb1a271,tronco:0xc6b9aa,ventriculos:0x668abd};
  const names={frontal:"Frontal",parietal:"Parietal",temporal:"Temporal",occipital:"Occipital",insula:"Ínsula",
    cingulo:"Cíngulo",profundo:"Subcortical",talamo:"Tálamo",tronco:"Tronco encefálico",ventriculos:"Ventrículos"};
  const label=(labels,p,text,kind,color)=>{const xyz=p.toArray();const r=v.rotulo(text,...xyz,Infinity,color);
    labels.push({r,p,kind});return r;};
  const labels=[], meshes={}, colorText=h=>"#"+h.toString(16).padStart(6,"0");
  const decode=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0)).buffer;
  const ambient=new T.HemisphereLight(0xe6f2ff,0x556981,2.1);group.add(ambient);
  const lamp=new T.DirectionalLight(0xfef3e3,1.45);lamp.position.set(20,80,-70);group.add(lamp);
  let mode="mapa", visible=true, regionsVisible=true;
  for(const r of data.meshes){
    const v0=new Int16Array(decode(r.v)), p=new Float32Array(v0.length), q=data.mesh_quantum_mm;
    for(let i=0;i<p.length;i+=3){p[i]=v0[i]*q;p[i+1]=v0[i+2]*q;p[i+2]=-v0[i+1]*q;}
    const geo=new T.BufferGeometry();geo.setAttribute("position",new T.BufferAttribute(p,3));
    geo.setIndex(new T.BufferAttribute(new Uint16Array(decode(r.index)),1));geo.computeVertexNormals();geo.computeBoundingBox();
    const mat=new T.MeshStandardMaterial({color:colors[r.id],roughness:.84,side:T.DoubleSide,
      transparent:true,opacity:r.id==="tronco"?.52:r.id==="ventriculos"?.12:.30,depthWrite:r.id==="tronco"});
    const node=new T.Mesh(geo,mat);node.renderOrder=0;
    // Ajuste visual da envoltória, sem alterar o registro de crescimento.
    if(!["tronco","ventriculos","talamo","profundo"].includes(r.id)){
      node.userData.envoltoria=true;
      mat.opacity=.42;
    }
    meshes[r.id]=node;group.add(node);
    const points=p.length/3;let center=new T.Vector3();
    for(let i=0;i<p.length;i+=3){center.x+=p[i];center.y+=p[i+1];center.z+=p[i+2];}
    center.multiplyScalar(1/points);
    const positions={frontal:[0,52,-28],parietal:[1,69,22],temporal:[-35,39,1],
      occipital:[0,44,41],insula:[25,33,0],cingulo:[-4,45,10],profundo:[26,31,8],
      talamo:[7,26,13],tronco:[0,-10,0],ventriculos:[-4,42,25]};
    label(labels,positions[r.id]?new T.Vector3(...positions[r.id]):center,names[r.id],r.id,colorText(colors[r.id]));
  }
  // Ajuste exclusivo da superfície externa. Calculado uma vez sobre os vértices.
  const casca=Object.values(meshes).filter(m=>m.userData.envoltoria);
  const limites=new T.Box3(),vtx=new T.Vector3(),centro=new T.Vector3(0,26.74,0);
  for(const obj of casca)limites.union(obj.geometry.boundingBox);
  const origem=limites.getCenter(new T.Vector3()),raios=new T.Vector3(76.908,69.2055,72.15);
  const ajuste=raios.clone().multiplyScalar(2).divide(limites.getSize(new T.Vector3()));
  let maximo=0;
  for(const obj of casca){
    const attr=obj.geometry.attributes.position;
    for(let i=0;i<attr.count;i++){
      vtx.fromBufferAttribute(attr,i).sub(origem).multiply(ajuste).divide(raios);
      maximo=Math.max(maximo,vtx.length());
    }
  }
  ajuste.multiplyScalar(.975/maximo);
  let tecnica=false;
  function vistaTecnica(on){tecnica=on;}
  const marker=(pt, size, hex)=>{
    const m=new T.Mesh(new T.SphereGeometry(1,20,14),new T.MeshStandardMaterial({color:hex,roughness:.73}));
    m.position.copy(toWorld(pt));m.scale.set(size[0],size[2],size[1]);m.renderOrder=5;group.add(m);return m;
  };
  const side=x=>x===0?"E":"D", [ra,rb,rc]=eixosNucleo(data.cn_reference_mm3);
  const nuclei=[],ustrs=[], population=ustrIniciais(data), luzUstr=.56;
  // Keep the muted pink as pigment instead of getting it by blending with
  // each layer behind the unit. Bodies and their contacts both write depth.
  const ustrPigment=v.cor("--ustr").lerp(new T.Color(0x696165),.27);
  data.nuclei_mm.forEach((p,i)=>{
    const center=toWorld(p);
    const ball=new T.SphereGeometry(1,20,12);
    const m=new T.Mesh(ball,new T.MeshBasicMaterial({color:0xffcb81,transparent:true,opacity:.065,depthWrite:false}));
    m.position.copy(center);m.scale.set(ra,rc,rb);group.add(m);nuclei.push(m);
    const ras=population[i], world=new Float32Array(ras.length);
    for(let j=0;j<ras.length;j+=3){world[j]=ras[j];world[j+1]=ras[j+2];world[j+2]=-ras[j+1];}
    const points=v.bolas(world,USTR_RAIO_MM,1.25,ustrPigment,ustrPigment,2);
    points.material.transparent=false;
    points.material.depthWrite=true;
    points.material.uniforms.opacidadeUnidade.value=1;
    points.luz.fill(luzUstr);points.aLuz.needsUpdate=true;group.add(points);ustrs.push({points,center,world,index:null,mascara:new Map()});
    label(labels,center.clone().add(new T.Vector3(i?1:-1,3.7,0)),"Núcleo coclear "+side(i)+"*","nucleo","#ffd292");
  });
  const white=0xc8dbe4, leds=[], cabos=[], mics=[], capas=[];
  const layers={}, layer=(id)=>{const o=new T.Group();group.add(o);layers[id]=o;return o;};
  const micLayer=layer('microfone'), cochlearLayer=layer('coclea'), cableLayer=layer('cabos'), feixeLayer=layer('cpro');
  const regioesFeixe=[];
  let ustrVisible=true;
  let wireSource,wireTex,incidenceTex,versaoCoclear=null;
  const entradasV19=[];
  let ultimoQuadro=null;
  data.microphones_mm.forEach((p,i)=>{
    const micWorld=new T.Vector3((i?1:-1)*83.64,20.89,0);
    const m=v.bolas(Float32Array.from(micWorld.toArray()),.8,3,new T.Color(.55,.60,.62),v.cor('--eletrico'));
    m.frustumCulled=false;m.material.uniforms.semNevoa.value=1;
    m.luz[0]=.32;m.aLuz.needsUpdate=true;micLayer.add(m);
    label(labels,micWorld.clone().add(new T.Vector3(0,-4.2,0)),"Microfone "+side(i),"microfone","#d3e5ee");
    const sg=i?1:-1;
    const entrance=new T.Vector3(sg*84.64,20.89,0);
    const c1=new T.Vector3(sg*84.14,20.89,0);
    const channel=new T.QuadraticBezierCurve3(entrance,c1,micWorld.clone());
    const tube=new T.Mesh(new T.TubeGeometry(channel,14,.62,10,false),
      new T.MeshBasicMaterial({color:white,transparent:true,opacity:.36,depthWrite:false}));
    micLayer.add(tube);
    const c=data.cochleae_mm[i];
    const xyz=placeCochlea(cochlearReference,c,i);
    const entrada=entradaCoclear(xyz,cochlearReference.bands,micWorld.toArray(),i?1:-1);
    const fio=v.fiosEspiral(Float32Array.from(entrada.ends.flat()),{...entrada,ear:i});
    fio.name="Fio e leque de entrada "+side(i);cableLayer.add(fio);cabos.push(fio.material.uniforms);
    mics.push(m);
    const edges=bordasEspiral(xyz,c[2],-c[1]), pts=[], tris=[];
    for(const [j,{inner,outer}] of edges.entries()){
      pts.push(...inner,...outer);
      if(j){const a=(j-1)*2;tris.push(a,a+2,a+1,a+1,a+2,a+3);}
    }
    const skin=new T.BufferGeometry();
    skin.setAttribute("position",new T.Float32BufferAttribute(pts,3));
    skin.setIndex(tris);skin.computeVertexNormals();
    const surface=new T.Mesh(skin,new T.MeshStandardMaterial({
      color:0x9880b8,emissive:0x634596,emissiveIntensity:.48,roughness:.46,
      side:T.DoubleSide,transparent:true,opacity:.37,depthWrite:false
    }));
    surface.name="Acabamento translúcido da espiral "+side(i);
    cochlearLayer.add(surface);capas.push(surface.material);
    // Draw the exact two existing edges as a subtle highlight at grazing angles.
    for(const key of ["inner","outer"]){
      const edge=new T.BufferGeometry().setFromPoints(edges.map(s=>new T.Vector3(...s[key])));
      cochlearLayer.add(new T.Line(edge,new T.LineBasicMaterial({color:0xbdc3d2,transparent:true,opacity:.28,depthWrite:false})));
    }
    const cochlea=v.bolas(xyz,v.R_UN,1.45,new T.Color(0xb5b6c3),v.cor("--excit"));
    // Static reference: visibility is not an incidence or a firing.
    cochlea.luz.fill(0);cochlea.aLuz.needsUpdate=true;
    cochlearLayer.add(cochlea);
    leds.push(luzCoclearV18(T,cochlea,cochlearReference.bands));
    const skinData=envelopeCpro(cochlearReference,c,data.nuclei_mm[i],i,ra);
    const original=criarCocleaV19(T,v,cochlearReference,c,micWorld.toArray(),i,skinData.perfil);
    cochlearLayer.add(original.pontos,original.luz);cableLayer.add(original.fio);feixeLayer.add(original.uniao);
    entradasV19.push({original,fio,cochlea,surface});
    original.pontos.visible=original.fio.visible=original.uniao.visible=false;
    const envelope=new T.BufferGeometry();
    envelope.setAttribute("position",new T.Float32BufferAttribute(skinData.position,3));
    envelope.setAttribute("aAlpha",new T.Float32BufferAttribute(skinData.alpha,1));
    envelope.setIndex(skinData.index);envelope.computeVertexNormals();
    const fascicle=new T.Mesh(envelope,materialFeixe(T));
    fascicle.name="Feixe contínuo · "+side(i);feixeLayer.add(fascicle);
    regioesFeixe.push({boca:skinData.boca,entrada:skinData.entrada,bulbo:skinData.bulbo,perfil:skinData.perfil,sinal:skinData.sinal,lados:skinData.lados,guias:skinData.guias,centroCoclear:original.hub,malha:fascicle,indicesInteiros:envelope.index});
    label(labels,toWorld(c).add(new T.Vector3(0,4,0)),"Cóclea "+side(i),"coclea","#c4d8c9");
  });
  const head={x:76.908,y:69.2055,z:72.15,base:-42.4655,cy:26.74,cz:0};
  const scale=new T.Group();group.add(scale);
  const span=[[-5,-15,-17],[5,-15,-17],[-5,-16.2,-17],[-5,-13.8,-17],[5,-16.2,-17],[5,-13.8,-17]]
    .map(x=>new T.Vector3(...x));
  scale.add(new T.LineSegments(new T.BufferGeometry().setFromPoints(span),new T.LineBasicMaterial({color:0xdfeaf0})));
  label(labels,new T.Vector3(0,-18,-17),"10 mm  |  500 cubos","regua","#dfeaf0");
  const onlyGross=new Set(["frontal","parietal","temporal","occipital"]);
  // A close view shows a slice of the true contact graph. Never build or
  // upload millions of curves to the renderer. Indexes are built only on zoom.
  const STEPS=14, NEAR_DEPTH=.71, FIELD=.85;
  const DIAMETRO=2*USTR_RAIO_MM*USTR_PONTA_FRACAO;
  let from=new Float32Array(256*STEPS*3),to=new Float32Array(from.length);
  let ta=new Float32Array(from.length),tb=new Float32Array(from.length);
  let wa=new Float32Array(from.length/3),wb=new Float32Array(wa.length);
  const samples=Array.from({length:STEPS+1},(_,i)=>(1-Math.cos(Math.PI*i/STEPS))/2);
  // Contacts and glyphs use the same pigment, illumination and fog.
  // Draw them in the opaque pass so nearby bodies occlude distant processes.
  const contactLines=v.tubos(from,to,DIAMETRO,0,[["ta",ta,3],["tb",tb,3],["wa",wa,1],["wb",wb,1]],
    "gl_FragColor = vec4(mix(uFundo, sombraUnidade(vSecao, cor, ativa, luzUstr), vFog), 1.0);",{
      decl:"varying vec2 vSecao; uniform vec3 uFundo, cor, ativa; uniform float luzUstr, uInspecao; "+v.sombraUnidade,
      corpo:"vSecao = perp * position.y;"
    });
  const somaUniforms=ustrs[0].points.material.uniforms;
  Object.assign(contactLines.material.uniforms,{cor:somaUniforms.cor,ativa:somaUniforms.ativa,luzUstr:{value:luzUstr},uInspecao:{value:0}});
  contactLines.material.vertexShader=contactLines.material.vertexShader.replace(
    "float w = max(max(W, 0.1 * max(2.0 * uRU, uMinU * px1)), minPx * px1);",
    "float w = mix(wa, wb, position.x) * uInspecao * (1.0 - smoothstep(.48, .70, -mv.z));").replace(
    "mv.xy += perp * w * 0.5 * position.y;",
    `vec3 tangente = mat3(modelViewMatrix) * mix(ta, tb, position.x);
     vec2 projetada = tangente.xy * -mv.z + mv.xy * tangente.z;
     float norm2 = dot(projetada, projetada);
     if (norm2 > 1e-18) perp = vec2(-projetada.y, projetada.x) * inversesqrt(norm2);
     mv.xy += perp * w * 0.5 * position.y;`);
  contactLines.material.depthTest=true;
  contactLines.material.depthWrite=true;
  contactLines.material.transparent=false;
  contactLines.material.blending=T.NoBlending;
  contactLines.renderOrder=-1;
  const contactAttrs=contactLines.geometry.attributes;
  for(const key of ["pa","pb","ta","tb","wa","wb"])contactAttrs[key].setUsage(T.DynamicDrawUsage);
  contactLines.name="Contatos locais entre territórios · raio de 3 cubos";
  contactLines.frustumCulled=false;contactLines.visible=false;group.add(contactLines);
  const right=new T.Vector3(), up=new T.Vector3();
  const a=new T.Vector3(), b=new T.Vector3(), av=new T.Vector3(), bv=new T.Vector3();
  const anchorA=new T.Vector3(), anchorB=new T.Vector3(), delta=new T.Vector3(), bend=new T.Vector3();
  const prev=new T.Vector3(), next=new T.Vector3(), tangentA=new T.Vector3(), tangentB=new T.Vector3();
  const lateral=new T.Vector3();
  function reservar(n){
    if(n*STEPS<=wa.length)return;
    // Grow the existing buffers' capacity without dropping links from view.
    // Dispose the GPU buffers before replacing the attributes on the geometry.
    contactLines.geometry.dispose();
    function grow(key,prev,size){
      const a=new Float32Array(prev.length*2);a.set(prev);
      contactLines.geometry.setAttribute(key,new T.InstancedBufferAttribute(a,size).setUsage(T.DynamicDrawUsage));
      return a;
    }
    from=grow("pa",from,3);to=grow("pb",to,3);
    ta=grow("ta",ta,3);tb=grow("tb",tb,3);
    wa=grow("wa",wa,1);wb=grow("wb",wb,1);
  }
  function larguraPertoDoSoma(dist,length){
    const edge=Math.min(dist,length-dist), u=T.MathUtils.clamp(edge/(.57*USTR_RAIO_MM),0,1);
    const fade=1-u*u*(3-2*u);
    return DIAMETRO+2*.135*USTR_RAIO_MM*fade;
  }
  function mostrarPontas(u, next){
    const attr=u.points.geometry.attributes.pontasLigadas;
    let dirty=false;
    for(const [i,mask] of u.mascara)if(!next.has(i)){attr.array[i]=0;dirty=true;}
    for(const [i,mask] of next)if(mask!==u.mascara.get(i)){attr.array[i]=mask;dirty=true;}
    if(dirty)attr.needsUpdate=true;
    u.mascara=next;
  }
  let lastView=null;
  function updateContacts(pos,view){
    const strength=visible&&ustrVisible?1-T.MathUtils.smoothstep(ctrl.sdomDepth,.47,.76):0;
    contactLines.material.uniforms.uInspecao.value=strength;
    if(!strength){
      contactLines.visible=false;
      if(lastView)for(const u of ustrs)mostrarPontas(u,new Map());
      lastView=null;return;
    }
    const layout=[pos.x,pos.y,pos.z,view.x,view.y,view.z,camera.aspect,v.canvas.clientHeight,
      ...ustrs.map(x=>x.points.geometry.instanceCount)];
    if(lastView&&layout.every((x,i)=>Math.abs(x-lastView[i])<(i<3?.00035:i<6?.001:.00001)))return;
    lastView=layout;
    right.setFromMatrixColumn(camera.matrixWorld,0);up.setFromMatrixColumn(camera.matrixWorld,1);
    const tan=Math.tan(camera.fov*Math.PI/360), halfWidth=tan*camera.aspect;
    const sampleCenter=pos.clone().addScaledVector(view,NEAR_DEPTH/2).toArray();
    const lo=sampleCenter.map(q=>q-FIELD),hi=sampleCenter.map(q=>q+FIELD);
    const pad=.022,reach=2*RAIO_TERRITORIAL_USTR_MM;
    let n=0;
    for(const u of ustrs){
      const {x,y,z}=u.center;
      const margin=FIELD+NEAR_DEPTH/2;
      if(Math.abs(x-pos.x)>ra+margin||Math.abs(y-pos.y)>rc+margin||Math.abs(z-pos.z)>rb+margin){
        if(u.mascara.size)mostrarPontas(u,new Map());
        continue;
      }
      u.index??=indexarTerritorios(u.world,RAIO_TERRITORIAL_USTR_MM);
      const mask=new Map(), shown=new Set(), drawn=u.points.geometry.instanceCount;
      u.index.naCaixa(lo,hi,i=>{
        if(i>=drawn)return;
        a.fromArray(u.world,3*i);av.copy(a).sub(pos);
        const da=av.dot(view), xa=av.dot(right), ya=av.dot(up);
        if(da < -reach || da > NEAR_DEPTH+reach ||
           Math.abs(xa) > halfWidth*(da+reach)+reach+pad ||
           Math.abs(ya) > tan*(da+reach)+reach+pad)return;
        u.index.contatosDesenhaveis(i,j=>{
          if(j>=drawn)return;
          const edge=Math.min(i,j)*(u.world.length/3)+Math.max(i,j);
          if(shown.has(edge))return;
          b.fromArray(u.world,3*j);bv.copy(b).sub(pos);
          const db=bv.dot(view), xb=bv.dot(right), yb=bv.dot(up);
          if(Math.max(da,db)<camera.near-pad||Math.min(da,db)>NEAR_DEPTH||
             (xa-da*halfWidth>pad&&xb-db*halfWidth>pad)||
             (-xa-da*halfWidth>pad&&-xb-db*halfWidth>pad)||
             (ya-da*tan>pad&&yb-db*tan>pad)||
             (-ya-da*tan>pad&&-yb-db*tan>pad))return;
          // Geometry is fixed in the world, not bent in the camera plane.
          // The screen direction only picks which decorative free cap to mask.
          delta.subVectors(b,a);
          const separation=delta.length();
          if(separation<1e-6)return;
          lateral.copy(delta).multiplyScalar(1/separation);
          const inset=Math.min(.27*USTR_RAIO_MM,separation*.20);
          anchorA.copy(a).addScaledVector(lateral,inset);
          anchorB.copy(b).addScaledVector(lateral,-inset);
          delta.subVectors(anchorB,anchorA);
          const length=delta.length();
          if(Math.abs(lateral.z)<.85)bend.set(0,0,1);else bend.set(0,1,0);
          // Prefer the same bend even if the camera only sees the other end.
          bend.cross(lateral).normalize().multiplyScalar((((i+j)&1)?1:-1)*(i<j?1:-1)*Math.min(.11*length,.011));
          shown.add(edge);
          reservar(n+1);
          prev.copy(anchorA);tangentA.copy(delta);
          let widthA=larguraPertoDoSoma(0,length);
          for(let k=1;k<=STEPS;k++){
            const t=samples[k], u=1-t, ix=n*STEPS+k-1, idx=ix*3;
            next.copy(anchorA).addScaledVector(delta,t).addScaledVector(bend,16*t*t*u*u);
            tangentB.copy(delta).addScaledVector(bend,32*t*u*(u-t));
            prev.toArray(from,idx);next.toArray(to,idx);
            tangentA.toArray(ta,idx);tangentB.toArray(tb,idx);
            const widthB=larguraPertoDoSoma(t*length,length);
            wa[ix]=widthA;wb[ix]=widthB;
            prev.copy(next);tangentA.copy(tangentB);widthA=widthB;
          }
          const dx=xb*da-xa*db,dy=yb*da-ya*db;
          if(dx*dx+dy*dy>1e-15){
            const angle=Math.atan2(dy,dx);
            if(da>.003&&da<.52)mask.set(i,(mask.get(i)||0)|(1<<setorUstr(a,angle)));
            if(db>.003&&db<.52)mask.set(j,(mask.get(j)||0)|(1<<setorUstr(b,angle+Math.PI)));
          }
          n++;
        });
      });
      mostrarPontas(u,mask);
    }
    contactLines.geometry.instanceCount=n*STEPS;
    if(n)for(const key of ["pa","pb","ta","tb","wa","wb"]){
      const attr=contactAttrs[key];
      attr.clearUpdateRanges();
      attr.addUpdateRange(0,n*STEPS*attr.itemSize);
      attr.needsUpdate=true;
    }
    contactLines.visible=n>0;
  }
  function update(){
    const pos=camera.position;
    const ampliar=tecnica||mode!=="mapa"?0:T.MathUtils.smoothstep(pos.distanceTo(centro),90,150);
    for(const obj of casca){
      obj.scale.setScalar(1).lerp(ajuste,ampliar);
      obj.position.copy(origem).multiply(ajuste).sub(centro).multiplyScalar(-ampliar);
    }
    scale.visible=ampliar===0;

    for(const nucleus of nuclei)nucleus.visible=regionsVisible;
    const view=camera.getWorldDirection(new T.Vector3());
    let nearest=Infinity;
    for(const {points,center,world} of ustrs){
      const ellipsoid=Math.hypot((pos.x-center.x)/ra,(pos.y-center.y)/rc,(pos.z-center.z)/rb);
      const surface=Math.max(0,ellipsoid-1)*Math.min(ra,rb,rc);
      nearest=Math.min(nearest,surface);
      const depth=Math.max(.05,(center.x-pos.x)*view.x+(center.y-pos.y)*view.y+(center.z-pos.z)*view.z);
      const pxPerMm=v.canvas.clientHeight/(2*Math.tan(camera.fov*Math.PI/360)*depth);
      // Selection of connected endpoints cannot change with pixel density
      // in the local inspection range. Restore the overview LOD outside it.
      points.visible=ustrVisible;
      points.geometry.instanceCount=surface<=.80?world.length/3:ustrVisiveis(pxPerMm);
    }
    ctrl.sdomDepth=visible?nearest:Infinity;
    v.ajustarSensibilidadeCamera();
    updateContacts(pos,view);
    for(const [k,obj] of Object.entries(meshes))obj.visible=regionsVisible&&(mode==="mapa"||k==="tronco");
    for(const x of labels)x.r.oculto=!visible || (x.kind==="regua"&&!scale.visible) || (layers[x.kind]?.visible===false) || (!regionsVisible && x.kind in meshes) || !(mode==="tronco"?["tronco","nucleo","regua"].includes(x.kind):
      regionsVisible && pos.distanceTo(new T.Vector3(0,25,0))>120 ? onlyGross.has(x.kind) : onlyGross.has(x.kind)||["nucleo","microfone","coclea","regua"].includes(x.kind));
  }
  function focus(k){
    const goingToDetail=k==="tronco";
    const direction=camera.position.clone().sub(ctrl.target).normalize();
    mode=goingToDetail?"tronco":"mapa";
    camera.up.set(0,1,0);
    const aspect=Math.max(.24,camera.aspect);
    if(mode==="tronco"){
      if(!direction.lengthSq())direction.set(.56,.31,-1).normalize();
      ctrl.target.set(0,3,6);camera.position.copy(ctrl.target).addScaledVector(direction,42+9/aspect);
    }
    else {const d=Math.max(154,128/aspect);ctrl.target.set(0,28,11);camera.position.set(d*.56,28+d*.31,11-d);}
    ctrl.update();update();
  }
  cena.add(group); update();
  const exterior=(x,y,z)=>foraDaCabeca(x,y,z,head);
  const criadoras=new Map();
  let sobreposicao=null;
  function carregarCriadoras(units,paisExatos=false){
    for(const p of criadoras.values())if(p.ativa){p.origem.points.luz[p.index]=luzUstr;p.origem.points.aLuz.needsUpdate=true;}
    criadoras.clear();
    if(sobreposicao){
      group.remove(sobreposicao);sobreposicao.material.dispose();sobreposicao.geometry.dispose();sobreposicao=null;
    }
    const pos=[];
    for(const {side,index,time} of criadorasDoRegistro(units,ustrs.map(u=>u.world),paisExatos)){
      const id=side+":"+index;
      if(!criadoras.has(id)){
        const origem=ustrs[side];
        criadoras.set(id,{origem,index,slot:pos.length/3,tempos:[],ativa:false});
        pos.push(...origem.world.subarray(3*index,3*index+3));
      }
      criadoras.get(id).tempos.push(time);
    }
    if(!criadoras.size)return;
    sobreposicao=v.bolas(Float32Array.from(pos),USTR_RAIO_MM,1.25,ustrPigment,ustrPigment,2);
    sobreposicao.luz.fill(-1);sobreposicao.aLuz.needsUpdate=true;
    group.add(sobreposicao);
  }
  function marcarCriadoras(t){
    if(!sobreposicao)return;
    sobreposicao.visible=ustrVisible;
    const ponta=sobreposicao.geometry.attributes.pontasLigadas;
    for(const p of criadoras.values()){
      // 16 ms of simulated time = 0.4 s at 1× in the slowed room replay.
      // This is a visual cue, not an earlier event in the PCRT.
      const ativa=p.tempos.some(u=>t>=u-16&&t<u+30);
      if(ativa!==p.ativa){
        p.ativa=ativa;
        p.origem.points.luz[p.index]=ativa?-1:luzUstr;p.origem.points.aLuz.needsUpdate=true;
        sobreposicao.luz[p.slot]=ativa?luzUstr:-1;sobreposicao.aLuz.needsUpdate=true;
      }
      if(ativa){
        const mask=p.origem.points.geometry.attributes.pontasLigadas.array[p.index];
        if(ponta.array[p.slot]!==mask){ponta.array[p.slot]=mask;ponta.needsUpdate=true;}
      }
    }
  }
  return {group,vistaTecnica,focus,update,exterior,regioesFeixe,carregarCriadoras,marcarCriadoras,ustrPigment,
    setLayer(id,on){if(id==='ustr')ustrVisible=Boolean(on);else if(layers[id])layers[id].visible=Boolean(on);update();},
    setCocleaCompartilhada(versao){
      versaoCoclear=versao;ultimoQuadro=null;
      const on=usaCocleaV19(versao);
      for(const {original,fio,cochlea,surface} of entradasV19){
        fio.visible=cochlea.visible=!on;
        original.pontos.visible=original.fio.visible=on;
        original.uniao.visible=on&&versao!=="v20.5";
        original.dose(0);surface.material.emissiveIntensity=on?.06:.48;
      }
      update();
    },
    inspecionarCoclea(interno){
      ultimoQuadro=null;
      for(const {original} of entradasV19)original.uniao.visible=usaCocleaV19(versaoCoclear)&&versaoCoclear!=="v20.5"&&!interno;
    },
    statusCoclea(){
      return {versao:versaoCoclear,compartilhada:usaCocleaV19(versaoCoclear),halo:entradasV19.map(({original})=>original.luz.visible)};
    },
    benchCreator(index){
      const u=ustrs[0];return index>=0&&index<u.world.length/3?new T.Vector3().fromArray(u.world,index*3):null;
    },
    poseBenchCreator(index,axis,amount){
      const u=ustrs[0], {uBirthCenter,uBirthAxis,uBirthOpen}=u.points.material.uniforms;
      if(index<0||index>=u.world.length/3)return;
      uBirthCenter.value.fromArray(u.world,index*3);
      uBirthAxis.value.copy(axis);
      uBirthOpen.value=amount;
    },
    focusCochlea(){
      const [x,y,z]=data.cochleae_mm[0];
      ctrl.target.set(x,z,-y);
      camera.position.copy(ctrl.target).add(new T.Vector3(1.10,.95,3.25));
      ctrl.update();update();
    },focusNucleus(side){
      const nucleus=nuclei[side];if(!nucleus)return;
      // Re-aim the orbit inside the actual atlas region, not the visual Cpro mouth.
      ctrl.target.copy(nucleus.position);
      camera.position.copy(ctrl.target).add(new T.Vector3(side===0?-.08:.08,.06,.22));
      ctrl.update();update();
    },luzV18(d,ix){
      const green=d?.green;
      if(ix===ultimoQuadro?.ix&&green===ultimoQuadro.green)return;
      ultimoQuadro={green,ix};
      if(d&&d!==wireSource){
        wireTex?.dispose();incidenceTex?.dispose();wireSource=d;
        const pulses=new Uint8Array(d.NF*130);
        const texels=new Uint8Array(d.NF*130);
        for(let f=0;f<d.NF;f++)for(let ear=0;ear<2;ear++){
          texels.set(d.som[ear].subarray(f*64,f*64+64),f*130+ear*65);
          texels[f*130+ear*65+64]=d.CAN[ear*d.NF+f];
          const base=f*130+ear*65;
          for(let b=0;b<64;b++)pulses[base+b]=d.green?.[ear]?.[f*64+b]>0?Math.round(44+211*Math.min(1,d.green[ear][f*64+b])):0;
          pulses[base+64]=Math.max(...pulses.subarray(base,base+64));
        }
        wireTex=new T.DataTexture(texels,130,d.NF,T.RedFormat,T.UnsignedByteType);
        wireTex.unpackAlignment=1;wireTex.magFilter=wireTex.minFilter=T.NearestFilter;wireTex.needsUpdate=true;
        for(const u of cabos){u.tex.value=wireTex;u.quadro.value=d.FR;u.nq.value=d.NF;}
        incidenceTex=new T.DataTexture(pulses,130,d.NF,T.RedFormat,T.UnsignedByteType);
        incidenceTex.unpackAlignment=1;incidenceTex.magFilter=incidenceTex.minFilter=T.NearestFilter;incidenceTex.needsUpdate=true;
        for(const {original} of entradasV19){const u=original.fio.material.uniforms;u.tex.value=incidenceTex;u.quadro.value=d.FR;u.nq.value=d.NF;}
      }
      for(const [i,u] of cabos.entries()){
        const level=ix>=0&&d?(d.CAN[i*d.NF+ix]||0)/255:0;
        mics[i].luz[0]=.32+.68*level;mics[i].aLuz.needsUpdate=true;
        const original=entradasV19[i].original,compartilhada=usaCocleaV19(versaoCoclear);
        const dose=compartilhada?doseCoclear(green,i,ix):0;
        original.dose(dose);
        original.leds.fill(0);
        if(compartilhada&&green&&ix>=0)original.leds.set(green[i].subarray(ix*64,ix*64+64));
        const h=original.fio.material.uniforms;
        h.ativo.value=dose>0?1:0;h.uT.value=ix>=0?(ix+.1)*d.FR:0;h.uTv.value=h.uT.value;
        capas[i].emissiveIntensity=compartilhada?.06+.20*dose:.48+.48*level;
        u.ativo.value=ix>=0?1:0;
        u.uT.value=ix>=0?(ix+.1)*d.FR:0;u.uTv.value=u.uT.value;
      }
      for(const [i,light] of leds.entries())if(ix<0||!green)light.fill(0);
        else light.set(green[i].subarray(ix*64,ix*64+64));
    },setVisible(on){visible=on;group.visible=on;update();},
    setRegions(on){regionsVisible=Boolean(on);update();},
    dispose(){wireTex?.dispose();incidenceTex?.dispose();cena.remove(group);group.traverse(n=>{n.geometry?.dispose();n.material?.dispose();});for(const x of labels){x.r.oculto=true;x.r.d.style.display="none";}}};
}

