// Extrai a seção perpendicular à saída e as origens reais; sem atribuir destinos.
import fs from 'node:fs';
import path from 'node:path';
import {gunzipSync} from 'node:zlib';
import {pathToFileURL} from 'node:url';
const [dir,input]=process.argv.slice(2);
const imp=f=>import(pathToFileURL(path.resolve(dir,f)));
const {parseCochlearReference,placeCochlea}=await imp('geometria-coclear.js');
const {feixeCoclear}=await imp('feixe-coclear.js');
const {eixosNucleo}=await imp('ustr-iniciais.js');
const b=fs.readFileSync(path.join(dir,'v19-origens.bin'));
const ref=parseCochlearReference(b.buffer.slice(b.byteOffset,b.byteOffset+b.length));
const atlas=JSON.parse(fs.readFileSync(path.join(dir,'mapa-sdom.json')));
const data=JSON.parse(gunzipSync(fs.readFileSync(input)));
const [ra]=eixosNucleo(atlas.cn_reference_mm3);
const indices=Array.from({length:64},()=>[]);
for(let i=0;i<ref.n;i++) indices[ref.bands[i]].push(i);
if(indices.some((row,i)=>row.length!==data.capacidade_por_faixa[i])) throw Error('Capacidade não confere');
const sections=data.origens.flatMap((rows,ear)=>{
  const geo=placeCochlea(ref,atlas.cochleae_mm[ear],ear);
  const guides=feixeCoclear(ref,atlas.cochleae_mm[ear],atlas.nuclei_mm[ear],ear,ra);
  const bands=Array.from({length:64},()=>[]);
  for(const [band,p,t] of rows) {
    const i=indices[band][p]; if(!Number.isInteger(i)) throw Error('Origem inválida');
    bands[band].push({p,t,xyz:Array.from(geo.subarray(3*i,3*i+3))});
  }
  return guides.filter(g=>bands[g.band].length).map(g=>{
    return {ear,band:g.band,first_shared_mm:g.points[1],axis_mm:g.points,
      origins:bands[g.band].map(({p,t,xyz})=>[p,t,...xyz])};
  });
});
console.log(JSON.stringify(sections));
