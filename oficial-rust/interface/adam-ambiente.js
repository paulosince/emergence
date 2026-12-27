import {vestir} from "./adam-design.js?v=15";
// Ambiente de observação na interface Rust. Não alimenta o motor nem altera replays.
const PM_POR_MM=1_000_000_000;
function mm(valor) {
  const n=Number(valor);
  if(!Number.isSafeInteger(n))throw Error("Coordenada fora da faixa exata de visualização");
  return n/PM_POR_MM;
}
// Rust: x frente, y esquerda, z cima. Three: x direita, y cima, z fundo.
function posicao(T, xyz) { return new T.Vector3(-mm(xyz[1]),mm(xyz[2]),-mm(xyz[0])); }

export async function criarAmbienteAdam(T,v) {
  const res=await fetch(new URL("./adam-casca.json",import.meta.url),{cache:"no-cache"});
  if(!res.ok)throw Error("Casca de Adam não disponível");
  const modelo=await res.json();
  if(modelo.schema!=="emergence.adam.casca.v1" || modelo.unidade!=="pm" ||
     !Array.isArray(modelo.partes)||modelo.partes.length!==31)throw Error("Casca de Adam incompatível");
  const {cena,camera,ctrl}=v;
  // A origem adapta o centro da cabeça ao atlas histórico, sem afirmar equivalência
  // anatômica ou que os dados do atlas tenham sido produzidos pelo motor Rust.
  const raiz=new T.Group(), corpo=new T.Group(), sala=new T.Group();
  raiz.name="ambiente-adam-referencia";corpo.name="adam-casca-rust";sala.name="sala-referencia";
  cena.add(raiz);raiz.add(corpo,sala);
  const origem=new T.Vector3(0,-195,0), chao=-345;
  const mats=[];
  function material(cor,opacidade=1,linhas=false){
    const m=linhas?new T.LineBasicMaterial({color:cor,transparent:true,opacity:0,depthWrite:false}):
      new T.MeshBasicMaterial({color:cor,transparent:true,opacity:0,depthWrite:false,side:T.DoubleSide});
    m.userData.opacidadeBase=opacidade;mats.push(m);return m;
  }
  const corpoMat=material(0xa6d1c5,.86,true),
    olhoMat=material(0xe8d385,.92,true), rodaMat=material(0x83b8a9,.86,true),
    suporteCorpoMat=material(0x83b8a9,.7,true), suporteMat=material(0xa1cbbb,.7), ambienteMat=material(0x7ea5aa,.30,true),
    janelaMat=material(0xa7dcc8,.65,true), pisoMat=material(0x1b454a,.20),
    caixaMat=material(0x9ab7a0,.85), altoMat=material(0xe9c969,.85),
    brinquedoA=material(0xe48a65,.85), brinquedoB=material(0x91cf8e,.85),
    brinquedoC=material(0xe7e8db,.85), brinquedoD=material(0xf0d875,.85),
    paredeMat=material(0x31525d,.13), portaMat=material(0x91ad9c,.55,true);
  function contorno(geo,mat){
    const linhas=new T.EdgesGeometry(geo,20);geo.dispose();
    return new T.LineSegments(linhas,mat);
  }
  // Perfis suaves: duas silhuetas ortogonais, sem a malha triangular interna.
  function perfil(tipo,raio,comprimento,mat){
    const pontos=[],metade=comprimento/2, passos=24;
    const linha=(a,b)=>{pontos.push(a,b);};
    const v=(x,y,plano)=>plano===0?new T.Vector3(x,y,0):new T.Vector3(0,y,x);
    for(let plano=0;plano<2;plano++){
      if(tipo==="capsula"){
        for(const sinal of [-1,1]){
          let anterior=null;
          for(let i=0;i<=passos;i++){
            const ang=Math.PI*i/passos, p=v(raio*Math.cos(ang),sinal*(metade+raio*Math.sin(ang)),plano);
            if(anterior)linha(anterior,p);anterior=p;
          }
        }
        for(const sinal of [-1,1])linha(v(sinal*raio,-metade,plano),v(sinal*raio,metade,plano));
      }else{
        for(const sinal of [-1,1])linha(v(sinal*raio,-metade,plano),v(sinal*raio,metade,plano));
      }
    }
    if(tipo==="cilindro")for(const y of [-metade,metade])for(let i=0;i<passos;i++){
      const a=2*Math.PI*i/passos,b=2*Math.PI*(i+1)/passos;
      linha(new T.Vector3(raio*Math.cos(a),y,raio*Math.sin(a)),new T.Vector3(raio*Math.cos(b),y,raio*Math.sin(b)));
    }
    return new T.LineSegments(new T.BufferGeometry().setFromPoints(pontos),mat);
  }
  function segmento(tipo,raio,comprimento,a,b,mat,pai){
    const d=b.clone().sub(a),mesh=perfil(tipo,raio,comprimento,mat);
    mesh.position.copy(a).add(b).multiplyScalar(.5);
    if(d.lengthSq()>0)mesh.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),d.normalize());
    pai.add(mesh);return mesh;
  }
  function parteMaterial(nome){
    if(nome.startsWith("olho"))return olhoMat;
    if(nome.startsWith("roda"))return rodaMat;
    if(nome.startsWith("suporte"))return suporteCorpoMat;
    return corpoMat;
  }
  for(const parte of modelo.partes){
    // Cabeça e pavilhões pertencem ao atlas original; não desenhar outra cabeça.
    if(parte.nome==="cabeca" || parte.nome.startsWith("orelha_"))continue;
    const f=parte.forma, local=posicao(T,parte.posicao_pm).add(origem), mat=parteMaterial(parte.nome);
    let mesh=null;
    if(f.tipo==="caixa"){
      const e=f.semi_eixos_pm, centro=posicao(T,f.centro_pm).add(local);
      mesh=contorno(new T.BoxGeometry(2*mm(e[1]),2*mm(e[2]),2*mm(e[0])),mat);
      mesh.position.copy(centro);corpo.add(mesh);
    }else if(f.tipo==="esfera"){
      mesh=contorno(new T.SphereGeometry(mm(f.raio_pm),16,10),mat);
      mesh.position.copy(posicao(T,f.centro_pm).add(local));corpo.add(mesh);
    }else if(f.tipo==="cilindro"||f.tipo==="capsula"){
      const a=posicao(T,f.inicio_pm).add(local),b=posicao(T,f.fim_pm).add(local);
      const comprimento=a.distanceTo(b),raio=mm(f.raio_pm);
      mesh=segmento(f.tipo,raio,comprimento,a,b,mat,corpo);
    }else if(f.tipo!=="marco")throw Error("Forma não reconhecida: "+f.tipo);
    if(mesh)mesh.name=parte.nome;
  }
  // Sala histórica de 3 × 2,5 × 2,5 m; orientação visual e disposição
  // das caixas são uma referência para navegação, não física do motor.
  const floor=new T.Mesh(new T.PlaneGeometry(3000,2500),pisoMat);
  floor.rotation.x=-Math.PI/2;floor.position.y=chao;sala.add(floor);
  // Superfícies leves de referência mantêm o interior visível.
  const paredeFundo=new T.Mesh(new T.PlaneGeometry(3000,2500),paredeMat);
  paredeFundo.position.set(0,chao+1250,-1250);sala.add(paredeFundo);
  const paredeLateral=new T.Mesh(new T.PlaneGeometry(2500,2500),paredeMat);
  paredeLateral.rotation.y=Math.PI/2;paredeLateral.position.set(-1500,chao+1250,0);sala.add(paredeLateral);
  // Porta de referência: 0,8 × 2 m, na parede lateral.
  const porta=new T.LineSegments(new T.EdgesGeometry(new T.BoxGeometry(1,2000,800)),portaMat);
  porta.position.set(-1498,chao+1000,400);sala.add(porta);
  const edges=new T.EdgesGeometry(new T.BoxGeometry(3000,2500,2500));
  const frame=new T.LineSegments(edges,ambienteMat);frame.position.y=chao+1250;sala.add(frame);
  const grid=new T.GridHelper(3000,15,0x6e9e8f,0x3e6b69);
  grid.position.y=chao+1;grid.scale.z=2500/3000;
  grid.material.transparent=true;grid.material.opacity=0;grid.material.depthWrite=false;
  grid.material.userData.opacidadeBase=.2;mats.push(grid.material);sala.add(grid);
  function retangulo(x,y,z,w,h,mat){
    const pts=[new T.Vector3(x-w/2,y-h/2,z),new T.Vector3(x+w/2,y-h/2,z),
      new T.Vector3(x+w/2,y+h/2,z),new T.Vector3(x-w/2,y+h/2,z),
      new T.Vector3(x-w/2,y-h/2,z)];
    sala.add(new T.Line(new T.BufferGeometry().setFromPoints(pts),mat));
  }
  // Janela 1,2 × 1,5 m e peitoril 20 cm na parede de referência.
  retangulo(0,chao+950,-1250,1200,1500,janelaMat);
  // Duas caixas em posições históricas do atlas (-600 e +1400 mm).
  // Seu tamanho, posição vertical e suportes são representação visual.
  function caixa(x) {
    const box=new T.Mesh(new T.BoxGeometry(90,160,80),caixaMat);
    box.position.set(x,0,0);sala.add(box);
    for(const dy of [-35,35]){
      const cone=new T.Mesh(new T.CircleGeometry(23,24),altoMat);
      cone.position.set(x,dy,40.5);sala.add(cone);
    }
    const h=0-chao-80;
    const stand=new T.Mesh(new T.CylinderGeometry(7,7,h,10),suporteMat);
    stand.position.set(x,chao+h/2,0);sala.add(stand);
  }
  caixa(-600);caixa(1400);
  // Objetos de referência; a disposição não é um estado registrado de experimento.
  for(const [x,z,material] of [[-520,300,brinquedoA],[340,620,brinquedoB]]){
    const o=new T.Mesh(new T.BoxGeometry(32,11.4,16),material);
    o.position.set(x,chao+5.7,z);sala.add(o);
  }
  for(const [x,z,r,material] of [[-360,-400,20,brinquedoC],[450,-300,15,brinquedoD]]){
    const o=new T.Mesh(new T.SphereGeometry(r,16,10),material);
    o.position.set(x,chao+r,z);sala.add(o);
  }
  const roupa=vestir(T,raiz,corpo,chao);
  let tecnico=false;
  function retrato(perfil=false){
    ctrl.target.set(0,-127,-48);
    const d=1.18*Math.max(440,440/camera.aspect)/(2*Math.tan(camera.fov*Math.PI/360));
    camera.position.copy(ctrl.target).add((perfil?new T.Vector3(1,0,0):new T.Vector3(.48,.105,-1)).normalize().multiplyScalar(Math.max(530,d)));
    ctrl.update();
  }
  const aviso=document.getElementById("ambiente-aviso");
  const centro=new T.Vector3(0,25,0);
  let robo=true,ambiente=true;
  let distancia=0,ativo=false,opacidade=0;
  function inspecionar(d,perfil=false){
    tecnico=false;
    const direcao=perfil?new T.Vector3(1,0,0):new T.Vector3(.58,.45,-1).normalize();
    ctrl.target.copy(centro);camera.position.copy(centro).addScaledVector(direcao,d);ctrl.update();
  }
  function atualizar(atlasAtivo){
    distancia=camera.position.distanceTo(ctrl.target);
    ativo=!!atlasAtivo;
    const fatorCorpo=ativo?T.MathUtils.smoothstep(distancia,140,500):0;
    const fatorSala=ativo?T.MathUtils.smoothstep(distancia,450,1700):0;
    const raio=camera.position.distanceTo(centro);
    opacidade=T.MathUtils.smoothstep(raio,145,475);
    const tronco=T.MathUtils.smoothstep(raio,105,295);
    roupa.visible=robo&&ativo&&!tecnico&&tronco>0;
    if(roupa.visible)roupa.userData.inspecionar(opacidade,tronco);
    corpo.visible=robo&&tecnico&&fatorCorpo>0;
    document.body.classList.toggle("vista-adam",ativo&&distancia>330);sala.visible=ambiente&&fatorSala>0;
    // Materiais podem ser compartilhados entre corpo e sala: cada categoria
    // recebe sua própria transição de opacidade.
    for(const m of [corpoMat,olhoMat,rodaMat,suporteCorpoMat])m.opacity=m.userData.opacidadeBase*fatorCorpo;
    for(const m of [ambienteMat,janelaMat,pisoMat,paredeMat,portaMat,caixaMat,altoMat,brinquedoA,brinquedoB,brinquedoC,brinquedoD,grid.material])
      m.opacity=m.userData.opacidadeBase*fatorSala;
    suporteMat.opacity=suporteMat.userData.opacidadeBase*Math.max(fatorCorpo,fatorSala);
    if(aviso)aviso.hidden=!(robo&&ativo&&distancia>330);
  }
  function enquadrar(){
    const k=Math.max(1,1.15/Math.max(.3,camera.aspect));
    const target=new T.Vector3(0,chao+1050,0);
    ctrl.target.copy(target);camera.position.copy(target).add(new T.Vector3(2450,2050,3300).multiplyScalar(k));
    ctrl.update();
  }
  atualizar(false);
  return {camadas(r,s){robo=r;ambiente=s;},ajustarCabeca:roupa.userData.ajustarCabeca,get tecnico(){return tecnico;},grupo:raiz,inspecionar,retrato,alternar(){tecnico=!tecnico;},atualizar,enquadrar,estado:()=>({
    opacidade,disponivel:true,ativo,distancia_mm:distancia,partes:modelo.partes.length,
    grupo_visivel:raiz.visible,design:roupa.visible,tecnico,corpo_visivel:corpo.visible||roupa.visible,sala_visivel:sala.visible,
    menor_ponto_dedos_mm:Math.min(...modelo.partes.filter(p=>p.nome.startsWith("dedo_")).map(p=>
      mm(p.posicao_pm[2])+Math.min(mm(p.forma.inicio_pm[2]),mm(p.forma.fim_pm[2]))-mm(p.forma.raio_pm)+origem.y-chao)),
    partes_desenhadas:corpo.children.map(p=>({nome:p.name,tipo:p.type})),
    cabeca:"atlas histórico",origem_casca:"Rust: AdamCasca",sala:"referência visual",caixas:"posições históricas"
  })};
}
