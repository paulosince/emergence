// Agrupamento estritamente visual das Cpros já ocupadas no replay.
// Nenhum subfeixe acrescenta uma Upro, uma incidência ou um instante simulado.
import {distribuirCornetas,dividirFrenteDoBulbo,patamarDoSubfeixe,pontoNoPlano,recortarPele} from "./cornetas-feixe.js?v=4";
import {materialFeixe,suave} from "./feixe-organico.js?v=proporcao-bulbo1";

const tau=2*Math.PI;
const mix=(a,b,t)=>a+(b-a)*t;
const avg=points=>[0,1,2].map(k=>points.reduce((s,p)=>s+p[k],0)/points.length);
const smooth=t=>suave(0,1,t);
export const SAIDAS_MAXIMAS=4;
export function planoAbertura(n,raiz){
  if(n<=SAIDAS_MAXIMAS)return {n,cap:1};
  if(raiz&&n<=8)return {n:Math.ceil(n/2),cap:2};
  const cap=SAIDAS_MAXIMAS**(Math.ceil(Math.log(n)/Math.log(SAIDAS_MAXIMAS))-1);
  return {n:Math.ceil(n/cap),cap};
}
export function agruparSaidas(paths,feixe,n,cap=Math.ceil(paths.length/n)){
  if(!paths.length)return [];
  const c=feixe.perfil.at(-1), x=feixe.boca;
  const angular=paths.map(p=>{
    const q=pontoNoPlano(p.points,x,feixe.sinal);
    return {p,q,ang:Math.atan2(q[2]-c.z,q[1]-c.y)};
  }).sort((a,b)=>a.ang-b.ang);
  const N=paths.length,k=Math.min(N,n,SAIDAS_MAXIMAS);
  if(k*cap<N)throw Error("Capacidade insuficiente para o agrupamento visual");
  let best=Infinity,groups=null;
  // Partição circular: tamanhos podem variar. Só a capacidade dos
  // subfeixes limita quantas Cpros entram; não há ocupação mínima fictícia.
  const periodic=[...angular,...angular];
  for(let j=0;j<N;j+=Math.max(1,Math.floor(N/64))){
    const order=periodic.slice(j,j+N),sy=[0],sz=[0],sq=[0];
    for(const {q:[,y,z]} of order){
      sy.push(sy.at(-1)+y);sz.push(sz.at(-1)+z);sq.push(sq.at(-1)+y*y+z*z);
    }
    let prev=[[0,[]]];
    for(let g=1;g<=k;g++){
      const curr=[];
      for(let end=Math.max(g,N-(k-g)*cap);end<=Math.min(g*cap,N-k+g);end++)
        for(let start=Math.max(g-1,end-cap);start<end;start++){
          if(!prev[start])continue;
          const len=end-start,sumY=sy[end]-sy[start],sumZ=sz[end]-sz[start];
          const cost=prev[start][0]+sq[end]-sq[start]-(sumY*sumY+sumZ*sumZ)/len;
          if(!curr[end]||cost<curr[end][0])curr[end]=[cost,[...prev[start][1],end]];
        }
      prev=curr;
    }
    if(prev[N]?.[0]<best){
      best=prev[N][0];
      groups=prev[N][1].map((end,i,ends)=>order.slice(ends[i-1]??0,end).map(o=>o.p));
    }
  }
  if(!groups)throw Error("Não foi possível posicionar os grupos em setores distintos");
  return groups;
}

function proxy(paths,feixe){
  const {sinal,bulbo,boca}=feixe;
  const a=bulbo-sinal*3.5,b=boca+sinal*.25;
  const w=Array.from({length:96},(_,i)=>{
    const x=mix(a,b,i/95);
    return [i,x,...avg(paths.map(p=>pontoNoPlano(p.points,x,sinal))).slice(1)];
  });
  return {points:w};
}

function skin(T,node,feixe,port,depth){
  const sg=feixe.sinal, a=port.root[0];
  const absolute=feixe.boca;
  const reste=(absolute-a)*sg;
  // Deliberately unequal junctions. All hierarchy ends before the measured mouth.
  const stagger=[.42,.65,.81][node.ordinal%3];
  const cap=a+sg*(depth===0 ? Math.min(reste-.20,(port.frente?2.29:.77)+1.42*stagger) : reste*.77);
  const extent=(cap-a)*sg;
  const profile=[], verts=[], alpha=[], ix=[];
  const borda=sg>0 ? port.borda : [...port.borda].reverse();
  const rootNormals=sg>0 ? port.normais : [...port.normais].reverse();
  const sides=borda.length, slices=Math.max(39,Math.ceil(extent/.028));
  const phase=Math.atan2(borda[0][2]-port.root[2],borda[0][1]-port.root[1]);
  const point=x=>{
    const p=pontoNoPlano(node.guia.points,x,sg);
    return port.visual(...p);
  };
  const scale=Math.min(1,extent/.53), throat=Math.min(.155,.092+.019*Math.sqrt(node.paths.length))*scale;

  const tangent=new T.Vector3(),axisY=new T.Vector3(),axisZ=new T.Vector3();
  for(let i=0;i<=slices;i++){
    const f=i/slices, x=mix(a,cap,f), p=point(x);
    // O ramo axial continua pela última circunferência. A última seção
    // não vai além dos filhos: sua tampa é substituída pelo filho terminal.
    const rRegular=throat*(1-(1-f)**4*.20)*(1-.46*smooth((f-.71)/.29));
    const largo=port.frente?patamarDoSubfeixe((x-a)*sg):0;
    const r=port.frente?mix(rRegular,port.raioSubfeixe,largo):rRegular;
    const rz=r*(1-.07*largo);
    profile.push({x,y:p[1],z:p[2],f,r});
    // O corte circula perpendicular ao rumo do subfeixe. Assim ele
    // continua grosso ao sair de lado, sem virar um disco no contorno.
    if(port.frente){
      const antes=point(Math.max(Math.min(a,cap),x-.019));
      const depois=point(Math.min(Math.max(a,cap),x+.019));
      tangent.set(...depois.map((v,k)=>v-antes[k])).normalize();
      axisY.set(0,1,0).addScaledVector(tangent,-tangent.y).normalize();
      axisZ.crossVectors(tangent,axisY);
    }else{axisY.set(0,1,0);axisZ.set(0,0,1);}
    for(let j=0;j<sides;j++){
      const b=borda[j],theta=phase+(j/sides)*tau;
      const w=(1-smooth(Math.min(1,port.frente?(x-a)*sg/.78:f/.38)))**1.6;
      const yf=r*Math.cos(theta),zf=rz*Math.sin(theta);
      verts.push(x+mix(yf*axisY.x+zf*axisZ.x,b[0]-a,w),
        p[1]+mix(yf*axisY.y+zf*axisZ.y,b[1]-port.root[1],w),
        p[2]+mix(yf*axisY.z+zf*axisZ.z,b[2]-port.root[2],w));
      alpha.push(.92);
      if(i){
        const a=(i-1)*sides+j,b=(i-1)*sides+(j+1)%sides;
        if(sg>0)ix.push(a,b,a+sides,b,b+sides,a+sides);
        else ix.push(a,a+sides,b,b,a+sides,b+sides);
      }
    }
  }
  const last=(slices)*sides, inicioTampa=ix.length;
  const centroFinal=point(cap), centroId=verts.length/3;
  verts.push(...centroFinal);alpha.push(.92);
  for(let j=0;j<sides;j++){
    const a=last+j,b=last+(j+1)%sides;
    if(sg>0)ix.push(a,b,centroId);else ix.push(a,centroId,b);
  }
  const geom=new T.BufferGeometry();
  geom.setAttribute("position",new T.Float32BufferAttribute(verts,3));
  geom.setAttribute("aAlpha",new T.Float32BufferAttribute(alpha,1));
  geom.setIndex(ix);geom.computeVertexNormals();
  const attr=geom.attributes.normal, dest=new T.Vector3(),src=new T.Vector3();
  const junta=port.frente?.34:.22;
  for(let i=0;i<Math.ceil(slices*junta);i++)for(let j=0;j<sides;j++){
    const k=i*sides+j;
    dest.fromArray(rootNormals[j]).lerp(src.fromBufferAttribute(attr,k),smooth(i/(slices*junta))).normalize();
    attr.setXYZ(k,dest.x,dest.y,dest.z);
  }
  const material=materialFeixe(T);
  material.uniforms.uPonta={value:a*sg};
  material.vertexShader="varying float vX;\n"+material.vertexShader.replace("void main(){","void main(){vX=position.x;");
  material.fragmentShader="uniform float uPonta; varying float vX;\n"+material.fragmentShader.replace(
    "void main(){",`void main(){if(vX*${sg>0?"1.":"-1."}>uPonta)discard;`);
  const pos=geom.attributes.position;
  const ids=Array.from({length:sides},(_,j)=>last+j);
  if(sg<0)ids.reverse();
  const trilhaTerminal=path=>{
    const [,y,z]=pontoNoPlano(path.points,cap,sg), dY=centroFinal[1]-y,dZ=centroFinal[2]-z;
    const visual=(x,y,z)=>{
      const d=(x-cap)*sg;
      const w=1-smooth(d/Math.max(.008,(absolute-cap)*sg*.93));
      return [x,y+w*dY,z+w*dZ];
    };
    return {path,root:centroFinal,visual,
      triangulos:Array.from({length:sides},(_,j)=>inicioTampa+3*j),
      borda:ids.map(i=>new T.Vector3().fromBufferAttribute(pos,i).toArray()),
      normais:ids.map(i=>new T.Vector3().fromBufferAttribute(attr,i).toArray()),
      raioTransicao:Math.min(.34,extent*.39)};
  };
  const malha=new T.Mesh(geom,material);malha.name="Subfeixe visual das Cpros";malha.visible=false;
  return {malha,indicesInteiros:geom.index,perfil:profile,lados:sides,sinal:sg,boca:absolute,bulbo:cap,
    base:a,point,trilhaTerminal,anguloZero:phase,janela:[-.32*extent,-.14*extent,-.23*extent],
    janelasLocais:node.ordinal===2&&node.paths.length===2?
      [[-.55*extent,-.38*extent,-.46*extent],[-.21*extent,-.075*extent,-.14*extent]]:null,
    abertura:.085,
    raioTransicao:Math.min(.49,extent*.48)};
}

function pontaReal(rows,t){
  let a=0,b=rows.length;
  while(a<b){const m=(a+b)>>>1;if(rows[m][0]<=t)a=m+1;else b=m;}
  if(!a)return null;
  const p=rows[a-1],q=rows[a];
  return !q||q[0]===p[0]?p[1]:mix(p[1],q[1],(t-p[0])/(q[0]-p[0]));
}

export function montarSubfeixes(T,feixe,paths,{parent,profundidade}){
  const folhas=new Map(),peliculas=[],camadas=[];
  const expand=(f,membros,depth,ancestro)=>{
    const {n,cap}=planoAbertura(membros.length,depth===0);
    const grupos=agruparSaidas(membros,f,n,cap);
    const nodes=grupos.map((ps,ordinal)=>({paths:ps,ordinal,
      guia:ps.length===1?ps[0]:proxy(ps,f)}));
    let guias=nodes.map(n=>n.guia), terminal=null;
    if(f.trilhaTerminal){
      const fim=f.point(f.bulbo);
      const x=f.bulbo+f.sinal*Math.min(.21,(f.boca-f.bulbo)*f.sinal*.45);
      const custo=p=>{
        const [,y,z]=pontoNoPlano(p.points,x,f.sinal);
        return (y-fim[1])**2+(z-fim[2])**2;
      };
      terminal=guias.reduce((a,b)=>custo(a)<=custo(b)?a:b);
      guias=guias.filter(p=>p!==terminal);
    }
    const portas=depth===0?dividirFrenteDoBulbo(f,guias):distribuirCornetas(f,guias);
    if(terminal)portas.push(f.trilhaTerminal(terminal));
    const group={f,portas,recortar:recortarPele(T,f,portas),ancestro,nodes};
    peliculas.push(group);
    for(const p of portas){
      const node=nodes.find(n=>n.guia===p.path);
      p.node=node;
      if(ancestro){
        const branch=p.visual, parentVisual=ancestro.filme.point, sg=f.sinal;
        p.visual=(x,y,z)=>{
          const open=smooth(((x-p.root[0])*sg+.31)/.31);
          const own=branch(x,y,z), other=parentVisual(x);
          // While inside this sleeve, pulses and branches occupy the shared volume.
          return [x,mix(other[1],own[1],open),mix(other[2],own[2],open)];
        };
      }
      if(node.paths.length===1){folhas.set(node.paths[0],p);continue;}
      const film=skin(T,node,f,p,depth);node.filme=film;
      parent.add(film.malha);
      const mask=profundidade(film.malha,film.malha);
      camadas.push({p,film,mask});
      expand(film,node.paths,depth+1,node);
    }
  };
  if(paths.length)expand(feixe,paths,0,null);
  return {folhas,camadas,peliculas,
    atualizar(t,shown,folhaAberta){
      for(const {p,film} of camadas){
        const sg=film.sinal;
        const x=Math.max(...p.node.paths.map(path=>{
          const x=pontaReal(path.points,t);
          return x===null?-Infinity:x*sg;
        }));
        film.malha.visible=shown&&x>p.root[0]*sg;
        film.malha.material.uniforms.uPonta.value=Math.min(film.bulbo*sg+.08,x);
      }
      for(const g of peliculas)g.recortar(g.portas.map(p=>Boolean(shown&&(p.node.filme?
        p.node.filme.malha.visible:folhaAberta(p)))));
    },
    restaurar(){for(const g of peliculas)g.recortar(g.portas.map(()=>false));}
  };
}
