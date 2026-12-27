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
  const secoes=[[-320,1,1,0],[-314,78,74,0],[-303,91,88,.09],[-281,95,96,.13],
    [-238,99,99,.22],[-197,105,101,.35],[-168,114,103,.55],[-147,121,104,.86],
    [-132,124,102,1.28],[-120,124,98,1.7],[-104,119,88,2.1],[-90,103,71,2.6],
    [-77,74,52,Math.PI],[-68,35,32,Math.PI],[-68,0,0,Math.PI]];
  function casco(painel,mat){
    const coords=[],indices=[],n=80;
    for(let i=0;i<secoes.length;i++){
      const [y,w,d,lim]=secoes[i];
      for(let j=0;j<=n;j++){
        const t=(2*j/n-1)*(painel?lim:Math.PI),r=painel?1.018:1;
        coords.push(r*w*Math.sin(t),y,-r*d*Math.cos(t));
        const a=i*(n+1)+j;
        if(i&&j)indices.push(a-n-2,a-1,a,a-n-2,a,a-n-1);
      }
    }
    const geo=new T.BufferGeometry();
    geo.setAttribute("position",new T.Float32BufferAttribute(coords,3));
    geo.setIndex(indices);geo.computeVertexNormals();colocar(geo,mat,0,0,0);
  }
  casco(false,verde);casco(true,porcelana);
  caixa(0,-296,0,183,44,168,20,junta);
  disco(0,-67,0,30,7,junta);
  bola(0,-48,0,25,pneu).scale.y=1.26;
  // Cúpula de apresentação ampliada para o retrato.
  const inicioCabeca=grupo.children.length;
  bola(0,22,0,65,porcelana).scale.set(1.16,.91,1);
  caixa(0,20,-50,126,73,46,22,junta);
  caixa(0,20,-53,122,69,45,21,vidro);
  const iris=acabamento(0x125580,.32,.16),aco=acabamento(0xb7b9b5,.52);
  function ligar(a,b,r,mat){
    const vetor=b.clone().sub(a),meio=a.clone().lerp(b,.5);
    const m=colocar(new T.CylinderGeometry(r,r,vetor.length(),24),mat,...meio.toArray());
    m.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),vetor.normalize());return m;
  }
  const V=(...args)=>new T.Vector3(...args);
  const cabeca=new T.Group();grupo.add(cabeca);
  for(const m of grupo.children.slice(inicioCabeca,-1))cabeca.add(m);
  cabeca.scale.setScalar(1.11);cabeca.position.y=1;
  disco(0,-270,-35,28,286,junta,"x");
  for(const s of [-1,1]){
    const inicio=grupo.children.length;
    const x=28*s;
    for(const [z,r,m] of [[-76,15,verde],[-78,13,junta],[-80,11,iris],[-82,7,vidro]])
      disco(x,13,z,r,2.3,m,"z");
    bola(x+3,18,-84,1.6,brilho);bola(x-4,10,-84,.8,luz);
    const arco=new T.QuadraticBezierCurve3(V(x-12,35,-76),V(x,42,-76),V(x+12,35,-76));
    colocar(new T.TubeGeometry(arco,20,2,8,false),luz,0,0,0);
    for(const t of [0,1])bola(...arco.getPoint(t).toArray(),2,luz);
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
  for(const p of corpo.children.filter(o=>o.name.startsWith("rodinha"))){
    const {y,z}=p.position;
    caixa(0,y+13,z*.69,45,26,Math.abs(z)*.72,8,junta);
    disco(0,y+10,z,22,13,verde);bola(0,y,z,20,pneu);
  }
  // Reator decorativo segmentado.
  disco(0,-139,-103,23,9,ouro,"z");disco(0,-139,-108,21,3,junta,"z");
  for(let i=0;i<24;i++)colocar(new T.RingGeometry(14,17,5,1,i*Math.PI/12,.20),luz,0,-139,-110).rotation.y=Math.PI;
  disco(0,-139,-110,12,2,aco,"z");disco(0,-139,-112,10,2,luz,"z");
  bola(0,-139,-113,8,brilho).scale.z=.26;
  const placa=document.createElement("canvas");placa.width=256;placa.height=64;
  const tinta=placa.getContext("2d");tinta.font="bold 54px sans-serif";tinta.fillStyle="#b78235";tinta.fillText("A D A M",8,53);
  const mapa=new T.CanvasTexture(placa);mapa.colorSpace=T.SRGBColorSpace;
  const marca=colocar(new T.PlaneGeometry(40,10),new T.MeshBasicMaterial({map:mapa,transparent:true}),-39,-112,-92);
  marca.rotation.set(.56,Math.PI+.28,0,"YXZ");
  const cv=document.createElement("canvas");cv.width=cv.height=128;
  const ctx=cv.getContext("2d"),g=ctx.createRadialGradient(64,64,0,64,64,64);
  g.addColorStop(0,"#010910ef");g.addColorStop(1,"#01091000");ctx.fillStyle=g;ctx.fillRect(0,0,128,128);
  const sombra=colocar(new T.PlaneGeometry(550,440),new T.MeshBasicMaterial({map:new T.CanvasTexture(cv),transparent:true,depthWrite:false}),0,chao+2,-38);
  sombra.rotation.x=-Math.PI/2;
  const recorte=new T.DirectionalLight(0xbbeaff,1.5);recorte.position.set(-350,200,350);grupo.add(recorte);
  const frente=new T.DirectionalLight(0xffedd5,.95);frente.position.set(220,150,-380);grupo.add(frente);
  return grupo;
}
