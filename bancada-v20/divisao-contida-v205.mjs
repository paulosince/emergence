import {abertura204} from "./perfil-organico-v204.mjs";
import {aberturaLocal} from "./abertura-local.mjs?v=1";
const tau=2*Math.PI;
const s=(a,b,d)=>{const u=Math.max(0,Math.min(1,(d-a)/(b-a)));return u*u*(3-2*u);};
const mix=(a,b,t)=>a+(b-a)*t;
export const calibreNivel= (raioRaiz,nivel)=>raioRaiz*.41**nivel;
// The children divide the parent's actual cap, instead of cutting a lateral
// window and leaving the axial child as a thicker continuation.
export function repartirTampa({paths,sides,sinal,centro,raio,perfil204=false,raioIrmas,boca,firstCap,arco,normais,centroAtras,lerBoca}){
  if(!paths.length)return [];
  const step=sides/paths.length, span=(boca-centro[0])*sinal;
  const lanes=paths.map(path=>{const [,y,z]=lerBoca(path);return {path,a:(Math.atan2(z-centro[2],y-centro[1])+tau)%tau};}).sort((a,b)=>a.a-b.a);
  const fases=arco.map(p=>Math.atan2(p[2]-centro[2],p[1]-centro[1]));
  let start=0,best=Infinity;
  for(let j=0;j<sides;j++){
    const x=lanes.reduce((s,l,i)=>s+1-Math.cos(l.a-fases[j]-(i+.5)*step*tau/sides),0);
    if(x<best){start=j;best=x;}
  }
  const wrap=j=>(j%sides+sides)%sides;
  const dx=(centro[0]-centroAtras[0])*sinal;
  const vy=dx?Math.max(-.36,Math.min(.36,(centro[1]-centroAtras[1])/dx)):0;
  const vz=dx?Math.max(-.36,Math.min(.36,(centro[2]-centroAtras[2])/dx)):0;
  return lanes.map(({path},i)=>{
    const a=start+Math.round(i*step),b=start+Math.round((i+1)*step);
    const meio=fases[start]+((a+b)*.5-start)*tau/sides;
    const dy=Math.cos(meio),dz=Math.sin(meio),off=lanes.length>1?raio*.42:0;
    const root=[centro[0],centro[1]+off*dy,centro[2]+off*dz];
    const borda=[],nn=[],triangulos=[];
    for(let j=a;j<b;j++)triangulos.push(firstCap+3*wrap(j));
    for(let j=a;j<b+(lanes.length>1?1:0);j++){
      borda.push(arco[wrap(j)]);nn.push(normais[wrap(j)]);
    }
    if(lanes.length>1){
      for(let j=1;j<5;j++){const f=1-j/5;borda.push(centro.map((x,k)=>mix(x,arco[wrap(b)][k],f)));nn.push([0,-dy,-dz]);}
      borda.push(centro);nn.push([0,-dy,-dz]);
      for(let j=1;j<5;j++){const f=j/5;borda.push(centro.map((x,k)=>mix(x,arco[wrap(a)][k],f)));nn.push([0,-dy,-dz]);}
    }
    if(sinal<0){borda.reverse();nn.reverse();}
    const visual=(x,y,z)=>{
      const d=(x-centro[0])*sinal;
      if(d>=span)return [x,y,z];
      const p=Math.max(0,d),retorno=s(span*.51,span*.99,p);
      const ganho=lanes.length===1?0:aberturaLocal(p,Math.min(.48,span*.12),Math.min(1.85,span*.34)*.66,
        span*.55,span*.995);
      const avanco=span*.42*(1-Math.exp(-p/(span*.42))), r=off+(perfil204?abertura204(ganho,p/span):ganho);
      return [x,mix(centro[1]+vy*avanco+r*dy,y,retorno),mix(centro[2]+vz*avanco+r*dz,z,retorno)];
    };
    return {path,root,visual,face:[],triangulos,borda,normais:nn,raioFolha:raioIrmas,
      trechoFolha:span,raioTransicao:Math.min(1.05,span*.28)};
  });
}
