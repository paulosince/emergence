import {RoundedBoxGeometry} from "three/addons/geometries/RoundedBoxGeometry.js";

// Carenagem de apresentação em mm. Os contornos derivados do core são a referência.
export function vestir(T,raiz,corpo,chao){
  const grupo=new T.Group();raiz.add(grupo);
  const acabamento=(color,metalness=.15,roughness=.36)=>new T.MeshStandardMaterial({color,metalness,roughness});
  const porcelana=acabamento(0xffefdc),verde=acabamento(0x125252,.32),junta=acabamento(0x203949,.48),
    pneu=acabamento(0x101d2a,.08,.72),vidro=acabamento(0x071625,.38,.18),ouro=acabamento(0xffbd46,.42),
    luz=new T.MeshBasicMaterial({color:0x70ffe0}),brilho=new T.MeshBasicMaterial({color:0xf4ffff});
  function colocar(geo,mat,x,y,z){
    const m=new T.Mesh(geo,mat);m.position.set(x,y,z);grupo.add(m);return m;
  }
  function caixa(x,y,z,w,h,d,r,mat){return colocar(new RoundedBoxGeometry(w,h,d,4,r),mat,x,y,z)}
  function disco(x,y,z,r,h,mat,eixo){
    const m=colocar(new T.CylinderGeometry(r,r,h,48),mat,x,y,z);
    if(eixo==="x")m.rotation.z=Math.PI/2;
    if(eixo==="z")m.rotation.x=Math.PI/2;
    return m;
  }
  function bola(x,y,z,r,mat){return colocar(new T.SphereGeometry(r,32,20),mat,x,y,z)}
  // Seções transversais do casco, da base à gola. A última coluna
  // controla a abertura do painel marfim sobre o casco verde.
  // Altura, largura, profundidade frontal, traseira e limite do painel.
  const secoes=[[-319,1,55,-54,0],[-314,72,95,13,0],[-300,90,109,25,.09],
    [-265,95,111,36,.15],[-218,100,110,52,.24],[-182,108,108,70,.37],
    [-151,117,106,94,.65],[-134,122,103,104,1.12],[-124,123,100,106,1.65],
    [-119,122,98,105,2.2],[-113,121,95,102,Math.PI],
    [-98,113,83,87,Math.PI],[-79,79,56,60,Math.PI],[-68,35,34,34,Math.PI],[-67,0,0,0,Math.PI]];
  const linhas=secoes[0].map((_,k)=>new T.SplineCurve(secoes.map((p,i)=>new T.Vector2(i,p[k]))));
  const amostras=Array.from({length:141},(_,i)=>linhas.map(l=>l.getPoint(i/140).y));
  function casco(a,b,mat,n){
    const coords=[],indices=[];
    for(const [i,[y,w,f,tr,lim]] of amostras.entries()){
      for(let j=0;j<=n;j++){
        const u=a+(b-a)*j/n, borda=T.MathUtils.clamp(lim,0,Math.PI);
        const t=u<=1?u*borda:borda+(u-1)*(Math.PI-borda);
        const sulco=1-(1-Math.min(1,Math.abs(u-1)*16))*Math.min(1,borda*5,(Math.PI-borda)*5);
        const x=(w+2*sulco)*Math.sin(t);
        let z=(tr-f)/2-((tr+f)/2+2*sulco)*Math.cos(t);
        // Cavidade circular inclinada com o peito.
        const r=Math.hypot(x,y+143);
        if(z<0&&r<27)z=T.MathUtils.lerp(-94+.18*(y+143),z,T.MathUtils.smoothstep(r,21,27));
        coords.push(x,y,z);
        const k=i*(n+1)+j;
        if(i&&j)indices.push(k-n-2,k-1,k,k-n-2,k,k-n-1);
      }
    }
    const geo=new T.BufferGeometry();
    geo.setAttribute("position",new T.Float32BufferAttribute(coords,3));
    geo.setIndex(indices);geo.computeVertexNormals();
    const m=colocar(geo,mat,0,0,0);
    const espelho=m.clone();espelho.scale.x=-1;grupo.add(espelho);
  }
  casco(0,.987,porcelana,80);casco(.987,1.013,junta,4);casco(1.013,2,verde,52);
  disco(0,-67,0,30,7,junta);
  bola(0,-48,0,25,pneu).scale.y=1.26;
  // Cúpula de apresentação ampliada para o retrato.
  const inicioCabeca=grupo.children.length;
  // Visor e óptica seguem a superfície elipsoidal, inclusive em perfil.
  const tela=document.createElement("canvas");tela.width=1024;tela.height=824;
  const ctxFace=tela.getContext("2d");ctxFace.translate(512,412);ctxFace.scale(-6,-6);
  function ret(w,h,r,cor){
    ctxFace.fillStyle=cor;ctxFace.beginPath();ctxFace.roundRect(-w/2,-h/2,w,h,r);ctxFace.fill();
  }
  function ponto(x,y,r,cor){
    ctxFace.fillStyle=cor;ctxFace.beginPath();ctxFace.arc(x,y,r,0,Math.PI*2);ctxFace.fill();
  }
  ret(124,72,26,"#292928");ret(121,69,25,"#081319");
  for(const s of [-1,1]){
    const x=28*s;
    for(const [r,cor] of [[15,"#425f5a"],[14,"#0a161c"],[12,"#977448"],[11,"#07172a"],[9,"#18426a"],[7,"#030c16"]])ponto(x,-7,r,cor);
    ponto(x+3,-2,1.8,"#ffffff");ponto(x-4,-11,1,"#9feaff");
    ctxFace.strokeStyle="#9affd5";ctxFace.lineWidth=4;ctxFace.lineCap="round";
    ctxFace.shadowColor="#57efaa";ctxFace.shadowBlur=26;
    ctxFace.beginPath();ctxFace.moveTo(x-12,16);ctxFace.quadraticCurveTo(x,23,x+12,16);ctxFace.stroke();ctxFace.shadowBlur=0;
  }
  const textura=new T.CanvasTexture(tela);textura.colorSpace=T.SRGBColorSpace;
  const cab=bola(0,22,0,65,porcelana);cab.scale.set(1.16,.91,1);
  const face=new T.SphereGeometry(65.2,96,64,Math.PI,Math.PI);
  const {position,uv}=face.attributes;
  for(let i=0;i<position.count;i++)uv.setXY(i,.5-position.getX(i)*1.16*6/1024,.5+position.getY(i)*.91*6/824);
  colocar(face,new T.MeshBasicMaterial({map:textura,alphaTest:.5}),0,22,0).scale.copy(cab.scale);
  const aco=acabamento(0xb7b9b5,.52);
  function ligar(a,b,r,mat){
    const vetor=b.clone().sub(a),meio=a.clone().lerp(b,.5);
    const m=colocar(new T.CylinderGeometry(r,r,vetor.length(),24),mat,...meio.toArray());
    m.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),vetor.normalize());return m;
  }
  const V=(...args)=>new T.Vector3(...args);
  const cabeca=new T.Group();grupo.add(cabeca);
  for(const m of grupo.children.slice(inicioCabeca,-1))cabeca.add(m);
  grupo.userData.ajustarCabeca=raios=>{
    cabeca.scale.set(raios.x/(65*1.16),raios.y/(65*.91),raios.z/65);
    cabeca.position.y=25-22*cabeca.scale.y;
    return {x:82*cabeca.scale.x,y:25-5*cabeca.scale.y};
  };
  grupo.userData.ajustarCabeca(new T.Vector3(60,64,70));
  disco(0,-270,-35,28,286,junta,"x");
  for(const s of [-1,1]){
    const inicio=grupo.children.length;
    disco(s*72,17,0,24,11,verde,"x");disco(s*79,17,0,16,6,ouro,"x");
    for(const m of grupo.children.slice(inicio))cabeca.add(m);
    const p=corpo.getObjectByName(s<0?"roda_esquerda":"roda_direita").position;
    const {y,z}=p;
    disco(s*110,y,z,46,54,verde,"x");
    disco(p.x,y,z,75,43,pneu,"x");
    for(const d of [-19,19])colocar(new T.TorusGeometry(68,6.8,12,64),pneu,p.x+d,y,z).rotation.y=Math.PI/2;
    for(const [d,r,mat] of [[22,60,junta],[24,53,verde],[27,16,ouro]])
      disco(p.x+s*d,y,z,r,5,mat,"x");
    for(let i=0;i<8;i++)disco(p.x+s*27,y+44*Math.cos(i*Math.PI/4),z+44*Math.sin(i*Math.PI/4),2.6,3,aco,"x");
    // Postura ilustrativa, com os cotovelos ligeiramente afastados.
    const a=V(s*127,-119,-16),b=V(s*156,-182,-93),h=V(s*130,-226,-175);
    disco(s*116,-119,-16,32,34,porcelana,"x");
    disco(s*133,-119,-16,25,13,verde,"x");
    ligar(a,b,16,porcelana);bola(...a.toArray(),17,porcelana);
    disco(s*144,-119,-16,6,4,aco,"x");
    ligar(b,h,16,porcelana);
    const delta=V(0,13,-8);
    ligar(b.clone().lerp(h,.19).add(delta),b.clone().lerp(h,.85).add(delta),3,ouro);
    bola(...b.toArray(),21,verde);disco(s*175,b.y,b.z,10,5,aco,"x");
    disco(s*178,b.y,b.z,4,2,junta,"x");
    bola(...h.toArray(),15,junta);
    caixa(h.x,h.y-10,h.z-8,41,31,30,9,verde).rotation.x=.44;
    for(const k of [-1,0,1]){
      const base=V(h.x+s*k*13,h.y-20,h.z-(k===-1?20:9));
      const meio=base.clone().add(V(-s*3,-15,k===-1?-10:-6));
      const ponta=meio.clone().add(V(-s*5,-10,4));
      bola(...base.toArray(),6,junta);ligar(base,meio,5,porcelana);
      bola(...meio.toArray(),5,porcelana);ligar(meio,ponta,5,porcelana);bola(...ponta.toArray(),5,porcelana);
    }
  }
  for(const p of corpo.children.filter(o=>o.name==="rodinha_frontal")){
    const y=chao+22,z=-111;
    caixa(0,y+13,z*.69,45,26,Math.abs(z)*.72,8,junta);
    disco(0,y+10,z,22,13,verde);bola(0,y,z,20,pneu);
  }
  // Reator decorativo segmentado.
  const reator=new T.Group();
  reator.position.set(0,-143,-94);reator.rotation.x=Math.atan(.18);
  const primeiro=grupo.children.length;
  disco(0,0,-4,22,9,junta,"z");
  colocar(new T.TorusGeometry(21,1.45,10,64),ouro,0,0,-9);
  for(let i=0;i<24;i++)colocar(new T.RingGeometry(14,17,5,1,i*Math.PI/12,.20),luz,0,0,-9).rotation.y=Math.PI;
  disco(0,0,-9,12,1,aco,"z");disco(0,0,-10,10,1,luz,"z");
  disco(0,0,-10.6,7,.5,brilho,"z");
  for(const m of grupo.children.slice(primeiro))reator.add(m);
  grupo.add(reator);
  const placa=document.createElement("canvas");placa.width=256;placa.height=64;
  const tinta=placa.getContext("2d");tinta.font="bold 54px sans-serif";tinta.fillStyle="#b78235";tinta.fillText("A D A M",8,53);
  const mapa=new T.CanvasTexture(placa);mapa.colorSpace=T.SRGBColorSpace;
  const marca=colocar(new T.PlaneGeometry(40,10),new T.MeshBasicMaterial({map:mapa,transparent:true}),-39,-112,-96);
  marca.rotation.set(.56,Math.PI+.28,0,"YXZ");
  const cv=document.createElement("canvas");cv.width=cv.height=128;
  const ctx=cv.getContext("2d"),g=ctx.createRadialGradient(64,64,0,64,64,64);
  g.addColorStop(0,"#010910ef");g.addColorStop(1,"#01091000");ctx.fillStyle=g;ctx.fillRect(0,0,128,128);
  const sombra=colocar(new T.PlaneGeometry(550,440),new T.MeshBasicMaterial({map:new T.CanvasTexture(cv),transparent:true,depthWrite:false}),0,chao+2,-38);
  sombra.rotation.x=-Math.PI/2;
  const recorte=new T.DirectionalLight(0xbbeaff,1.5);recorte.position.set(-350,200,350);grupo.add(recorte);
  const frente=new T.DirectionalLight(0xffedd5,.95);frente.position.set(220,150,-380);grupo.add(frente);
  // Isola materiais antes de variar a opacidade da cabeça e do corpo.
  const camadas=[];
  grupo.traverse(m=>{
    if(!m.isMesh||m===sombra)return;
    const rosto=m.parent===cabeca;
    const mat=m.material=m.material.clone();
    camadas.push({m,mat,rosto,visor:mat.map===textura,teste:mat.alphaTest});
  });
  grupo.userData.inspecionar=(casco,tronco)=>{
    for(const {m,mat,rosto,visor,teste} of camadas){
      const op=rosto?(visor?casco*casco:casco):tronco;
      m.visible=op>.002;
      if(!m.visible)continue;
      const translucido=op<1||m===marca;
      if(mat.transparent!==translucido){mat.transparent=translucido;mat.needsUpdate=true;}
      mat.opacity=op;mat.alphaTest=teste*op;mat.depthWrite=!translucido;
      m.renderOrder=rosto?(visor?32:31):0;
    }
    sombra.visible=tronco>0;sombra.material.opacity=tronco;
    recorte.intensity=1.5*casco;frente.intensity=.95*casco;
  };
  return grupo;
}
