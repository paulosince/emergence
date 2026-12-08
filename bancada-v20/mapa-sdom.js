import {indexarTerritorios,RAIO_TERRITORIAL_USTR_MM} from "./contatos-ustr.js";
import {eixosNucleo,ustrIniciais,ustrVisiveis,USTR_RAIO_MM} from "./ustr-iniciais.js";
import {feixeCoclear} from "./feixe-coclear.js";
import {placeCochlea} from "./geometria-coclear.js";
// Static anatomical inspection in the shared renderer. Never feeds the PCRT.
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
    meshes[r.id]=node;group.add(node);
    const points=p.length/3;let center=new T.Vector3();
    for(let i=0;i<p.length;i+=3){center.x+=p[i];center.y+=p[i+1];center.z+=p[i+2];}
    center.multiplyScalar(1/points);
    const positions={frontal:[0,52,-28],parietal:[1,69,22],temporal:[-35,39,1],
      occipital:[0,44,41],insula:[25,33,0],cingulo:[-4,45,10],profundo:[26,31,8],
      talamo:[7,26,13],tronco:[0,-10,0],ventriculos:[-4,42,25]};
    label(labels,positions[r.id]?new T.Vector3(...positions[r.id]):center,names[r.id],r.id,colorText(colors[r.id]));
  }
  const marker=(pt, size, hex)=>{
    const m=new T.Mesh(new T.SphereGeometry(1,20,14),new T.MeshStandardMaterial({color:hex,roughness:.73}));
    m.position.copy(toWorld(pt));m.scale.set(size[0],size[2],size[1]);m.renderOrder=5;group.add(m);return m;
  };
  const side=x=>x===0?"E":"D", [ra,rb,rc]=eixosNucleo(data.cn_reference_mm3);
  const nuclei=[],ustrs=[], population=ustrIniciais(data);
  data.nuclei_mm.forEach((p,i)=>{
    const center=toWorld(p);
    const ball=new T.SphereGeometry(1,20,12);
    const m=new T.Mesh(ball,new T.MeshBasicMaterial({color:0xffcb81,transparent:true,opacity:.065,depthWrite:false}));
    m.position.copy(center);m.scale.set(ra,rc,rb);group.add(m);nuclei.push(m);
    const ras=population[i], world=new Float32Array(ras.length);
    for(let j=0;j<ras.length;j+=3){world[j]=ras[j];world[j+1]=ras[j+2];world[j+2]=-ras[j+1];}
    const color=v.cor("--ustr");
    const points=v.bolas(world,USTR_RAIO_MM,1.25,color,color,2);
    points.luz.fill(.56);points.aLuz.needsUpdate=true;group.add(points);ustrs.push({points,center,world,index:null});
    label(labels,center.clone().add(new T.Vector3(i?1:-1,3.7,0)),"Núcleo coclear "+side(i)+"*","nucleo","#ffd292");
  });
  const white=0xc8dbe4;
  data.microphones_mm.forEach((p,i)=>{
    const m=marker(p,[.8,.8,.8],white);
    label(labels,m.position.clone().add(new T.Vector3(0,-4.2,0)),"Microfone "+side(i),"orelha","#d3e5ee");
    const p0=data.pavilions_mm[i], sg=i?1:-1;
    const entrance=toWorld([p0[0]+sg*2.2,3.8,10.5]);
    const c1=toWorld([p0[0]+sg,2.8,10.4]);
    const channel=new T.QuadraticBezierCurve3(entrance,c1,m.position.clone());
    const tube=new T.Mesh(new T.TubeGeometry(channel,14,.62,10,false),
      new T.MeshBasicMaterial({color:white,transparent:true,opacity:.36,depthWrite:false}));
    group.add(tube);
    const c=data.cochleae_mm[i];
    const cochlea=v.bolas(placeCochlea(cochlearReference,c,i),v.R_UN,1.45,v.cor("--ponto"),v.cor("--excit"));
    // Static reference: visibility is not an incidence or a firing.
    cochlea.luz.fill(.19);cochlea.aLuz.needsUpdate=true;
    group.add(cochlea);
    const guides=feixeCoclear(cochlearReference,c,data.nuclei_mm[i],i,ra);
    const endpoints=[],inks=[];
    const bright=new T.Color(0xd3dbe8), violet=new T.Color(0xbcaff0);
    for(const {points,band} of guides){
      const color=bright.clone().lerp(violet,band/63);
      for(let j=1;j<points.length;j++){
        endpoints.push(...points[j-1],...points[j]);
        inks.push(color.r,color.g,color.b,color.r,color.g,color.b);
      }
    }
    const geometry=new T.BufferGeometry();
    geometry.setAttribute("position",new T.Float32BufferAttribute(endpoints,3));
    geometry.setAttribute("color",new T.Float32BufferAttribute(inks,3));
    const guidesMesh=new T.LineSegments(geometry,new T.LineBasicMaterial({
      vertexColors:true,transparent:true,opacity:.23,depthWrite:false
    }));
    guidesMesh.name="Referência visual das Cpros "+side(i);
    guidesMesh.renderOrder=2;
    group.add(guidesMesh);
    label(labels,toWorld(c).add(new T.Vector3(0,4,0)),"Cóclea "+side(i),"orelha","#c4d8c9");
  });
  // Robotic enclosure: a dome ending at a flat base. The survey shell is
  // an outline, not anatomy, nor an acoustic boundary in this map.
  const shell=new T.Group();group.add(shell);
  const wire=new T.LineBasicMaterial({color:0x93adc0,transparent:true,opacity:.25,depthWrite:false});
  const head={x:56,y:64,z:65,base:-23,cy:19,cz:-2};
  const dome=new T.SphereGeometry(1,64,30,0,2*Math.PI,0,Math.acos((head.base-head.cy)/head.y));
  dome.scale(head.x,head.y,head.z);dome.translate(0,head.cy,head.cz);
  const headLines=new T.EdgesGeometry(dome,24);dome.dispose();shell.add(new T.LineSegments(headLines,wire));
  const rings=(p)=>{const line=new T.Line(new T.BufferGeometry().setFromPoints(p),wire);shell.add(line);};
  const outline=[],base=[],front=[];
  const radius=Math.sqrt(1-((head.base-head.cy)/head.y)**2);
  for(let i=0;i<=100;i++){
    const t=i*Math.PI*2/100;
    const y=Math.max(head.base,head.cy+Math.sin(t)*head.y);
    outline.push(new T.Vector3(Math.cos(t)*head.x,y,head.cz));
    front.push(new T.Vector3(0,y,head.cz+Math.cos(t)*head.z));
    base.push(new T.Vector3(Math.cos(t)*head.x*radius,head.base,head.cz+Math.sin(t)*head.z*radius));
  }rings(outline);rings(front);rings(base);
  for(const [i,p] of data.pavilions_mm.entries()){
    const sg=i?1:-1;
    for(const f of [0,.28,.56,.83,1]){
      const ring=[];
      for(let j=0;j<=40;j++){const theta=Math.PI*j/40;
        ring.push(toWorld([p[0]+sg*5.5*Math.sin(theta)*Math.sqrt(1-f*f),p[1]-5.2*f,p[2]+9*Math.cos(theta)*Math.sqrt(1-f*f)]));}
      rings(ring);
    }
  }
  const scale=new T.Group();group.add(scale);
  const span=[[-5,-15,-17],[5,-15,-17],[-5,-16.2,-17],[-5,-13.8,-17],[5,-16.2,-17],[5,-13.8,-17]]
    .map(x=>new T.Vector3(...x));
  scale.add(new T.LineSegments(new T.BufferGeometry().setFromPoints(span),new T.LineBasicMaterial({color:0xdfeaf0})));
  label(labels,new T.Vector3(0,-18,-17),"10 mm  |  500 cubos","regua","#dfeaf0");
  const onlyGross=new Set(["frontal","parietal","temporal","occipital"]);
  // A close view shows a slice of the true contact graph. Never build or
  // upload millions of curves to the renderer. Indexes are built only on zoom.
  const MAX_LINKS=360, STEPS=6, NEAR_DEPTH=.64, FIELD=.72;
  const strokes=new Float32Array(MAX_LINKS*STEPS*6);
  const contactGeometry=new T.BufferGeometry();
  const contactPosition=new T.BufferAttribute(strokes,3).setUsage(T.DynamicDrawUsage);
  contactGeometry.setAttribute("position",contactPosition);
  const contactInk=new T.LineBasicMaterial({color:0xbb83a7,transparent:true,opacity:.36,depthWrite:false});
  const contactLines=new T.LineSegments(contactGeometry,contactInk);
  contactLines.name="Contatos locais entre territórios · raio de 3 cubos";
  contactLines.frustumCulled=false;contactLines.visible=false;group.add(contactLines);
  const right=new T.Vector3(), up=new T.Vector3(), dv=new T.Vector3();
  const a=new T.Vector3(), b=new T.Vector3(), sideBend=new T.Vector3();
  const anchorA=new T.Vector3(), anchorB=new T.Vector3(), prev=new T.Vector3(), current=new T.Vector3();
  const zAxis=new T.Vector3(0,0,1), yAxis=new T.Vector3(0,1,0);
  let lastView=null;
  function updateContacts(pos,view){
    if(!visible||pos.distanceToSquared(ctrl.target)>1.6**2){
      contactLines.visible=false;lastView=null;return;
    }
    const layout=[pos.x,pos.y,pos.z,view.x,view.y,view.z,camera.aspect,v.canvas.clientHeight,
      ...ustrs.map(x=>x.points.geometry.instanceCount)];
    if(lastView&&layout.every((x,i)=>Math.abs(x-lastView[i])<(i<6?.002:.00001)))return;
    lastView=layout;
    right.setFromMatrixColumn(camera.matrixWorld,0);up.setFromMatrixColumn(camera.matrixWorld,1);
    const tan=Math.tan(camera.fov*Math.PI/360),halfWidth=tan*camera.aspect;
    const sampleCenter=pos.clone().addScaledVector(view,NEAR_DEPTH/2).toArray();
    let n=0;
    for(const u of ustrs){
      const {x,y,z}=u.center;
      if(Math.abs(x-pos.x)>ra+FIELD||Math.abs(y-pos.y)>rc+FIELD||Math.abs(z-pos.z)>rb+FIELD)continue;
      u.index??=indexarTerritorios(u.world,RAIO_TERRITORIAL_USTR_MM);
      const visibleNodes=new Set(), candidates=[];
      u.index.naCaixa(sampleCenter.map(q=>q-FIELD),sampleCenter.map(q=>q+FIELD),i=>{
        if(i>=u.points.geometry.instanceCount)return;
        dv.fromArray(u.world,3*i).sub(pos);
        const d=dv.dot(view);
        if(d<.035||d>NEAR_DEPTH)return;
        const sx=dv.dot(right)/(halfWidth*d), sy=dv.dot(up)/(tan*d);
        if(Math.abs(sx)>1.14||Math.abs(sy)>1.14)return;
        visibleNodes.add(i);candidates.push([i,.30*d+.035*(sx*sx+sy*sy)]);
      });
      candidates.sort((a,b)=>a[1]-b[1]||a[0]-b[0]);
      for(const [i] of candidates){
        if(n>=MAX_LINKS)break;
        u.index.contatos(i,j=>{
          if(n>=MAX_LINKS||!visibleNodes.has(j))return;
          a.fromArray(u.world,3*i);b.fromArray(u.world,3*j);dv.subVectors(b,a);
          const len=dv.length();if(len<1e-6)return;
          sideBend.crossVectors(dv,Math.abs(dv.z)>.85*len?yAxis:zAxis).normalize();
          // Avoid drawing edge ink through the centers of the two cell bodies.
          const inset=Math.min(.42,.52*USTR_RAIO_MM/len);
          anchorA.copy(a).lerp(b,inset);anchorB.copy(b).lerp(a,inset);
          const drift=(i+j)%2===0?.18:-.18;
          prev.copy(anchorA);
          for(let k=1;k<=STEPS;k++){
            const t=k/STEPS;
            current.copy(anchorA).lerp(anchorB,t).addScaledVector(sideBend,len*drift*Math.sin(Math.PI*t));
            const offset=(n*STEPS+k-1)*6;
            prev.toArray(strokes,offset);current.toArray(strokes,offset+3);
            prev.copy(current);
          }
          n++;
        });
      }
    }
    contactGeometry.setDrawRange(0,n*STEPS*2);
    contactPosition.needsUpdate=true;
    contactLines.visible=n>0;
  }
  function update(){
    const pos=camera.position,s=((pos.x/head.x)**2+((pos.y-head.cy)/head.y)**2+((pos.z-head.cz)/head.z)**2);
    const outside=pos.y<head.base || s>1;
    shell.visible=visible&&mode==="mapa"&&outside;
    for(const nucleus of nuclei)nucleus.visible=regionsVisible;
    const view=camera.getWorldDirection(new T.Vector3());
    for(const {points,center} of ustrs){
      const depth=Math.max(.05,(center.x-pos.x)*view.x+(center.y-pos.y)*view.y+(center.z-pos.z)*view.z);
      const pxPerMm=v.canvas.clientHeight/(2*Math.tan(camera.fov*Math.PI/360)*depth);
      points.geometry.instanceCount=ustrVisiveis(pxPerMm);
    }
    updateContacts(pos,view);
    for(const [k,obj] of Object.entries(meshes))obj.visible=regionsVisible&&(mode==="mapa"||k==="tronco");
    for(const x of labels)x.r.oculto=!visible || (!regionsVisible && x.kind in meshes) || !(mode==="tronco"?["tronco","nucleo","regua"].includes(x.kind):
      onlyGross.has(x.kind)||["nucleo","orelha","regua"].includes(x.kind));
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
  return {group,focus,update,setVisible(on){visible=on;group.visible=on;update();},
    setRegions(on){regionsVisible=Boolean(on);update();},
    dispose(){cena.remove(group);group.traverse(n=>{n.geometry?.dispose();n.material?.dispose();});for(const x of labels){x.r.oculto=true;x.r.d.style.display="none";}}};
}
