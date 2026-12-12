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
const [ra,rb,rc]=eixosNucleo(atlas.cn_reference_mm3);
const count3=(...arrays)=>Math.hypot(...arrays[0].map((d,i)=>d-arrays[1][i]));
const byEar=data.origens.map((rows,side)=>{
  const xyz=placeCochlea(ref,atlas.cochleae_mm[side],side);
  const guides=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra);
  const bands=new Map(guides.map(g=>[g.band,g.points.slice(1)]));
  if (bands.size!==64) throw Error("Número de Cpros inválido");
  const exits=new Map(); let noFimDoSom=0,tMin=Infinity,tMax=0;
  const [cx,cy,cz]=atlas.nuclei_mm[side], sg=side===0?1:-1;
  let firstEntry=Infinity,lastEntry=0,ae=0, misses=0,minSlack=Infinity,minSensorSlack=Infinity;
  // Upper bound: last pulse at audio end, and travel by the exact, already
  // grown route to a static location plus the legacy 2-ms field lifetime.
  const conduction=.3; // mm/ms
  const approach=.00625/60000; // mm/ms
  const cpro=.02; // mm/ms
  const tAudioMs=data.audio_s*1000;
  for(const [band,point,birth] of rows){
    const i=lookup[band][point], trail=bands.get(band);
    if (!Number.isInteger(i)||!trail?.length) throw Error("Origem sem referência");
    let last=Array.from(xyz.subarray(3*i,3*i+3)), mm=0;
    for(const p of trail){mm+=count3(p,last);last=p;}
    const at=birth+mm/cpro/1e3; // mm/ms da V20.3; convertido para segundos.
    // The nuclei are disjoint and lie on opposite sides of x=0. Before
    // any tip sees a sensor, its x must enter the widest lateral range of its
    // own nucleus expanded by the sensor and glutamate reach. This ignores all
    // other coordinates, giving an optimistic lower bound for sensing.
    const lateralX=cx-sg*ra;
    if(Math.sign(lateralX)!==Math.sign(last[0])||
       trail.some(p=>sg*(p[0]-last[0])>1e-12))throw Error("Pré-condição da cota");
    const necessary=Math.max(0,sg*(lateralX-last[0])-(.06+.04));
    const tSensorMin=at*1000+necessary/approach;
    minSensorSlack=Math.min(minSensorSlack,tSensorMin-tAudioMs-(mm+necessary)/conduction-2);
    const lateral=1-((last[1]-cz)/rc)**2-((last[2]+cy)/rb)**2;
    if(lateral<=0){misses++;continue;}
    const edge=cx-sg*ra*Math.sqrt(lateral);
    const horizontal=sg*(edge-last[0]);
    if(horizontal<0)throw Error("Orientação incompatível");
    const entry=at*1000+horizontal/approach;
    firstEntry=Math.min(firstEntry,entry); lastEntry=Math.max(lastEntry,entry);
    if(entry<=tAudioMs)ae++;
    const upperBound=tAudioMs+(mm+horizontal)/conduction+2;
    minSlack=Math.min(minSlack,entry-upperBound);
    tMin=Math.min(tMin,at);tMax=Math.max(tMax,at);if(at<=data.audio_s)noFimDoSom++;
    const k=last.join(":");exits.set(k,(exits.get(k)??0)+1);
  }
  // Área no plano transversal: limite superior generoso, sem perder espaço em empacotamento.
  const diameterRefMM=.002;
  return {orelha:side,origens_com_incidencias:rows.length,saidas_distintas_no_modelo_reutilizado:exits.size,
    maior_multiplicidade_mesma_coordenada:Math.max(...exits.values()),fim_do_corredor_ate_fim_do_som:noFimDoSom,
    primeira_saida_s:tMin,ultima_saida_s:tMax,
    pontos_fora_do_perfil_previsto_do_nucleo:misses,
    chega_ao_limite_do_nucleo_durante_o_som:ae,
    intervalo_chegada_no_limite_do_nucleo_min:[firstEntry/60000,lastEntry/60000],
    atraso_minimo_apos_pulso_acustico_mais_tardio_min:minSlack/60000,
    atraso_inferior_ate_sensor_apos_audio_min:minSensorSlack/60000,
    limite_superior_por_area:Math.floor((RAIO_CPRO_INTERNO_MM/(diameterRefMM/2))**2)};
});
console.log(JSON.stringify(byEar,null,2));
