// Presentation only. Shared by the V20.1–V20.5 replays.
import {placeCochlea,entradaCoclear} from "./geometria-coclear.js?v=espiral205";
import {luzCoclearV18} from "./transducao-v18.js?v=1";
export const usaCocleaV19=version=>/^v20\.[1-5]$/.test(version);
export function doseCoclear(green,ear,frame) {
  if(frame<0||!green?.[ear])return 0;
  let peak=0;
  for(let i=0;i<64;i++)peak=Math.max(peak,green[ear][frame*64+i]||0);
  return Math.min(1,peak);
}
export function criarCocleaV19(T,v,ref,coords,mic,side,perfil){
  // V19 uses unit markers and the existing fiosEspiral mesh. Only the atlas
  // translation/mirror is adapted; we use its band means and quadratic fan.
  const xyz=placeCochlea(ref,coords,side);
  const entrada=entradaCoclear(xyz,ref.bands,mic,side?1:-1);
  const [x,y,z]=coords;
  const hub=[entrada.ends.reduce((sum,q)=>sum+q[0],0)/64,z,-y];
  const eixo=side?-1:1;
  const central={...entrada,hub,ear:side,historico:true,
    ctrl:[(mic[0]+hub[0])/2,hub[1]-.5,mic[2]*.4+hub[2]*.6],
    controls:entrada.ends.map(q=>[hub[0]+.3*eixo,(hub[1]+q[1])*.5,(hub[2]+q[2])*.5])};
  const fio=v.fiosEspiral(Float32Array.from(entrada.ends.flat()),central);
  fio.name="V19 · Fio e leque das 64 faixas";
  const pontos=v.bolas(xyz,v.R_UN,1.6,v.cor("--ponto"),v.cor("--excit"));
  pontos.luz.fill(0);pontos.aLuz.needsUpdate=true;
  const leds=luzCoclearV18(T,pontos,ref.bands);
  const f=perfil.find(p=>(p.x-perfil[0].x)*eixo>=1.6)??perfil[0];
  const caminho=new T.QuadraticBezierCurve3(new T.Vector3(...hub),
    new T.Vector3((hub[0]+f.x)/2,hub[1],hub[2]),new T.Vector3(f.x,f.y,f.z));
  // A single narrow center lead on versions whose V20 envelope starts
  // later. 20.5 already has its own continuous mesh at the same hub.
  const uniao=new T.Mesh(new T.TubeGeometry(caminho,28,.044,8,false),
    new T.MeshBasicMaterial({color:0x7999ad,transparent:true,opacity:.68,depthWrite:false}));
  uniao.name="Eixo visual entre a espiral V19 e o feixe V20";
  const uDose={value:0};
  const luz=new T.Mesh(new T.PlaneGeometry(1.15,1.15),new T.ShaderMaterial({
    uniforms:{dose:uDose},transparent:true,depthWrite:false,blending:T.AdditiveBlending,
    vertexShader:`varying vec2 q; void main(){q=uv;vec4 c=modelViewMatrix*vec4(0.,0.,0.,1.);c.xy+=position.xy;gl_Position=projectionMatrix*c;}`,
    fragmentShader:`uniform float dose;varying vec2 q;void main(){float r=dot(q-.5,q-.5);float b=exp(-r*44.)*(1.-smoothstep(.15,.25,r));gl_FragColor=vec4(vec3(.61,.86,1.)*b*dose*1.8, b*dose);}`
  }));
  luz.name="V19 · Halo das incidências registradas";
  luz.position.set(...hub);luz.frustumCulled=false;luz.visible=false;
  return {pontos,fio,leds,hub,uniao,luz,dose(level){uDose.value=level;luz.visible=level>0;}};
}
