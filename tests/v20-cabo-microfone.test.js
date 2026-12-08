import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {parseCochlearReference,placeCochlea,caboMicrofone,amostrarCabo} from "../bancada-v20/geometria-coclear.js";
const asset=n=>new URL("../bancada-v20/"+n,import.meta.url);
const buf=readFileSync(asset("v19-origens.bin"));
const ref=parseCochlearReference(buf.buffer.slice(buf.byteOffset,buf.byteOffset+buf.byteLength));
const {cochleae_mm,microphones_mm}=JSON.parse(readFileSync(asset("mapa-sdom.json"),"utf8"));
test("Both microphone leads end at a point in their own basal band",()=>{
  for(const [i,[x,y,z]] of microphones_mm.entries()){
    const mic=[x,z,-y],xyz=placeCochlea(ref,cochleae_mm[i],i);
    const line=amostrarCabo(caboMicrofone(xyz,ref.bands,mic));
    assert.deepEqual(line[0],mic);
    const end=line.at(-1), side=i?1:-1;
    assert(line.every((p,j)=>!j||side*(p[0]-line[j-1][0])<0));
    assert(ref.bands.some((b,k)=>b===63&&end.every((p,j)=>p===xyz[3*k+j])));
    assert(Math.abs(end[0]-mic[0])>5&&Math.abs(end[0]-mic[0])<10);
  }
});
