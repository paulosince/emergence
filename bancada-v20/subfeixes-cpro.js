// Agrupamento estritamente visual das Cpros já ocupadas no replay.
// Nenhum subfeixe acrescenta uma Upro, uma incidência ou um instante simulado.
import {distribuirCornetas,pontoNoPlano,recortarPele} from "./cornetas-feixe.js?v=2";
import {materialFeixe,suave} from "./feixe-organico.js?v=escalonado1";

const tau=2*Math.PI;
const mix=(a,b,t)=>a+(b-a)*t;
const avg=points=>[0,1,2].map(k=>points.reduce((s,p)=>s+p[k],0)/points.length);
const smooth=t=>suave(0,1,t);
export function agruparSaidas(paths,feixe,n){
  if(!paths.length)return [];
  const c=feixe.perfil.at(-1), x=feixe.boca;
  const angular=paths.map(p=>{
    const q=pontoNoPlano(p.points,x,feixe.sinal);
    return {p,q,ang:Math.atan2(q[2]-c.z,q[1]-c.y)};
  }).sort((a,b)=>a.ang-b.ang);
  const k=Math.min(paths.length,n);
  let best=Infinity,groups=null;
  // Grupos contíguos no plano da boca, incluindo a volta de 2π.
  for(let j=0;j<angular.length;j++){
    const ordered=[...angular.slice(j),...angular.slice(0,j)];
    const blocks=Array.from({length:k},(_,i)=>ordered.slice(Math.floor(i*paths.length/k),Math.floor((i+1)*paths.length/k)));
    const cost=blocks.reduce((s,b)=>{
      const a=avg(b.map(e=>e.q));
      return s+b.reduce((s,e)=>s+(e.q[1]-a[1])**2+(e.q[2]-a[2])**2,0);
    },0);
    if(cost<best){best=cost;groups=blocks.map(b=>b.map(e=>e.p));}
  }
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
  const cap=a+sg*(depth===0 ? Math.min(reste-.20,.77+1.42*stagger) : reste*.77);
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
  const throat=Math.min(.155,.092+.019*Math.sqrt(node.paths.length)) * Math.min(1,extent/.53);
  for(let i=0;i<=slices;i++){
    const f=i/slices, x=mix(a,cap,f), p=point(x);
    const r=throat*(1-(1-f)**4*.20)*Math.sqrt(Math.max(0,1-((Math.max(0,f-.72)/.28)**2)));
    profile.push({x,y:p[1],z:p[2],f,r});
    if(i===slices){
      const n=verts.length/3, base=(i-1)*sides;
      verts.push(...p);alpha.push(.92);
      for(let j=0;j<sides;j++){
        const a=base+j,b=base+(j+1)%sides;
        if(sg>0)ix.push(a,b,n);else ix.push(a,n,b);
      }
      break;
    }
    for(let j=0;j<sides;j++){
      const b=borda[j],theta=phase+(j/sides)*tau;
      const w=(1-smooth(Math.min(1,f/.38)))**1.6;
      verts.push(x+w*(b[0]-a),p[1]+mix(r*Math.cos(theta),b[1]-port.root[1],w),
        p[2]+mix(r*Math.sin(theta),b[2]-port.root[2],w));
      alpha.push(.92);
      if(i){
        const a=(i-1)*sides+j,b=(i-1)*sides+(j+1)%sides;
        if(sg>0)ix.push(a,b,a+sides,b,b+sides,a+sides);
        else ix.push(a,a+sides,b,b,a+sides,b+sides);
      }
    }
  }
  const geom=new T.BufferGeometry();
  geom.setAttribute("position",new T.Float32BufferAttribute(verts,3));
  geom.setAttribute("aAlpha",new T.Float32BufferAttribute(alpha,1));
  geom.setIndex(ix);geom.computeVertexNormals();
  const attr=geom.attributes.normal, dest=new T.Vector3(),src=new T.Vector3();
  for(let i=0;i<Math.ceil(slices*.22);i++)for(let j=0;j<sides;j++){
    const k=i*sides+j;
    dest.fromArray(rootNormals[j]).lerp(src.fromBufferAttribute(attr,k),smooth(i/(slices*.22))).normalize();
    attr.setXYZ(k,dest.x,dest.y,dest.z);
  }
  const material=materialFeixe(T);
  material.uniforms.uPonta={value:a*sg};
  material.vertexShader="varying float vX;\n"+material.vertexShader.replace("void main(){","void main(){vX=position.x;");
  material.fragmentShader="uniform float uPonta; varying float vX;\n"+material.fragmentShader.replace(
    "void main(){",`void main(){if(vX*${sg>0?"1.":"-1."}>uPonta)discard;`);
  const malha=new T.Mesh(geom,material);malha.name="Subfeixe visual das Cpros";malha.visible=false;
  return {malha,indicesInteiros:geom.index,perfil:profile,lados:sides,sinal:sg,boca:absolute,bulbo:cap,
    base:a,point,anguloZero:phase,janela:[-.32*extent,-.14*extent,-.23*extent],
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
    const grupos=agruparSaidas(membros,f,3);
    const nodes=grupos.map((ps,ordinal)=>({paths:ps,ordinal,
      guia:ps.length===1?ps[0]:proxy(ps,f)}));
    const portas=distribuirCornetas(f,nodes.map(n=>n.guia));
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
