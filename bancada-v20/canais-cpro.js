// Observer-only hollow, open-ended Cpro sheaths. No Upro or signal is created.
import {RAIO_CPRO_EXTERNO_MM as outer,RAIO_CPRO_INTERNO_MM as inner} from "./feixe-coclear.js?v=circular1";
const N=16, TAU=2*Math.PI;
const sub=(a,b)=>a.map((x,i)=>x-b[i]);
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0);
const unit=a=>{const d=Math.hypot(...a);if(!d)throw Error("Seção degenerada da Cpro");return a.map(x=>x/d);};
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
export function secoesCpro(points){
  let u;
  return points.map((p,i)=>{
    const t=unit(sub(points[Math.min(i+1,points.length-1)],points[Math.max(0,i-1)]));
    // Parallel transport of the cross-section along the sampled axis.
    if(!u)u=Math.abs(t[1])<.9?[0,1,0]:[0,0,1];
    u=unit(u.map((x,k)=>x-dot(u,t)*t[k]));
    const v=cross(t,u);
    return {p,t,u,v};
  });
}
export function anelCpro(section,radius){
  const {p,u,v}=section;
  return Array.from({length:N},(_,j)=>{
    const a=TAU*j/N,c=Math.cos(a),s=Math.sin(a);
    return p.map((x,k)=>x+radius*(c*u[k]+s*v[k]));
  });
}
export function malhaCpros(guides){
  const position=[],normal=[],color=[],index=[];
  function vertex(p,n,c){
    const i=position.length/3;position.push(...p);normal.push(...n);color.push(...c);return i;
  }
  function face(a,b,c,d,reverse=false){
    if(reverse)index.push(a,c,b,a,d,c);else index.push(a,b,c,a,c,d);
  }
  for(const {band,points} of guides){
    const sections=secoesCpro(points);
    // Slight band-to-band variation helps separate adjacent channels.
    // Azul-cinza estrutural; o roxo continua reservado a Upros/Uints.
    const tint=band/63,wall=[.215+.045*tint,.355+.045*tint,.47+.055*tint];
    const lumen=wall.map(x=>x*.47),rim=wall.map(x=>Math.min(1,x*1.6));
    for(const [radius,c,reverse] of [[outer,wall,false],[inner,lumen,true]]){
      const start=position.length/3;
      for(const section of sections){
        const ring=anelCpro(section,radius);
        for(const p of ring){
          const n=unit(sub(p,section.p)).map(x=>reverse?-x:x);
          vertex(p,n,c);
        }
      }
      for(let k=0;k<sections.length-1;k++)for(let j=0;j<N;j++){
        const a=start+k*N+j,b=start+k*N+(j+1)%N;
        face(a,b,b+N,a+N,reverse);
      }
    }
    // Annular lips close only the wall thickness. The lumen remains open at both ends.
    for(const [k,sign] of [[0,-1],[sections.length-1,1]]){
      const section=sections[k],n=section.t.map(x=>sign*x);
      const start=position.length/3;
      for(const r of [outer,inner])for(const p of anelCpro(section,r))vertex(p,n,rim);
      for(let j=0;j<N;j++){
        const a=start+j,b=start+(j+1)%N;
        face(a,b,b+N,a+N,sign<0);
      }
    }
  }
  return {position,normal,color,index};
}
