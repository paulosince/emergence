import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';
import {lerUprosVisuais} from './upros-visual.mjs';
import {parseCochlearReference,placeCochlea} from './geometria-coclear.js';
import {feixeCoclear} from './feixe-coclear.js';
import {eixosNucleo} from './ustr-iniciais.js';
const file=p=>readFileSync(new URL(p,import.meta.url));
const array=b=>b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength);
test('todas as origens coincidem com a cóclea e as saídas com o plano do atlas',()=>{
 const ref=parseCochlearReference(array(file('v19-origens.bin')));
 const atlas=JSON.parse(file('mapa-sdom.json'));
 const m=JSON.parse(file('v204-resultado/manifesto.json'));
 const [ra]=eixosNucleo(atlas.cn_reference_mm3),points=Array.from({length:64},()=>[]);
 for(let i=0;i<ref.n;i++)points[ref.bands[i]].push(i);
 for(const l of m.lados){
  const side=l.lado, xyz=placeCochlea(ref,atlas.cochleae_mm[side],side);
  const guides=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra);
  let maxOrigin=0,maxMouth=0,n=0,passed=0;
  for(const p of l.arquivos)for(const t of lerUprosVisuais(array(gunzipSync(file('v204-resultado/'+p.url))),l,p)){
   const i=points[t.faixa][t.ponto]*3;
   maxOrigin=Math.max(maxOrigin,Math.hypot(xyz[i]-t.xyz[0],xyz[i+1]-t.xyz[1],xyz[i+2]-t.xyz[2]));n++;
   if(t.saiu){maxMouth=Math.max(maxMouth,Math.abs(t.xyz.at(-3)-guides[t.faixa].points.at(-1)[0]));passed++;}
  }
  console.log(JSON.stringify({side,n,passed,maxOrigin_mm:maxOrigin,maxMouth_mm:maxMouth}));
  assert.equal(n,l.auditoria.nascidas);assert.equal(passed,l.auditoria.saidas);
  assert(maxOrigin<.001,'a origem não coincide com a cóclea no sistema de coordenadas do atlas');
  assert(maxMouth<.001,'a saída não coincide com o plano do Cpro registrado');
 }
});