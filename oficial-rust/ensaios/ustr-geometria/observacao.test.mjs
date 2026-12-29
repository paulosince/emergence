import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { lerGeometriaUstr } from "../../interface/ustr-geometria.mjs";
const rows=readFileSync(process.argv[2],"utf8").trimEnd().split("\n").map(JSON.parse);
assert.equal(rows.length,1024);
let tips=0;
for(const record of rows){
  // A origem de visualização fica perto da cena, mas o estado do backend
  // retém as posições absolutas (algumas acima de 2^53).
  const origin=record.centro_pm.map(BigInt);
  const a=lerGeometriaUstr(record,origin);
  assert.equal(a.id,BigInt(record.ustr_id));
  assert.deepEqual(a.centroPm,origin);
  assert.deepEqual(a.centroUm,[0,0,0]);
  assert.equal(a.protuberancias.length,record.protuberancias.length);
  assert.deepEqual(a,lerGeometriaUstr(record,origin));
  for(let k=0;k<a.protuberancias.length;k++){
    const p=a.protuberancias[k],r=record.protuberancias[k];
    assert.equal(p.id,BigInt(r.id));
    assert.deepEqual(p.pontaPm,r.ponta_pm.map(BigInt));
    assert.deepEqual(p.pontaUm,r.ponta_pm.map((v,i)=>Number(BigInt(v)-origin[i])/1_000_000));
    assert.equal(p.baseRaioUm,0.8);assert.equal(p.pontaRaioUm,0.125);
    tips++;
  }
}
assert.throws(()=>lerGeometriaUstr({...rows[0],schema:"unknown"},[0n,0n,0n]));
assert.throws(()=>lerGeometriaUstr(rows[0],[0n,0n,0n]));
console.log("USTR_FRONTEND units="+rows.length+" tips="+tips+" exact_ids_positions=ok reproducible=ok");
