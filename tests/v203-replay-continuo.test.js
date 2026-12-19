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

test("organic fascicle is one continuous skin per ear and only recorded exits match the collar",async()=>{
  const {envelopeCpro,foraDoFeixe,larguraSaida,saidaVisual,luzCpro}=await import("../bancada-v20/feixe-organico.js");
  const {parseCochlearReference}=await import("../bancada-v20/geometria-coclear.js");
  const {eixosNucleo}=await import("../bancada-v20/ustr-iniciais.js");
  const bin=read("v19-origens.bin");
  const ref=parseCochlearReference(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength));
  const map=JSON.parse(read("mapa-sdom.json"));
  const [ra]=eixosNucleo(map.cn_reference_mm3);
  for(let i=0;i<2;i++){
    const f=envelopeCpro(ref,map.cochleae_mm[i],map.nuclei_mm[i],i,ra);
    assert(f.position.every(Number.isFinite));
    assert.equal(f.position.length/3,f.alpha.length);
    assert.equal((f.alpha.length-1)%32,0);
    assert.equal(f.index.length,(f.alpha.length-33)*6+32*3);
    assert.equal(f.alpha[0],0);
    assert(f.alpha.at(-1)>.8);
    assert(Math.abs(Math.abs(f.boca-f.bulbo)-2.55)<1e-9);
    assert.equal(f.position.at(-3),f.bulbo);
    assert.equal(f.index.filter(v=>v===f.alpha.length-1).length,32);
    assert.deepEqual(f.outlines[0].at(-1),f.outlines[1].at(-1));
    for(const p of Object.values(trace.cases)[0].paths.filter(p=>p.side===i)){
      const q = p.points.find((r,j)=>j&&r[0]-p.points[j-1][0]>100);
      assert(Math.abs(q[1]-f.boca)<.001);
      const distal=p.points.at(-1).slice(1);
      assert.deepEqual(saidaVisual(f,...distal),distal);
      assert(foraDoFeixe(f,...distal)>0);
    }
    // A pele contínua usa distância assinada para ocultar a parte interna.
    const centro=f.perfil[Math.floor(f.perfil.length*.8)];
    assert(foraDoFeixe(f,centro.x,centro.y,centro.z)<0);
  }
  const raio=.0022;
  const base=larguraSaida(0,-2.55,raio);
  const meio=larguraSaida(.5,-1.5,raio);
  const ponta=larguraSaida(.94,-.05,raio);
  assert(base>meio && meio>ponta && ponta>raio);
  assert.equal(larguraSaida(1.1,.10,raio),raio);
  assert(luzCpro.light[2]>luzCpro.light[1]&&luzCpro.light[1]>luzCpro.light[0]);
});
