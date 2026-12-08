import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {parseCochlearReference,placeCochlea,entradaCoclear,bordasEspiral} from "../bancada-v20/geometria-coclear.js";
const asset=n=>new URL("../bancada-v20/"+n,import.meta.url);
const buf=readFileSync(asset("v19-origens.bin"));
const ref=parseCochlearReference(buf.buffer.slice(buf.byteOffset,buf.byteOffset+buf.byteLength));
const {cochleae_mm,microphones_mm}=JSON.parse(readFileSync(asset("mapa-sdom.json"),"utf8"));
test("The V19-style split reaches every unchanged band on both sides",()=>{
  for(const [i,[x,y,z]] of microphones_mm.entries()){
    const mic=[x,z,-y], xyz=placeCochlea(ref,cochleae_mm[i],i);
    const e=entradaCoclear(xyz,ref.bands,mic,i?1:-1);
    assert.deepEqual(e.mic,mic);
    assert.equal(e.ends.length,64);
    assert.equal(e.controls.length,64);
    for(const [b,p] of e.ends.entries()){
      const sum=[0,0,0];let n=0;
      for(let k=0;k<ref.n;k++)if(ref.bands[k]===b){
        for(let j=0;j<3;j++)sum[j]+=xyz[k*3+j];n++;
      }
      assert.deepEqual(p,sum.map(v=>v/n));
      assert((i?1:-1)*(e.hub[0]-p[0])>=.599);
    }
    const [,ay,az]=cochleae_mm[i], edges=bordasEspiral(xyz,az,-ay);
    assert(edges.length>500);
    for(const [j,edge] of edges.entries()){
      assert.equal(edge.inner[0],edge.outer[0]);
      assert(j===0||edge.inner[0]>edges[j-1].inner[0]);
      assert(edge.hi>=edge.lo);
    }
  }
});
