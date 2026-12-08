// The doses below are the official V18 visualization's band aggregates,
// not inferred spikes. The blue sound renderer remains a separate channel.
export const obrasV18=Object.freeze({
  bach:{titulo:"Bach · Tocata e Fuga",credito:"Ashtar Moïra · domínio público"},
  satie:{titulo:"Satie · Gymnopédie nº 1",credito:"Robin Alciatore · domínio público"},
  chaconne:{titulo:"Bach · Chaconne",credito:"Ben Goldstein · CC BY-SA 3.0"}
});
const base=id=>new URL("../toy-experiments/v18/borda/visual/"+id+"/",import.meta.url);
export function agregarV18(meta, grade, som){
  const {quadros:NF,quadro:FR,sub,dur,som_db_max:dbMax}=meta;
  if(!Number.isInteger(NF)||NF<1||!Number.isInteger(sub)||sub<1||![FR,dur,dbMax].every(x=>Number.isFinite(x)&&x>0))
    throw Error("Metadados V18 inválidos");
  if(grade.some(a=>a.length!==NF*64*sub)||som.some(a=>a.length!==NF*64))
    throw Error("O som e as incidências da V18 não têm a mesma duração");
  const CAN=new Uint8Array(NF*2), green=[new Float32Array(NF*64),new Float32Array(NF*64)];
  const p99=meta.verde_p99||255, power=Float64Array.from({length:256},(_,i)=>10**(i/255*dbMax/10));
  for(let ear=0;ear<2;ear++)for(let f=0;f<NF;f++){
    let total=0;
    for(let b=0;b<64;b++){
      const ix=f*64+b;
      const spl=som[ear][ix];
      if(spl>0)total+=power[spl];
      let sum=0;for(let j=0;j<sub;j++)sum+=grade[ear][ix*sub+j];
      const dose=Math.floor(sum/sub); // identical 64-band aggregate to V18
      green[ear][ix]=Math.min(1,dose/p99)**.85;
    }
    CAN[ear*NF+f]=Math.max(0,Math.min(255,Math.round(10*Math.log10(total+1e-9)/90*255)));
  }
  return {NF,FR,dur,green,CAN,som};
}
export async function lerTransducaoV18(id){
  if(!Object.hasOwn(obrasV18,id))throw Error("Obra V18 desconhecida");
  const root=base(id);
  async function get(name){
    const url=new URL(name,root),r=await fetch(url);
    if(!r.ok)throw Error("V18: "+name+" ("+r.status+")");
    return name.endsWith(".json")?r.json():new Uint8Array(await r.arrayBuffer());
  }
  const [meta,ge,gd,se,sd]=await Promise.all(["meta.json","grade-esq.bin","grade-dir.bin","som-esq.bin","som-dir.bin"].map(get));
  return {...agregarV18(meta,[ge,gd],[se,sd]),url:new URL("audio.mp3",root).href};
}
export function foraDaCabeca(x,y,z,head){
  return y<head.base||(x/head.x)**2+((y-head.cy)/head.y)**2+((z-head.cz)/head.z)**2>1;
}
export function luzCoclearV18(T,points,bandas){
  const uniform={value:new Float32Array(64)};
  const mat=points.material;
  mat.uniforms.faixasV18=uniform;
  mat.uniforms.verdeV18={value:new T.Color("#32f471")};
  points.geometry.setAttribute("faixaV18",new T.InstancedBufferAttribute(Float32Array.from(bandas),1));
  mat.vertexShader="attribute float faixaV18; uniform float faixasV18[64]; varying float verdeDose;\n"+
    mat.vertexShader.replace("void main(){","void main(){ verdeDose=faixasV18[int(faixaV18)];");
  mat.fragmentShader="varying float verdeDose; uniform vec3 verdeV18;\n"+
    mat.fragmentShader.replace("sombraUnidade(q, cor, ativa, vL)",
      "mix(sombraUnidade(q, cor, ativa, vL), sombraUnidade(q, cor, verdeV18, .88), verdeDose)");
  return uniform.value;
}
