import {RoundedBoxGeometry} from "three/addons/geometries/RoundedBoxGeometry.js";

// Carenagem de apresentação em mm. Os contornos derivados do core são a referência.
export function vestir(T,raiz,corpo,chao){
  const grupo=new T.Group();raiz.add(grupo);
  const acabamento=(color,metalness=.15,roughness=.36)=>new T.MeshStandardMaterial({color,metalness,roughness});
  const porcelana=acabamento(0xe0eee8),verde=acabamento(0x168780,.32),junta=acabamento(0x203949,.48),
    pneu=acabamento(0x101d2a,.08,.72),vidro=acabamento(0x071625,.38,.18),ouro=acabamento(0xffbd46,.42),
    luz=new T.MeshBasicMaterial({color:0x70ffe0}),brilho=new T.MeshBasicMaterial({color:0xf4ffff});
  function colocar(geo,mat,x,y,z){
    const m=new T.Mesh(geo,mat);m.position.set(x,y,z);grupo.add(m);return m;
  }
  function curva(perfil,mat,escala=1){
    const pontos=new T.SplineCurve(perfil.map(p=>new T.Vector2(...p))).getPoints(64);
    const m=colocar(new T.LatheGeometry(pontos,64),mat,0,0,0);m.scale.z=escala;return m;
  }
  function caixa(x,y,z,w,h,d,r,mat){return colocar(new RoundedBoxGeometry(w,h,d,4,r),mat,x,y,z)}
  function disco(x,y,z,r,h,mat,eixo){
    const m=colocar(new T.CylinderGeometry(r,r,h,48),mat,x,y,z);
    if(eixo==="x")m.rotation.z=Math.PI/2;
    if(eixo==="z")m.rotation.x=Math.PI/2;
    return m;
  }
  function bola(x,y,z,r,mat){return colocar(new T.SphereGeometry(r,32,20),mat,x,y,z)}
  // Casco com cintura, colar e duas placas separadas pelo friso.
  curva([[0,-313],[63,-310],[86,-286],[94,-251],[82,-217],[74,-189],[80,-159],[0,-149]],junta,.92);
  curva([[0,-294],[64,-293],[84,-271],[89,-249],[87,-241],[0,-240]],verde,.95);
  curva([[0,-215],[73,-214],[89,-196],[106,-148],[110,-119],[95,-92],[56,-76],[0,-74]],porcelana,.93);
  curva([[78,-210],[84,-205],[87,-200]],ouro,.94);
  disco(0,-72,0,38,12,verde);disco(0,-48,0,18,42,junta);
  for(const y of [-60,-52,-44,-36])disco(0,y,0,19,3,ouro);
  // Cúpula com o perfil do atlas histórico e base em -23 mm.
  const dome=new T.SphereGeometry(1,64,40,0,2*Math.PI,0,Math.acos(-42/64));
  dome.scale(56,64,65);colocar(dome,porcelana,0,19,-2);
  disco(0,-22,-2,42,5,verde).scale.z=1.16;
  caixa(0,20,-51,101,61,41,20,junta);
  caixa(0,20,-55,97,56,39,19,vidro);
  disco(0,-270,-35,29,282,junta,"x");
  for(const s of [-1,1]){
    disco(s*54,9,0,15,8,verde,"x");
    disco(s*59,9,0,10,3,ouro,"x");
    disco(s*115,-270,-35,42,34,verde,"x");
    const olho=corpo.getObjectByName(s<0?"olho_esquerdo":"olho_direito").position;
    caixa(olho.x,olho.y,-75,13,24,5,2.5,luz);
    caixa(olho.x+2,olho.y+6,-78,5,6,1,0.5,brilho);
    const roda=corpo.getObjectByName(s<0?"roda_esquerda":"roda_direita").position;
    const {x,y,z}=roda;
    disco(x,y,z,75,43,pneu,"x");
    for(const d of [-19,19]){
      const aro=colocar(new T.TorusGeometry(68,6.8,12,64),pneu,x+d,y,z);aro.rotation.y=Math.PI/2;
    }
    for(const [d,r,mat] of [[22,60,junta],[24,52,porcelana],[26,35,verde],[28,22,junta],[30,11,ouro]])
      disco(x+s*d,y,z,r,4,mat,"x");
    for(let i=0;i<6;i++)disco(x+s*27,y+43*Math.cos(i*Math.PI/3),z+43*Math.sin(i*Math.PI/3),3,3,junta,"x");
    const lado=s<0?"esquerdo":"direito";
    const a=corpo.getObjectByName("braco_"+lado).position,b=corpo.getObjectByName("antebraco_"+lado).position;
    const h=corpo.getObjectByName(s<0?"mao_esquerda":"mao_direita").position;
    const l=colocar(new T.CapsuleGeometry(19,117,8,24),junta,s*103,a.y+60,-62);
    l.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),new T.Vector3(s*55,0,-55).normalize());
    bola(a.x,a.y+60,a.z,29,verde);
    disco(a.x+s*24,a.y+60,a.z,16,7,ouro,"x");
    colocar(new T.CapsuleGeometry(19,71,8,24),porcelana,a.x,a.y,a.z);
    bola(b.x,b.y,a.z,21,junta);
    disco(b.x+s*18,b.y,a.z,10,6,verde,"x");
    const manga=colocar(new T.CapsuleGeometry(20,70,8,24),porcelana,b.x,b.y,b.z);manga.rotation.x=Math.PI/2;
    disco(b.x,b.y,b.z-39,20,9,verde,"z");
    bola(h.x,b.y,h.z,17,junta);
    caixa(h.x,h.y,h.z,43,49,22,9,verde);
  }
  for(const p of corpo.children){
    const {x,y,z}=p.position;
    if(p.name.startsWith("dedo_")){
      const m=colocar(new T.CapsuleGeometry(4,11,5,12),p.name.endsWith("dist")?porcelana:junta,x,y,z);
      m.quaternion.copy(p.quaternion);
    }
    if(p.name.startsWith("rodinha"))bola(x,y,z,20,pneu);
    if(p.name.startsWith("suporte"))colocar(new T.CapsuleGeometry(7,37,5,12),junta,x,y,z).quaternion.copy(p.quaternion);
  }
  // Medalhão frontal.
  disco(0,-134,-101,24,7,junta,"z");disco(0,-134,-105,18,3,verde,"z");
  colocar(new T.TorusGeometry(11,1.8,8,36),luz,0,-134,-108);
  disco(0,-134,-108,4,2,ouro,"z");
  const cv=document.createElement("canvas");cv.width=cv.height=128;
  const ctx=cv.getContext("2d"),g=ctx.createRadialGradient(64,64,0,64,64,64);
  g.addColorStop(0,"#010910ef");g.addColorStop(1,"#01091000");ctx.fillStyle=g;ctx.fillRect(0,0,128,128);
  const sombra=colocar(new T.PlaneGeometry(550,440),new T.MeshBasicMaterial({map:new T.CanvasTexture(cv),transparent:true,depthWrite:false}),0,chao+2,-38);
  sombra.rotation.x=-Math.PI/2;
  const recorte=new T.DirectionalLight(0x85eaff,2.3);recorte.position.set(-350,200,350);grupo.add(recorte);
  return grupo;
}
