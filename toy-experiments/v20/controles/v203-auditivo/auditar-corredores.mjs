/* Extensão diagnóstica da geometria V20.3, não uma rodada PCRT.
 * Mede degenerescência se apenas trocarmos o seletor de 6 pelo conjunto integral. */
import fs from "node:fs";
import path from "node:path";
import {gunzipSync} from "node:zlib";
import {pathToFileURL} from "node:url";
const [dir,input]=process.argv.slice(2);
const load=f=>import(pathToFileURL(path.resolve(dir,f)).href);
const {parseCochlearReference,placeCochlea}=await load("geometria-coclear.js");
const {feixeCoclear,RAIO_CPRO_INTERNO_MM}=await load("feixe-coclear.js");
const {eixosNucleo}=await load("ustr-iniciais.js");
const bytes=fs.readFileSync(path.join(dir,"v19-origens.bin"));
const ref=parseCochlearReference(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength));
const atlas=JSON.parse(fs.readFileSync(path.join(dir,"mapa-sdom.json")));
const data=JSON.parse(gunzipSync(fs.readFileSync(input)));
const lookup=Array.from({length:64},()=>[]);
for(let j=0;j<ref.n;j++)lookup[ref.bands[j]].push(j);
if(lookup.some((a,b)=>a.length!==data.capacidade_por_faixa[b]))throw Error("Capacidade difere");
const [ra]=eixosNucleo(atlas.cn_reference_mm3);
const count3=(...arrays)=>Math.hypot(...arrays[0].map((d,i)=>d-arrays[1][i]));
const byEar=data.origens.map((rows,side)=>{
  const xyz=placeCochlea(ref,atlas.cochleae_mm[side],side);
  const guides=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra);
  const bands=new Map(guides.map(g=>[g.band,g.points.slice(1)]));
  if (bands.size!==64) throw Error("Número de Cpros inválido");
  const exits=new Map(); let noFimDoSom=0,tMin=Infinity,tMax=0;
  for(const [band,point,birth] of rows){
    const i=lookup[band][point], trail=bands.get(band);
    if (!Number.isInteger(i)||!trail?.length) throw Error("Origem sem referência");
    let last=Array.from(xyz.subarray(3*i,3*i+3)), mm=0;
    for(const p of trail){mm+=count3(p,last);last=p;}
    const at=birth+mm/.02/1e3; // mm/ms da V20.3; convertido para segundos.
    tMin=Math.min(tMin,at);tMax=Math.max(tMax,at);if(at<=data.audio_s)noFimDoSom++;
    const k=last.join(":");exits.set(k,(exits.get(k)??0)+1);
  }
  // Área no plano transversal: limite superior generoso, sem perder espaço em empacotamento.
  const diameterRefMM=.002;
  return {orelha:side,origens_com_incidencias:rows.length,saidas_distintas_no_modelo_reutilizado:exits.size,
    maior_multiplicidade_mesma_coordenada:Math.max(...exits.values()),fim_do_corredor_ate_fim_do_som:noFimDoSom,
    primeira_saida_s:tMin,ultima_saida_s:tMax,limite_superior_por_area:Math.floor((RAIO_CPRO_INTERNO_MM/(diameterRefMM/2))**2)};
});
console.log(JSON.stringify(byEar,null,2));
