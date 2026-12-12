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
function trial(c,{funnel=350,diameter=2,step=3,hold=20}={}){
  const dir=c.ear===0?1:-1, q=c.first_shared_mm, speed=20000; // μm/s
  const rows=c.origins.map(([id,b,...p])=>({id,b,p:p.map((x,i)=>(x-q[i])*1000*(i===0?dir:1))}));
  const x0=Math.max(...rows.map(r=>r.p[0])), x1=x0+funnel;
  const mouth=35-diameter/2, shell=Math.max(...rows.map(r=>Math.hypot(...r.p.slice(1))))+diameter;
  const radius=x=>shell+(mouth-shell)*clamp((x-x0)/(x1-x0));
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
  const safe=(a,b,u)=>[...cat(a,b)].every(s=>s.u===u||segdist(a,b,s.a,s.b)>=diameter*diameter);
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
  let denied=0;
  while(heap.length){
    const {t,u}=pop();
    if(!u.points.length){
      if(!safe(u.p,u.p,u)){u.nascimento_bloqueado=true;continue;}
      insert(u.p,u.p,u);u.points.push([t,...u.p]);push({t:t+dt,u});continue;
    }
    const p=u.p, r0=radius(p[0]);
    let next;
    for(const dx of [step*.65,step*.38,step*.15]){
      const x=Math.min(x1,p[0]+dx), f=radius(x)/r0, y=p[1]*f,z=p[2]*f;
      for(const [dy,dz] of look){
        const cand=[x,y+dy,z+dz];
        if(Math.hypot(cand[1],cand[2])>radius(x)+1e-10 || d2(sub(p,cand))>step*step || !safe(p,cand,u))continue;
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
  let min=Infinity, conflicts=0, maxStep=0;
  const broad=diameter+.1;
  function near(a,b){const out=new Set();for(const k of cells(a,b,broad))for(const s of grid.get(k)??[])out.add(s);return out;}
  for(const s of segments){
    maxStep=Math.max(maxStep,Math.sqrt(d2(sub(s.a,s.b))));
    for(const m of near(s.a,s.b))if(s.u!==m.u){
      const d=segdist(s.a,s.b,m.a,m.b);min=Math.min(min,d);
      if(d<(diameter-1e-8)**2)conflicts++;
    }
  }
  const passed=rows.filter(u=>u.passou!==undefined);
  return {ear:c.ear,band:c.band,funnel_um:funnel,diameter_um:diameter,approximation:"reta por faixa, isolada",
    pontos_com_primeira_incidencia:rows.length,nascidas:rows.filter(u=>u.points.length).length,
    cruzaram_secao_de_35um:passed.length,aguardando_ou_bloqueadas:rows.filter(u=>u.points.length).length-passed.length,
    primeira_passagem_s:passed.length?Math.min(...passed.map(u=>u.passou)):null,
    ultima_passagem_s:passed.length?Math.max(...passed.map(u=>u.passou)):null,
    menor_distancia_auditada_um:Number.isFinite(min)?Math.sqrt(min):null,
    pares_com_penetracao:conflicts/2,max_passo_um:maxStep,passos_negados:denied,
    pontos_registrados:segments.length,rows};
}
if(process.argv[1]?.endsWith('/ingresso.mjs')){
  const [input,path,fl='350',band='23']=process.argv.slice(2);
  const cases=JSON.parse(fs.readFileSync(input)).filter(c=>c.band===Number(band));
  const out=cases.map(c=>trial(c,{funnel:Number(fl)}));
  fs.writeFileSync(path,JSON.stringify(out));
  console.log(JSON.stringify(out.map(({rows,...metrics})=>metrics),null,2));
}
