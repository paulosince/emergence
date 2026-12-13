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
  const position=[],alpha=[],index=[],outlines=[[],[]];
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
  return {position,alpha,index,outlines,boca,entrada,bulbo};
}
// The profile of each occupied outlet lives on the recorded Upro path.
// d is relative to the end of the common bulb; distal is relative to the
// recorded Cpro mouth. Trimming to the actual tip keeps each visible extent
// independent. Neither taper changes the geometry used by the experiment.
export function aspectoSaidaCpro(distal,proximal=Infinity,d=distal+RECUO_BULBO_MM){
  const aberto=suave(-.87,-.30,d);
  const pescoço=1-suave(-.32,.88,d);
  const transicao=1-suave(-.48,.045,distal);
  return {
    brilho:Math.max(1-suave(-.45,.55,proximal),aberto),
    largura:1+aberto*transicao*(10+17*pescoço)
  };
}
export function materialFeixe(T){
  const {shadow,body,light,peak}=luzCpro;
  return new T.ShaderMaterial({
    transparent:true,depthWrite:false,side:T.DoubleSide,
    uniforms:{},
    vertexShader:`attribute float aAlpha; varying float vAlpha; varying vec3 n,v;
      void main(){vAlpha=aAlpha;vec4 p=modelViewMatrix*vec4(position,1.); v=-p.xyz;
      n=normalMatrix*normal;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying float vAlpha; varying vec3 n,v;
      void main(){
        vec3 N=normalize(n);
        if(!gl_FrontFacing)N=-N;
        float rim=pow(1.-abs(dot(N,normalize(v))),2.4);
        float light=clamp(.25+.75*max(0.,dot(N,normalize(vec3(-.65,.8,.28)))),0.,1.);
        vec3 c=mix(vec3(${shadow}),vec3(${body}),light)
          + rim*mix(vec3(${light}),vec3(${peak}),.18)*.43;
        gl_FragColor=vec4(c,vAlpha*(.51+.29*rim)*(gl_FrontFacing?1.:.36));
      }`
  });
}
