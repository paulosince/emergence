import {readFileSync} from "node:fs";
import {gunzipSync} from "node:zlib";
import {test} from "node:test";
import {strict as assert} from "node:assert";
import {intervaloVisualUpro} from "../bancada-v20/crescimento-replay.js";
const read = p => readFileSync(new URL("../bancada-v20/"+p,import.meta.url));
const trace=JSON.parse(gunzipSync(read("v203r1-auditivo.json.gz")));
const ler=(rows,t)=>{
  const k=intervaloVisualUpro(rows,t);
  if(!k)return null;
  const a=rows[k.i].slice(1),b=rows[k.i+1]?.slice(1)??a;
  return a.map((x,j)=>x+(b[j]-x)*k.frac);
};
test("V20.3: at 0:15 each visible Upro advances between samples without changing the clock",()=>{
  for(const run of Object.values(trace.cases))for(const {points} of run.paths){
    const a=intervaloVisualUpro(points,15000), b=intervaloVisualUpro(points,15100);
    assert.equal(a.i,b.i); // the old viewer left the tip frozen for both frames
    assert.notDeepEqual(ler(points,15000),ler(points,15100));
    const before=ler(points,15000),after=ler(points,15100);
    const microns=Math.hypot(...before.map((x,j)=>x-after[j]))*1000;
    assert.ok(Math.abs(microns-(6.25/600))<1e-6);
    assert.equal(ler(points,points[0][0]-1),null);
    assert.deepEqual(ler(points,run.duration_ms+1),points.at(-1).slice(1));
  }
});
test("V20.3: interpolation does not invent motion in a hold or skip a waypoint",()=>{
  const rows=[[1,0,0,0],[5,1,0,0],[9,1,0,0],[11,1,1,0]];
  assert.deepEqual(ler(rows,3),[.5,0,0]);
  assert.deepEqual(ler(rows,8),[1,0,0]);
  assert.deepEqual(ler(rows,9),[1,0,0]);
  assert.deepEqual(ler(rows,10),[1,.5,0]);
});
test("the official atlas has no pre-drawn Cpro shell, in 3D or in projection",()=>{
  for(const name of ["mapa-sdom.js","mapa-sdom-2d.js"])
    assert.doesNotMatch(String(read(name)),/malhaCpros|feixeCoclear|anelCpro|cproLayer/);
  assert.match(String(read("replay.js")),/cabos:true/); // mic → cochlea is separate
});
