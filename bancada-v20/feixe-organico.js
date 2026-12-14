// Observer-only skin of the packed fascicle. No new path or signal enters the PCRT.
import {feixeCoclear} from "./feixe-coclear.js?v=circular1";
export const luzCpro={shadow:[.035,.13,.24],body:[.10,.36,.56],light:[.44,.81,.94],peak:[.74,.97,1]};
const TO=32;
const lerp=(a,b,t)=>a+(b-a)*t;
export function suave(a,b,v){
  const x=Math.max(0,Math.min(1,(v-a)/(b-a)));
  return x*x*(3-2*x);
}
// Dimensions of the illustration, not physiological or PCRT parameters.
export const RECUO_BULBO_MM=2.55;
export function envelopeCpro(ref,cochlea,nucleus,side,ra){
  const guides=feixeCoclear(ref,cochlea,nucleus,side,ra);
  const sg=side?-1:1;
  const boca=guides[0].points.at(-1)[0],entrada=guides[0].points[14][0];
  const bulbo=boca-sg*RECUO_BULBO_MM;
  const position=[],alpha=[],index=[],outlines=[[],[]],perfil=[];
  const last=156;
  function plano(points,x){
    const k=points.findIndex(p=>sg*(p[0]-x)>=0);
    if(k<=0)return points[k===0?0:points.length-1];
    const a=points[k-1],b=points[k],f=(x-a[0])/(b[0]-a[0]);
    return a.map((y,j)=>lerp(y,b[j],f));
  }
  // One continuous skin per side. The terminal rows are denser, to round off
  // the nose without a flat face or using opacity to hide a cut.
  for(let ring=0;ring<=last;ring++){
    const f=1-(1-ring/last)**1.62;
    const x=lerp(entrada,bulbo,f);
    const vertices=guides.map(g=>plano(g.points,x));
    const center=[0,1,2].map(k=>vertices.reduce((v,p)=>v+p[k],0)/vertices.length);
    const rest=sg*(bulbo-x);
    const reach=Math.max(...vertices.map(p=>Math.hypot(p[1]-center[1],p[2]-center[2])));
    const breadth=1+.38*suave(3.3,1.25,rest);
    const u=Math.max(0,1-rest/1.32);
    const rounding=Math.sqrt(Math.max(0,1-u*u));
    const silhouette=(reach+.055)*breadth*rounding;
    // Taper only the connection back into the fan; the rounded end remains a solid silhouette.
    const fade=suave(0,.105,f)*.92;
    perfil.push({x,y:center[1],z:center[2],r:silhouette,f});
    outlines[0].push([x,center[1]+silhouette,center[2]]);
    outlines[1].push([x,center[1]-silhouette,center[2]]);
    if(ring===last){
      const end=position.length/3,prev=(ring-1)*TO;
      position.push(x,center[1],center[2]);alpha.push(fade);
      for(let j=0;j<TO;j++){
        const p=prev+j,q=prev+(j+1)%TO;
        if(sg>0)index.push(p,q,end);else index.push(p,end,q);
      }
      break;
    }
    for(let j=0;j<TO;j++){
      const a=j/TO*Math.PI*2;
      const r=silhouette*(1+.067*Math.sin(f*8+a*3)+.034*Math.cos(f*16-a*2)+.018*Math.sin(f*21+a*5));
      position.push(x,center[1]+r*Math.cos(a),center[2]+r*.93*Math.sin(a));
      alpha.push(fade);
      if(ring){
        const p=(ring-1)*TO+j,q=(ring-1)*TO+(j+1)%TO;
        if(sg>0)index.push(p,q,p+TO,q,q+TO,p+TO);
        else index.push(p,p+TO,q,q,p+TO,q+TO);
      }
    }
  }
  return {position,alpha,index,outlines,boca,entrada,bulbo,perfil,sinal:sg,lados:TO,guias:guides};
}
// Visual deformer only, upstream of the recorded mouth. No shifts in time
// or to the measured distal trace; the outward fan is not a replay result.
function secao(feixe,x){
  const {perfil,sinal}=feixe;
  let a=0,b=perfil.length-1;
  while(b-a>1){const i=(a+b)>>>1;if(sinal*(x-perfil[i].x)>=0)a=i;else b=i;}
  const p=perfil[a],q=perfil[b],t=Math.max(0,Math.min(1,(x-p.x)/(q.x-p.x)));
  return {y:lerp(p.y,q.y,t),z:lerp(p.z,q.z,t),r:lerp(p.r,q.r,t),f:lerp(p.f,q.f,t)};
}
export function saidaVisual(feixe,x,y,z){
  const d=feixe.sinal*(x-feixe.bulbo);
  if(d<=-3.3||d>=1.95)return [x,y,z];
  const c=secao(feixe,x);
  const abertura=1-.53*suave(-3.3,-1.7,d)*(1-suave(-1.0,1.65,d));
  return [x,lerp(c.y,y,abertura),lerp(c.z,z,abertura)];
}
// Positive outside the shared envelope. Sample the same angular ripple as
// the skin. No outlet fragment is composited inside the translucent bulb.
export function foraDoFeixe(feixe,x,y,z){
  const d=feixe.sinal*(x-feixe.bulbo),prox=feixe.sinal*(x-feixe.entrada);
  if(prox<0)return -.75;
  if(d>1.1)return 1.1;
  const c=secao(feixe,x),dy=y-c.y,dz=(z-c.z)/.93;
  const a=Math.atan2(dz,dy),f=c.f;
  const r=c.r*(1+.067*Math.sin(f*8+a*3)+.034*Math.cos(f*16-a*2)+.018*Math.sin(f*21+a*5));
  return Math.min(1.1,Math.max(d,(Math.hypot(dy,dz)-r)*.72));
}
export function larguraSaida(d,distal,radius){
  const raiz=(1-suave(.02,.94,d))*suave(-.18,-.015,d);
  const cpro=1-suave(-.48,.045,distal);
  return radius*(1+11*cpro)+.120*raiz;
}
// One lighting law for bulb, collars, Cpros and Upros. Shine on the surface,
// not an emissive white material suddenly starting at the branch.
const {shadow,body,light,peak}=luzCpro;
export const luzDaMembrana=`
  vec4 membrana(vec3 n,vec3 v){
    vec3 N=normalize(n);
    if(!gl_FrontFacing)N=-N;
    float rim=pow(1.-abs(dot(N,normalize(v))),2.4);
    float key=.25+.75*max(0.,dot(N,normalize(vec3(-.65,.8,.28))));
    vec3 c=mix(vec3(${shadow}),vec3(${body}),key)
      + rim*mix(vec3(${light}),vec3(${peak}),.18)*.54;
    return vec4(c,.78+.18*rim);
  }`;
export function materialFeixe(T,{brilho204=0}={}){
  return new T.ShaderMaterial({
    transparent:true,depthWrite:false,
    vertexShader:`attribute float aAlpha; varying float vAlpha; varying vec3 n,v;
      void main(){vAlpha=aAlpha;vec4 p=modelViewMatrix*vec4(position,1.); v=-p.xyz;
      n=normalMatrix*normal;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying float vAlpha; varying vec3 n,v;
      ${luzDaMembrana}
      void main(){gl_FragColor=membrana(n,v);
        float borda=pow(clamp(1.-abs(dot(normalize(n),normalize(v))),0.,1.),2.0);
        gl_FragColor.rgb+=vec3(.15,.58,.80)*borda*${brilho204.toFixed(4)};
        gl_FragColor.a*=vAlpha;}`
  });
}
