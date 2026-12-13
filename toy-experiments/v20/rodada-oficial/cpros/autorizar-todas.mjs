// Vincula o alistamento das duas Utrds ao atlas existente, sem lista de
// faixas preferidas, seis origens iniciais, meta de nascimentos ou alvos.
import fs from "node:fs";
import path from "node:path";
import {gunzipSync} from "node:zlib";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
const [dir,input,output]=process.argv.slice(2);
if(!dir||!input||!output)throw Error("Uso: autorizar-todas.mjs ATLAS ALISTAMENTO.json.gz SAIDA.json");
const imp=f=>import(pathToFileURL(path.resolve(dir,f)).href);
const {parseCochlearReference,placeCochlea}=await imp("geometria-coclear.js");
const {feixeCoclear}=await imp("feixe-coclear.js");
const {eixosNucleo}=await imp("ustr-iniciais.js");
const arq=f=>fs.readFileSync(path.join(dir,f));
const base=arq("v19-origens.bin"), mapa=arq("mapa-sdom.json"), bruto=fs.readFileSync(input);
const sha=b=>createHash("sha256").update(b).digest("hex");
const data=JSON.parse(gunzipSync(bruto)),atlas=JSON.parse(mapa);
const ref=parseCochlearReference(base.buffer.slice(base.byteOffset,base.byteOffset+base.length));
const faixas=Array.from({length:64},()=>[]);
for(let i=0;i<ref.n;i++)faixas[ref.bands[i]].push(i);
if(data.schema!=="emergence.v20.alistamento-integral.v1"||data.taxa_hz!==48000
    ||!Number.isFinite(data.audio_s)||data.audio_s<=0
    ||data.origens?.length!==2||data.audit?.length!==2||data.mic_sha256?.length!==2
    ||!data.mic_sha256.every(s=>/^[a-f0-9]{64}$/.test(s))
    ||data.capacidade_por_faixa?.length!==64
    ||faixas.some((f,b)=>f.length!==data.capacidade_por_faixa[b]))
  throw Error("Alistamento e atlas incompatíveis");
const [ra]=eixosNucleo(atlas.cn_reference_mm3);
const cases=data.origens.flatMap((linhas,ear)=>{
  const xyz=placeCochlea(ref,atlas.cochleae_mm[ear],ear);
  const axes=feixeCoclear(ref,atlas.cochleae_mm[ear],atlas.nuclei_mm[ear],ear,ra);
  const pontos=Array.from({length:64},()=>new Map()), eventos=new Array(64).fill(0);
  for(const [b,p,t,m,n] of linhas){
    const i=faixas[b]?.[p];
    if(!Number.isInteger(i)||pontos[b].has(p)||!Number.isFinite(t)||t<0||t>=data.audio_s
        ||!Number.isFinite(m)||m<=0||!Number.isSafeInteger(n)||n<1)
      throw Error("Origem inexistente, duplicada ou sem primeira incidência positiva");
    pontos[b].set(p,[p,t,...xyz.subarray(i*3,i*3+3)]);eventos[b]+=n;
  }
  const a=data.audit[ear];
  if(a.pontos_ativos!==linhas.length||a.incidencias_totais!==eventos.reduce((s,v)=>s+v,0)
     ||pontos.some((p,i)=>p.size!==a.pontos_ativos_por_faixa[i]||eventos[i]!==a.incidencias_por_faixa[i]))
    throw Error("O alistamento perdeu, duplicou ou alterou origens");
  if(axes.length!==64||axes.some((g,i)=>g.band!==i))throw Error("Atlas não tem as 64 faixas por ouvido");
  return axes.map(({band,points})=>({ear,band,axis_mm:points,origins:[...pontos[band].values()]}));
});
fs.writeFileSync(output,JSON.stringify({
  schema:"emergence.v20.cpros-todas.v1",alistamento_sha256:sha(bruto),
  atlas_sha256:sha(mapa),origens_v19_sha256:sha(base),mic_sha256:data.mic_sha256,
  audit:data.audit,cases
}),{flag:"wx"});
console.log(JSON.stringify(data.audit.map(({pontos_ativos,incidencias_totais})=>({pontos_ativos,incidencias_totais}))));
