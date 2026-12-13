import {aberturaLocal} from "./abertura-local.mjs?v=1";
// Acabamento do observador V20.3: cada abertura toma faces distintas da pele
// do bulbo. A borda é compartilhada, não uma corneta desenhada por cima.
const mix=(a,b,t)=>a+(b-a)*t, tau=Math.PI*2;
const curva=t=>{t=Math.max(0,Math.min(1,t));return t*t*(3-2*t);};
export function pontoNoPlano(rows,x,sinal){
  const n=rows.findIndex(p=>(p[1]-x)*sinal>=0);
  if(n===0)return rows[0].slice(1);
  if(n<0)return rows.at(-1).slice(1);
  const a=rows[n-1],b=rows[n],t=(x-a[1])/(b[1]-a[1]);
  return [x,mix(a[2],b[2],t),mix(a[3],b[3],t)];
}
export function distribuirCornetas(feixe,paths){
  if(!paths.length)return [];
  const {sinal,bulbo,perfil,lados,malha}=feixe;
  const maisPerto=d=>perfil.reduce((a,p,i)=>Math.abs((p.x-bulbo)*sinal-d)<Math.abs((perfil[a].x-bulbo)*sinal-d)?i:a,0);
  const janela=feixe.janela??[-.79,-.41,-.60];
  const fase=feixe.anguloZero??0;
  const centro=perfil[maisPerto(janela[2])];
  const lanes=paths.map(path=>{
    const [,y,z]=pontoNoPlano(path.points,feixe.boca,sinal);
    return {path,ang:(Math.atan2(z-centro.z,y-centro.y)+tau)%tau};
  }).sort((a,b)=>a.ang-b.ang);
  const passo=lados/lanes.length;
  // Equal sectors have distinct footprints; rotating the set keeps the order
  // of the measured mouth instead of swapping the later paths over each other.
  let custo=Infinity,shift=0;
  for(let k=0;k<lados;k++){
    const erro=lanes.reduce((s,l,i)=>s+1-Math.cos(l.ang-fase-tau*(k+Math.round(i*passo))/lados),0);
    if(erro<custo){custo=erro;shift=k;}
  }
  const meia=Math.min(Math.max(2,Math.floor(lados/18)),Math.floor((Math.floor(passo)-1)/2));
  if(meia<1)throw Error('Sem espaço para bases distintas das cornetas');
  const pos=malha.geometry.attributes.position,normal=malha.geometry.attributes.normal;
  const val=(a,i)=>[a.getX(i),a.getY(i),a.getZ(i)];
  const v=(i,j)=>i*lados+(j%lados+lados)%lados;
  return lanes.map(({path},k)=>{
    const [a,b,c]=feixe.janelasLocais?.[k]??janela;
    const i0=maisPerto(a),i1=maisPerto(b),im=maisPerto(c);
    const j=shift+Math.round(k*passo), face=[];
    const border=[];
    for(let b=j-meia;b<j+meia;b++)border.push(v(i0,b));
    for(let a=i0;a<i1;a++)border.push(v(a,j+meia));
    for(let b=j+meia;b>j-meia;b--)border.push(v(i1,b));
    for(let a=i1;a>i0;a--)border.push(v(a,j-meia));
    if(sinal<0)border.reverse();
    for(let a=i0+1;a<=i1;a++)for(let b=j-meia;b<j+meia;b++)
      face.push(((a-1)*lados+(b%lados+lados)%lados)*6);
    const root=val(pos,v(im,j)),n=val(normal,v(im,j));
    const [,y,z]=pontoNoPlano(path.points,root[0],sinal);
    const delta=[root[1]-y,root[2]-z];
    const visual=(x,y,z)=>{
      const d=(x-root[0])*sinal;
      const restante=(feixe.boca-root[0])*sinal;
      const inicio=Math.min(.46,restante*.28),fim=Math.max(inicio+.005,restante*.94);
      const w=d<0?curva((d+2.8)/2.8):(1-curva((d-inicio)/(fim-inicio)));
      // Along any nested sleeve the side outlet turns away from the
      // parent's axis; its axial sibling can continue toward the mouth.
      const escala=Math.min(.38,restante*.15,Math.max(.035,perfil[im].r*.93));
      const fimVirada=Math.min(restante*.88,escala*7);
      const transversal=Math.hypot(n[1],n[2])||1;
      const abre=aberturaLocal(d,escala,escala*3.35,Math.min(escala*2.05,fimVirada*.46),fimVirada)/transversal;
      return [x,y+delta[0]*w+abre*n[1],z+delta[1]*w+abre*n[2]];
    };
    return {path,face,root,visual,raioTransicao:feixe.raioTransicao,borda:border.map(i=>val(pos,i)),normais:border.map(i=>val(normal,i))};
  });
}
// The first section is a division of the whole common skin, not three
// small holes drilled in an otherwise unused cap. Every triangle in the
// frontal cap belongs to exactly one visible outlet's footprint.
export const PROPORCAO_DIAMETRO_SUBFEIXE=.95;
export function patamarDoSubfeixe(d){
  return curva((d-.25)/.79)*(1-curva((d-1.79)/.99));
}
export function dividirFrenteDoBulbo(feixe,paths){
  if(!paths.length)return [];
  const {sinal,bulbo,perfil,lados,malha}=feixe;
  const ultimo=perfil.length-1;
  const prox=d=>perfil.reduce((a,p,i)=>Math.abs((p.x-bulbo)*sinal-d)<
    Math.abs((perfil[a].x-bulbo)*sinal-d)?i:a,0);
  const anel=prox(-1.94), centro=perfil[anel];
  const raioAntes=perfil[prox(-3.38)].r;
  const raioSubfeixe=raioAntes*PROPORCAO_DIAMETRO_SUBFEIXE;
  const lanes=paths.map(path=>{
    const [,y,z]=pontoNoPlano(path.points,feixe.boca,sinal);
    return {path,ang:(Math.atan2(z-centro.z,y-centro.y)+tau)%tau};
  }).sort((a,b)=>a.ang-b.ang);
  const passo=lados/lanes.length;
  let shift=0,custo=Infinity;
  for(let k=0;k<lados;k++){
    const e=lanes.reduce((s,l,i)=>s+1-Math.cos(l.ang-tau*(k+(i+.5)*passo)/lados),0);
    if(e<custo){custo=e;shift=k;}
  }
  const {position,normal}=malha.geometry.attributes;
  const val=(a,i)=>[a.getX(i),a.getY(i),a.getZ(i)];
  const wrap=j=>(j%lados+lados)%lados;
  const v=(i,j)=>i*lados+wrap(j);
  const polo=position.count-1, parFinal=(ultimo-1)*lados*6;
  return lanes.map(({path},k)=>{
    const j0=shift+Math.round(k*passo),j1=shift+Math.round((k+1)*passo);
    const triangulos=[],b=[];
    if(lanes.length===1){
      for(let j=j0;j<j1;j++)b.push(v(anel,j));
    }else{
      // Both neighbours use the very same meridian vertices; no overlap
      // or independently rounded edge is introduced at the seam.
      for(let j=j0;j<j1;j++)b.push(v(anel,j));
      for(let a=anel;a<ultimo;a++)b.push(v(a,j1));
      b.push(polo);
      for(let a=ultimo-1;a>anel;a--)b.push(v(a,j0));
    }
    if(sinal<0)b.reverse();
    for(let j=j0;j<j1;j++){
      for(let a=anel;a<ultimo-1;a++){
        const t=(a*lados+wrap(j))*6;triangulos.push(t,t+3);
      }
      triangulos.push(parFinal+wrap(j)*3);
    }
    const theta=(j0+j1)*.5*tau/lados;
    const dy=Math.cos(theta),dz=Math.sin(theta);
    const rBase=centro.r*Math.sqrt((j1-j0)/lados);
    const escala=lanes.length===1?0:.48;
    const root=[centro.x,centro.y+escala*centro.r*dy,centro.z+escala*centro.r*.93*dz];
    const [,y,z]=pontoNoPlano(path.points,root[0],sinal),delta=[root[1]-y,root[2]-z];
    const resto=(feixe.boca-root[0])*sinal;
    // A largura é individual. O afastamento dos centros, calculado
    // para o menor ângulo entre setores, abre espaço para todos.
    const menorPasso=Math.floor(passo)*tau/lados;
    const radial=lanes.length===1?0:1.085*raioSubfeixe/Math.sin(menorPasso/2);
    const alvoY=centro.y+radial*dy,alvoZ=centro.z+radial*dz;
    const visual=(x,y,z)=>{
      const d=(x-root[0])*sinal;
      const w=d<0?curva((d+2.8)/2.8):1-curva((d-.46)/Math.max(.01,resto-.50));
      const aberto=curva((d-.03)/.98)*(1-curva((d-2.69)/.86));
      return [x,mix(y+delta[0]*w,alvoY,aberto),mix(z+delta[1]*w,alvoZ,aberto)];
    };
    return {path,triangulos,frente:true,anel,setor:[j0,j1],rBase,raioAntes,raioSubfeixe,root,visual,
      borda:b.map(i=>val(position,i)),normais:b.map(i=>val(normal,i))};
  });
}
export function recortarPele(T,feixe,portas){
  const geo=feixe.malha.geometry, original=feixe.indicesInteiros;
  let ultimo=null;
  const cache=new Map();
  return ativas=>{
    const chave=ativas.map(on=>on?1:0).join('');
    if(chave===ultimo)return;
    ultimo=chave;
    if(!ativas.some(Boolean)){geo.setIndex(original);return;}
    let idx=cache.get(chave);
    if(!idx){
      const omitir=new Set(portas.flatMap((p,i)=>ativas[i]?(p.triangulos??p.face.flatMap(j=>[j,j+3])):[]));
      const novo=[];
      for(let i=0;i<original.count;i+=3)
        if(!omitir.has(i))novo.push(original.array[i],original.array[i+1],original.array[i+2]);
      idx=new T.Uint16BufferAttribute(novo,1);
      cache.set(chave,idx);
    }
    geo.setIndex(idx);
  };
}
