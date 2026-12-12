import fs from 'node:fs';
const add=(a,b)=>a.map((x,i)=>x+b[i]), sub=(a,b)=>a.map((x,i)=>x-b[i]), mul=(a,k)=>a.map(x=>x*k);
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0), clamp=t=>Math.max(0,Math.min(t,1));
const d2=a=>dot(a,a);
export function segdist(a,b,c,d){
  const vx=b[0]-a[0],vy=b[1]-a[1],vz=b[2]-a[2];
  const wx=d[0]-c[0],wy=d[1]-c[1],wz=d[2]-c[2];
  const rx=a[0]-c[0],ry=a[1]-c[1],rz=a[2]-c[2];
  const A=vx*vx+vy*vy+vz*vz,B=vx*wx+vy*wy+vz*wz,C=wx*wx+wy*wy+wz*wz;
  const D=vx*rx+vy*ry+vz*rz,E=wx*rx+wy*ry+wz*rz;
  const f=(s,t)=>(rx+s*vx-t*wx)**2+(ry+s*vy-t*wy)**2+(rz+s*vz-t*wz)**2;
  let best=Math.min(f(0,clamp(C?E/C:0)),f(1,clamp(C?(E+B)/C:0)),
    f(clamp(A?-D/A:0),0),f(clamp(A?(B-D)/A:0),1));
  const det=A*C-B*B;
  if(det>1e-12){
    const s=(B*E-C*D)/det,t=(A*E-B*D)/det;
    if(s>=0&&s<=1&&t>=0&&t<=1)best=Math.min(best,f(s,t));
  }
  return best;
}
function trial(cases,{diameter=2,step=10,hold=20,limit=14}={}){
  const ear=cases[0].ear,dir=ear===0?1:-1,q=cases[0].axis_mm[0],speed=20000;
  const transform=p=>p.map((x,i)=>(x-q[i])*1000*(i===0?dir:1));
  const mouth=35-diameter/2;
  const rows=[];
  for(const c of cases){
    if(c.ear!==ear)throw Error("Uma orelha por domínio");
    const axis=c.axis_mm.map(transform);
    const x1=axis.at(limit)[0];
    const center=x=>{
      if(x<=axis[0][0])return axis[0].slice(1);
      let lo=0,hi=axis.length-1;
      while(hi-lo>1){const mid=(hi+lo)>>1;if(x>=axis[mid][0])lo=mid;else hi=mid;}
      const a=axis[lo],b=axis[hi],f=clamp((x-a[0])/(b[0]-a[0]));
      return [a[1]+(b[1]-a[1])*f,a[2]+(b[2]-a[2])*f];
    };
    if(axis.some((p,i)=>i&&p[0]<=axis[i-1][0]))throw Error("Eixo não monotônico");
    const group=c.origins.map(([id,b,...p])=>({id,b,p:transform(p),band:c.band,center,x1,sectionXs:axis.map(q=>q[0])}));
    const x0=Math.max(...group.map(r=>r.p[0]));
    if(x0>=x1)throw Error("Origem além do horizonte");
    const shell=Math.max(...group.map(r=>Math.hypot(...sub(r.p.slice(1),center(r.p[0])))))+diameter;
    const radius=x=>shell+(mouth-shell)*clamp((x-x0)/(axis[14][0]-x0));
    for(const r of group){r.radius=radius;rows.push(r);}
  }
  const cell=8, grid=new Map(), segments=[];
  function* cells(a,b,pad){
    const lo=a.map((x,i)=>Math.floor((Math.min(x,b[i])-pad)/cell));
    const hi=a.map((x,i)=>Math.floor((Math.max(x,b[i])+pad)/cell));
    for(let x=lo[0];x<=hi[0];x++)for(let y=lo[1];y<=hi[1];y++)for(let z=lo[2];z<=hi[2];z++)yield x+','+y+','+z;
  }
  const cat=(a,b)=>{
    const seen=new Set();
    for(const k of cells(a,b,diameter))for(const s of grid.get(k)??[])if(!seen.has(s)){
      seen.add(s);
    }
    return seen;
  };
  const safe=(a,b,u)=>{for(const s of cat(a,b))if(s.u!==u&&segdist(a,b,s.a,s.b)<diameter*diameter){if(s.u.band!==u.band)crossDenied++;return false;}return true;};
  function insert(a,b,u){
    const s={a,b,u};segments.push(s);
    for(const k of cells(a,b,0)){ if(!grid.has(k))grid.set(k,[]);grid.get(k).push(s); }
  }
  const heap=[];
  const less=(a,b)=>a.t<b.t || a.t===b.t && (a.u.p[1]<b.u.p[1] || a.u.p[1]===b.u.p[1]&&a.u.p[2]<b.u.p[2]);
  function push(e){let i=heap.length;heap.push(e);while(i){let j=(i-1)>>1;if(!less(e,heap[j]))break;heap[i]=heap[j];i=j;}heap[i]=e;}
  function pop(){const e=heap[0],tail=heap.pop();if(heap.length){let i=0;while(i*2+1<heap.length){let j=i*2+1;if(j+1<heap.length&&less(heap[j+1],heap[j]))j++;if(!less(heap[j],tail))break;heap[i]=heap[j];i=j;}heap[i]=tail;}return e;}
  for(const u of rows){u.points=[];u.refusals=0;push({t:u.b,u});}
  const look=[ [0,0], ...Array.from({length:12},(_,i)=>2*Math.PI*i/12).flatMap(a=>[.4,1,1.7,2.3].map(r=>[r*Math.cos(a),r*Math.sin(a)])) ];
  // A posição futura não é conhecida. Só a orientação do corredor, seu
  // contorno no próximo passo e interações com os segmentos já ocupados.
  // O comprimento pode avançar até step por atualização; nenhum salto por bloqueio.
  const dt=step/speed;
  let denied=0, crossDenied=0;
  while(heap.length){
    const {t,u}=pop();
    if(!u.points.length){
      if(!safe(u.p,u.p,u)){u.nascimento_bloqueado=true;continue;}
      insert(u.p,u.p,u);u.points.push([t,...u.p]);push({t:t+dt,u});continue;
    }
    const p=u.p,{center,radius,x1}=u, r0=radius(p[0]);
    let next;
    for(const dx of [step*.65,step*.38,step*.15]){
      const x=Math.min(x1,p[0]+dx), f=radius(x)/r0, c0=center(p[0]), c1=center(x);
      const y=c1[0]+(p[1]-c0[0])*f,z=c1[1]+(p[2]-c0[1])*f;
      for(const [dy,dz] of look){
        const cand=[x,y+dy,z+dz];
        if(Math.hypot(cand[1]-c1[0],cand[2]-c1[1])>radius(x)+1e-10 || d2(sub(p,cand))>step*step || u.sectionXs.some(k=>{
          if(k<=p[0]||k>=cand[0])return false;
          const f=(k-p[0])/(cand[0]-p[0]),c=center(k);
          return Math.hypot(p[1]+(cand[1]-p[1])*f-c[0],p[2]+(cand[2]-p[2])*f-c[1])>radius(k)+1e-10;
        }) || !safe(p,cand,u))continue;
        next=cand;break;
      }
      if(next)break;
    }
    if(!next){denied++;if(++u.refusals<hold)push({t:t+dt,u});continue;}
    u.refusals=0;
    insert(p,next,u);u.p=next;u.points.push([t,...next]);
    if(next[0]===x1){u.passou=t;continue;}
    push({t:t+dt,u});
  }
  // Auditoria retrospectiva dos segmentos, sem a ordem de chegada do simulador.
  let min=Infinity, conflicts=0, crossConflicts=0,maxStep=0;
  const broad=diameter+.1;
  function near(a,b){const out=new Set();for(const k of cells(a,b,broad))for(const s of grid.get(k)??[])out.add(s);return out;}
  for(const s of segments){
    maxStep=Math.max(maxStep,Math.sqrt(d2(sub(s.a,s.b))));
    for(const m of near(s.a,s.b))if(s.u!==m.u){
      const d=segdist(s.a,s.b,m.a,m.b);min=Math.min(min,d);
      if(d<(diameter-1e-8)**2){conflicts++;if(s.u.band!==m.u.band)crossConflicts++;}
    }
  }
  const bands=cases.map(c=>{
     const b=rows.filter(u=>u.band===c.band),passed=b.filter(u=>u.passou!==undefined);
     return {band:c.band,origens:b.length,nascidas:b.filter(u=>u.points.length).length,
       cruzaram:passed.length,primeira_passagem_s:passed.length?Math.min(...passed.map(u=>u.passou)):null};
  });
  return {ear,step,limit:limit===-1?"boca da Cpro":"seção intermediária "+limit,bands,
    menor_distancia_auditada_um:Number.isFinite(min)?Math.sqrt(min):null,
    pares_com_penetracao:conflicts/2,pares_interfaixa_com_penetracao:crossConflicts/2,
    propostas_rejeitadas_por_outra_faixa:crossDenied,max_passo_um:maxStep,passos_negados:denied,
    pontos_registrados:segments.length,
    rows:rows.map(({center,radius,sectionXs,...r})=>r)};
}
if(process.argv[1]?.endsWith('/vizinhas.mjs')){
  const [input,path,ear='0',limit='14',sel='22,23',step='10']=process.argv.slice(2);
  const bands=sel.split(',').map(Number);
  const cases=JSON.parse(fs.readFileSync(input)).filter(c=>c.ear===Number(ear)&&bands.includes(c.band));
  const {rows,...metrics}=trial(cases,{limit:Number(limit),step:Number(step)});
  fs.writeFileSync(path,JSON.stringify({metrics,rows}));
  console.log(JSON.stringify(metrics,null,2));
}
