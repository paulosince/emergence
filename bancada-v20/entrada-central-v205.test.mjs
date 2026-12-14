import {test} from "node:test";import assert from "node:assert/strict";import {readFileSync} from "node:fs";
import {parseCochlearReference,placeCochlea,entradaCoclear,entradaPeloEixo} from "./geometria-coclear.js";
test("cabo central atravessa o eixo e preserva as 64 pontas em ambos os lados",()=>{
 const f=p=>readFileSync(new URL(p,import.meta.url)),b=f("v19-origens.bin");
 const ref=parseCochlearReference(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)),a=JSON.parse(f("mapa-sdom.json"));
 for(let i=0;i<2;i++){
  const w=([x,y,z])=>[x,z,-y],center=w(a.cochleae_mm[i]),mic=w(a.microphones_mm[i]);
  const orig=entradaCoclear(placeCochlea(ref,a.cochleae_mm[i],i),ref.bands,mic,i?1:-1);
  const nova=entradaPeloEixo(orig,center);
  assert.deepEqual(nova.mic,mic);assert.deepEqual(nova.ends,orig.ends);
  assert.equal(nova.ends.length,64);
  assert.deepEqual(nova.hub.slice(1),center.slice(1));
  assert(nova.hub[0]>Math.min(...nova.ends.map(p=>p[0]))&&nova.hub[0]<Math.max(...nova.ends.map(p=>p[0])));
  console.log(JSON.stringify({lado:i,distancia_ate_centro_mm:Math.hypot(...mic.map((p,j)=>p-center[j])),ramais:nova.ends.length}));
 }
});