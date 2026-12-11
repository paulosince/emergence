import {readFileSync,writeFileSync} from "node:fs";
import {ustrIniciais,USTR_RAIO_MM} from "./ustr-iniciais.js";
import {RAIO_GUIA_USTR_MM,RAIO_INICIAL_UINT_MM as BIRTH_R} from "./nascimento-medidas.js";
const data=JSON.parse(readFileSync(new URL("mapa-sdom.json",import.meta.url)));
const pool=ustrIniciais(data)[0];
const [x,y,z]=data.nuclei_mm[0], roi=[x+.30,y,z];
const add=(a,b,k=1)=>a.map((x,i)=>x+k*b[i]), sub=(a,b)=>add(a,b,-1);
const norm=a=>Math.hypot(...a), unit=a=>a.map(v=>v/(norm(a)||1)), dot=(a,b)=>a.reduce((s,v,i)=>s+v*b[i],0);
const round=a=>a.map(n=>+n.toFixed(7)), clamp=x=>Math.max(0,Math.min(1,x));
let best=Infinity, index=0;
for(let i=0;i<pool.length;i+=3){
  const d=norm(sub(roi,pool.subarray(i,i+3)));if(d<best){best=d;index=i/3;}
}
const [a,b,c]=pool.subarray(index*3,index*3+3), anchor=[a,c,-b];
const N=104, duration=14, R=.032, STEP=.00335, MARK_TOL=4, MAX_AGE=85;
const BIRTH_OFFSET=.0002, FINAL_OFFSET=.051;
const CLEAR_OFFSET=RAIO_GUIA_USTR_MM+BIRTH_R;
const offsets=[[0,0],[.027,-.008],[-.020,-.019],[-.011,.026]];
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
function collide(p,q,h,r){
  const v=sub(q,p),w=sub(p,h),a=dot(v,v),b=dot(w,v),c=dot(w,w)-r*r,k=b*b-a*c;
  if(k<0||a<1e-12)return null;
  const t=(-b-Math.sqrt(k))/a;return t>=0&&t<=1?add(p,v,t):null;
}
function kernel(d,r){return Math.max(0,1-(d/r)**2)**2;}
function run(id,name,{quiet=false,late=false}={}){
  let u=null, releaseTick=null, creation=null;
  const events=[],frames=[];
  const p=offsets.map(([x,y],i)=>({p:[x,y,.207+i*.004],direction:[0,0,-1],mark:null,sensedAt:null,accepted:false,contact:false,away:null,trail:[]}));
  const save=()=>frames.push({p:p.map(v=>round(v.p)),u:u?[...round(u.p),+u.r.toFixed(7)]:null});
  save();
  for(let tick=1;tick<=N;tick++){
    // All tips present independent local pulses. Positive kernel ends at 195 µm.
    const pulse=quiet?[]:p.filter((_,i)=>(tick+i)%4===0).map(v=>v.p);
    const local=pulse.map(x=>[kernel(norm(x),.195),x]);
    if(!u&&local.reduce((sum,[a])=>sum+a,0)>=.23){
      const incoming=local.reduce((a,[w,x])=>add(a,unit(x),w),[0,0,0]);
      const axis=unit(incoming);
      creation=tick; u={axis,p:axis.map(x=>x*BIRTH_OFFSET),r:BIRTH_R};
      events.push({kind:"nascimento",tick,at:round(u.p)});
    }
    if(u){
      const age=tick-creation;
      // Start inside the parent soma. Keep the small radius until the
      // rear of the bud clears the guide; then advance and grow together.
      const smooth=t=>{t=clamp(t);return t*t*(3-2*t);};
      const offset=BIRTH_OFFSET+(FINAL_OFFSET-BIRTH_OFFSET)*smooth(age/12);
      const grow=smooth((offset-CLEAR_OFFSET)/(FINAL_OFFSET-CLEAR_OFFSET));
      u.p=u.axis.map(x=>x*offset);u.r=BIRTH_R+(R-BIRTH_R)*grow;
      if(age===12){releaseTick=tick;events.push({kind:"ITS",tick,at:round(u.p)});}
    }
    // The steering code reads an ITS concentration at nearby sample points,
    // not the location of a candidate supplied as a target.
    const field=q=>releaseTick===null?0:kernel(norm(sub(q,u.p)),.095)*Math.exp(-(tick-releaseTick)/100);
    for(let j=0;j<p.length;j++){
      const e=p[j];if(e.accepted)continue;
      const before=e.p.slice();
      const gradient=before.map((_,i)=>{const a=before.slice(),b=before.slice();a[i]+=.003;b[i]-=.003;return field(a)-field(b);});
      const sensing=norm(gradient)>1e-7;
      if(sensing&&e.sensedAt===null)e.sensedAt=tick;
      if(sensing&&e.mark===null&&(tick+j)%4===0&&(!late||tick-e.sensedAt>=14)){
        e.mark=tick;events.push({kind:"marca",tick,upro:j,at:round(before)});
      }
      const perturb=[.030*Math.sin(tick*.28+j),.041*Math.cos(tick*.27+j),0];
      const aim=e.away?unit(add(e.away,perturb)):unit(add(add(e.direction,perturb),unit(gradient),sensing?.47:0));
      const n=unit(cross(aim,Math.abs(aim[1])>.8?[1,0,0]:[0,1,0])),m=unit(cross(aim,n));
      const tries=[aim,...[.42,.86,1.22].flatMap(r=>Array.from({length:8},(_,i)=>{
        const phi=i*Math.PI/4+tick*.41;return unit(add(add(aim,n,r*Math.cos(phi)),m,r*Math.sin(phi)));
      }))];
      for(const dir of tries){
        const q=add(before,dir,STEP);
        const hit=u?collide(before,q,u.p,u.r):null;
        const end=hit??q;
        const segmentDist=(x,a,b)=>{const v=sub(b,a),w=sub(x,a);return norm(sub(x,add(a,v,clamp(dot(w,v)/(dot(v,v)||1)))));};
        if(segmentDist([0,0,0],before,end)<USTR_RAIO_MM+.003||norm(end)>.33)continue;
        if(p.some((other,k)=>k!==j&&(segmentDist(other.p,before,end)<.008||
          other.trail.some(([a,b])=>[0,.5,1].some(l=>segmentDist(add(before,sub(end,before),l),a,b)<.0068)))))continue;
        if(hit){
          if(!e.contact)events.push({kind:"contato",tick,upro:j,at:round(hit)});
          const pass=!e.contact&&releaseTick!==null&&e.mark!==null&&
            e.mark>=releaseTick&&e.mark-releaseTick<=MARK_TOL&&tick-releaseTick<=MAX_AGE;
          if(!e.contact)events.push({kind:pass?"aceite":"recusa",tick,upro:j,at:round(hit)});
          e.contact=true;
          if(pass){e.accepted=true;e.p=hit;e.trail.push([before,hit]);break;}
          e.p=hit;e.away=unit(add(unit(sub(hit,u.p)),dir,.26));break;
        }
        if(u&&norm(sub(end,u.p))<u.r-1e-8)continue;
        e.direction=aim;e.p=end;e.trail.push([before,end]);break;
      }
    }
    save();
  }
  return {id,name,events,frames};
}
const cases=[
  run("nasce-base","Nascimento e acoplamento"),
  run("nasce-defasado","Marcas defasadas · recusa",{late:true}),
  run("nasce-silencio","Sem pulsos · controle",{quiet:true})
];
const counts=c=>Object.fromEntries(["nascimento","ITS","contato","aceite","recusa"].map(k=>[k,c.events.filter(x=>x.kind===k).length]));
for(const c of cases)console.log(c.id,counts(c),c.events.map(e=>[e.kind,e.tick,e.upro]));
if(process.argv.includes("--write")){
const out={schema:"emergence.v20.2.v1",anchor:round(anchor),index,duration,steps:N,cases};
writeFileSync(new URL("v202-nascimento.json",import.meta.url),JSON.stringify(out)+"\n");
}
