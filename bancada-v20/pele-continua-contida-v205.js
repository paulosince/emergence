import {abertura204} from "./perfil-organico-v204.mjs";
import {aberturaLocal} from "./abertura-local.mjs?v=1";
// Somente observador do piloto. Um corte curto e contínuo substitui o
// empilhamento de cascas no bulbo. Nenhuma coordenada física é regravada.
import {materialFeixe,suave} from "./feixe-organico.js?v=v204";
import {pontoNoPlano} from "./cornetas-feixe.js?v=5";
const TAU=Math.PI*2, N=48, mist=(a,b,t)=>a+(b-a)*t;
export function perfilEmX(feixe,x){
  const {perfil,sinal}=feixe;
  let lo=0,hi=perfil.length-1;
  while(hi-lo>1){
    const m=(lo+hi)>>>1;
    if(sinal*(x-perfil[m].x)>=0)lo=m;else hi=m;
  }
  const a=perfil[lo],b=perfil[hi];
  const t=Math.max(0,Math.min(1,(x-a.x)/(b.x-a.x)));
  return {x,y:mist(a.y,b.y,t),z:mist(a.z,b.z,t),r:mist(a.r,b.r,t)};
}
export function dimensoesEntrada(feixe){
  const {boca,entrada,sinal}=feixe;
  const alcance=(boca-entrada)*sinal;
  // O primeiro leque começa perto da cóclea, não no último trecho junto
  // ao núcleo. Restam as trilhas gravadas e o relógio para a boca real.
  const corte=entrada+sinal*alcance*.35;
  const raio=perfilEmX(feixe,corte-sinal*Math.min(2.55,alcance*.12)).r;
  return {entrada,corte,raio,boca,sinal};
}
export function instalarPeleContinua(T,antigo,profundidade,pathsRegistrados,raioPrimario,perfil204=false){
  const {entrada:entradaOriginal,corte,raio,boca,sinal}=dimensoesEntrada(antigo);
  const primeiro=Math.min(...pathsRegistrados.map(p=>p.points[0][1]*sinal));
  const entrada=Math.min(entradaOriginal*sinal,Math.max(primeiro,entradaOriginal*sinal-2.15))*sinal;
  const dRaiz=(entradaOriginal-entrada)*sinal;
  const miolo=pathsRegistrados.map(p=>pontoNoPlano(p.points,entrada,sinal));
  const raiz=[0,1,2].map(k=>miolo.reduce((v,p)=>v+p[k],0)/miolo.length);
  const pos=[],alpha=[],tri=[],perfil=[];
  const n=92,span=(corte-entrada)*sinal;
  const fiso=x=>{
    const c=perfilEmX(antigo,x),d=(corte-x)*sinal;
    const t=(x-entrada)*sinal/span;
    if(dRaiz>0&&(x-entradaOriginal)*sinal<0){
      const f=suave(0,dRaiz,(x-entrada)*sinal);
      c.y=mist(raiz[1],c.y,f);c.z=mist(raiz[2],c.z,f);
    }
    // Circular and gently flared, no ripples, lobes, or sudden rim.
    const espera=(dRaiz>0?.47:.73)+(dRaiz>0?.53:.27)*suave(0,.38,t);
    const largo=1+.29*(1-suave(.15,Math.min(2.65,span*.70),d));
    return {...c,r:raio*espera*largo*(perfil204?1+.08*suave(.71,1,t):1)};
  };
  // The thin end is part of this same indexed surface, not a second tube
  // overlaid with a complementary opacity that can leave an apparent gap.
  const guias=antigo.guias??[];
  const origens=guias.map(g=>g.points[0]);
  const temJuncao=origens.length>0;
  const inicio=fiso(entrada),prox=fiso(entrada+sinal*.04);
  const media=k=>origens.reduce((a,p)=>a+p[k],0)/origens.length;
  const origem=temJuncao?[...(antigo.centroCoclear??[media(0),media(1),media(2)])]:[entrada,inicio.y,inicio.z];
  const passos=temJuncao?28:0;
  const comprimento=temJuncao?Math.max(.15,(entrada-origem[0])*sinal):0;
  if(temJuncao)origem[0]=entrada-comprimento*sinal;
  function anel(i,x,c,aAlpha){
    for(let j=0;j<N;j++){
      const a=j*TAU/N;
      pos.push(x,c.y+c.r*Math.cos(a),c.z+c.r*.93*Math.sin(a));
      alpha.push(aAlpha);
      if(i>0){
        const p=(i-1)*N+j,q=(i-1)*N+(j+1)%N;
        if(sinal>0)tri.push(p,q,p+N,q,q+N,p+N);
        else tri.push(p,p+N,q,q,p+N,q+N);
      }
    }
  }
  for(let i=0;i<passos;i++){
    const t=i/passos,x=mist(origem[0],entrada,t);
    // Hermite centerline joins the sleeve with its original tangent.
    const h=t*t*(3-2*t),k=t*t*(t-1)*comprimento/.04;
    anel(i,x,{y:mist(origem[1],inicio.y,h)+(prox.y-inicio.y)*k,
      z:mist(origem[2],inicio.z,h)+(prox.z-inicio.z)*k,
      r:mist(Math.max(.045,inicio.r*.30),inicio.r,h)},.92);
  }
  for(let i=0;i<=n;i++){
    const x=mist(entrada,corte,i/n),c=fiso(x);
    perfil.push({...c,f:i/n});
    anel(i+passos,x,c,temJuncao?.92:.92*suave(0,.055,i/n));
  }
  const centro=fiso(corte),polo=pos.length/3,base=(n+passos)*N,inicioTampa=tri.length;
  pos.push(corte,centro.y,centro.z);alpha.push(.92);
  for(let j=0;j<N;j++){
    const a=base+j,b=base+(j+1)%N;
    if(sinal>0)tri.push(a,b,polo);else tri.push(a,polo,b);
  }
  const g=new T.BufferGeometry();g.setAttribute("position",new T.Float32BufferAttribute(pos,3));
  g.setAttribute("aAlpha",new T.Float32BufferAttribute(alpha,1));
  // The temporary disk must not bend the normals of the incoming shell.
  g.setIndex(tri.slice(0,inicioTampa));g.computeVertexNormals();g.setIndex(tri);
  const mat=materialFeixe(T,{brilho204:perfil204?.035:0}),m=new T.Mesh(g,mat);m.name="Pele contínua · saída precoce";
  let juncao=null;
  if(temJuncao){
    const minAlpha=Math.min(...alpha.slice(0,(passos+2)*N));
    const k=(passos-1)*N,kMax=(passos+1)*N;
    const triangles=tri.filter((_,i)=>i%3===0&&Math.min(tri[i],tri[i+1],tri[i+2])>=k&&Math.max(tri[i],tri[i+1],tri[i+2])>=passos*N&&Math.max(tri[i],tri[i+1],tri[i+2])<kMax).length;
    juncao={comprimento,minAlpha,triangles,lados:N,desvio:antigo.centroCoclear?Math.hypot(...origem.map((v,k)=>v-antigo.centroCoclear[k])):null};
  }
  const pai=antigo.malha.parent;
  pai.add(m);const mask=profundidade(m,m);
  const lease={};antigo.malha.userData.peleContinua=lease;antigo.malha.visible=false;

  function portas(paths){
    if(!paths.length)return [];
    const w=N/paths.length;
    const dirs=paths.map(path=>{
      const [,y,z]=pontoNoPlano(path.points,boca,sinal);
      const distal=perfilEmX(antigo,boca);
      return {path,a:(Math.atan2(z-distal.z,y-distal.y)+TAU)%TAU};
    }).sort((a,b)=>a.a-b.a);
    let start=0,erro=Infinity;
    for(let j=0;j<N;j++){
      const cost=dirs.reduce((s,p,i)=>s+1-Math.cos(p.a-(j+(i+.5)*w)*TAU/N),0);
      if(cost<erro){start=j;erro=cost;}
    }
    const idx=j=>(j%N+N)%N;
    const val=(attr,i)=>[attr.getX(i),attr.getY(i),attr.getZ(i)];
    const pos=g.attributes.position,nor=g.attributes.normal;
    return dirs.map(({path},i)=>{
      const j0=start+Math.round(i*w),j1=start+Math.round((i+1)*w);
      const a=(j0+j1)*TAU/(2*N),dy=Math.cos(a),dz=Math.sin(a);
      const root=[corte,centro.y+centro.r*.49*dy,centro.z+centro.r*.49*.93*dz];
      const contorno=[],normais=[],triangulos=[];
      function arco(j){
        contorno.push(val(pos,base+idx(j)));
        // At the cut only the cylindrical surface continues; do not
        // inherit the almost axial normals of the temporary closing disk.
        normais.push(val(nor,base+idx(j)));
      }
      function raioBorda(j,deVolta){
        const p=val(pos,base+idx(j)),phi=j*TAU/N,passos=5;
        for(let k=1;k<passos;k++){
          const f=deVolta?k/passos:1-k/passos;
          contorno.push([corte,mist(centro.y,p[1],f),mist(centro.z,p[2],f)]);
          normais.push([0,(deVolta?1:-1)*Math.sin(phi),(deVolta?-1:1)*Math.cos(phi)]);
        }
      }
      if(dirs.length===1){
        for(let j=j0;j<j1;j++)arco(j);
        root[1]=centro.y;root[2]=centro.z;
      }else{
        for(let j=j0;j<=j1;j++)arco(j);
        raioBorda(j1,false);
        contorno.push([corte,centro.y,centro.z]);normais.push([0,-dy,-dz]);
        raioBorda(j0,true);
      }
      if(sinal<0){contorno.reverse();normais.reverse();}
      for(let j=j0;j<j1;j++)triangulos.push(inicioTampa+idx(j)*3);
      const raioSubfeixe=raioPrimario??.84*raio;
      const radial=dirs.length===1?0:1.29*raioSubfeixe/Math.sin(Math.floor(w)*Math.PI/N);
      // Externamente o grupo conserva o calibre, se afasta e segue uma
      // curva longa. A única volta às trilhas originais é no trecho fino.
      const eixo=x=>{
        const d=(x-corte)*sinal,c=perfilEmX(antigo,x);
        // Antecipar a inclinação, sem degrau no início da corneta
        // nem aumentar o afastamento no fim do trecho.
        const u=Math.max(0,Math.min(1,d/Math.max(3.1,raio*4.2)));
        const curva=u+.90*u*(1-u)**2;
        const abertura=suave(0,1,curva);
        // Os três ramos continuam abrindo em direções distintas depois
        // da primeira forquilha, em vez de se alinharem em tubos paralelos.
        const leque=radial*(1+(.46+.065*i)*suave(.35,Math.max(3.5,(boca-corte)*sinal*.48),d));
        // A corneta nasce na mesma seção e vira para fora logo depois.
        // A derivada no encaixe é zero; a inclinação aparece ao sair dele.
        const span=(boca-corte)*sinal;
        const viradaBruta=dirs.length===1?0:aberturaLocal(d,1/1.42,Math.min(3.85,span*.32)*.55,Math.min(3.1,span*.24),span*.83);
        const virada=perfil204?abertura204(viradaBruta,d/span):viradaBruta;
        const osc=.08*raio*Math.sin(d*.61+i)*suave(1.3,3.8,d);
        return [x,c.y+mist(root[1]-centro.y,leque*dy+osc*dz,abertura)+virada*dy,
          c.z+mist(root[2]-centro.z,leque*dz-osc*dy,abertura)+virada*dz];
      };
      const visual=(x,y,z)=>eixo(x);
      return {path,root,visual,eixo,face:[],triangulos,borda:contorno,normais,
        precoce:true,raioSubfeixe,raioAntes:raio,ordinal:i};
    });
  }

  function pontoIncidencia(x,y,z){
    const d=(x-entrada)*sinal;
    if(d<.06)return null; // the shell fades in there; no dots across a gap
    const c=fiso(x);
    const l=Math.hypot(y-c.y,z-c.z);
    const f=l?Math.min(1,c.r*.24/l):0;
    return [x,c.y+(y-c.y)*f,c.z+(z-c.z)*f];
  }
  return {f:{...antigo,malha:m,indicesInteiros:g.index,perfil,lados:N,bulbo:corte},portas,pontoIncidencia,juncao,
    soltar(){
      m.removeFromParent();mask.material.dispose();mat.dispose();g.dispose();
      if(antigo.malha.userData.peleContinua===lease){
        delete antigo.malha.userData.peleContinua;antigo.malha.visible=true;
      }
    }};
}
