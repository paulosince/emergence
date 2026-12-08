import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {feixeCoclear} from "../bancada-v20/feixe-coclear.js";
import {parseCochlearReference,placeCochlea} from "../bancada-v20/geometria-coclear.js";
import {eixosNucleo} from "../bancada-v20/ustr-iniciais.js";

const asset=n=>new URL("../bancada-v20/"+n,import.meta.url);
const bin=readFileSync(asset("v19-origens.bin"));
const ref=parseCochlearReference(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength));
const atlas=JSON.parse(readFileSync(asset("mapa-sdom.json"),"utf8"));

test("each ear shows 64 continuous guides rooted in points of their own band, outside the nucleus",()=>{
  const [rx]=eixosNucleo(atlas.cn_reference_mm3);
  for(let ear=0;ear<2;ear++){
    const c=atlas.cochleae_mm[ear],n=atlas.nuclei_mm[ear],sign=ear===0?1:-1;
    const guides=feixeCoclear(ref,c,n,ear,rx);
    const xyz=placeCochlea(ref,c,ear);
    const sources=Array.from({length:64},()=>new Set());
    for(let i=0;i<ref.n;i++)sources[ref.bands[i]].add(xyz.subarray(3*i,3*i+3).join(","));
    assert.deepEqual(guides.map(g=>g.band),Array.from({length:64},(_,i)=>i));
    for(const {band,points} of guides){
      assert(sources[band].has(points[0].join(",")));
      assert(points.every((p,i)=>p.every(Number.isFinite)&&(!i||sign*(p[0]-points[i-1][0])>=0)));
      const end=points.at(-1);
      assert(Math.abs(end[0]-n[0]+sign*(rx+.25))<1e-9);
    }
  }
});
