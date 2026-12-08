import test from "node:test";
import assert from "node:assert/strict";
import {indexarTerritorios,RAIO_TERRITORIAL_USTR_MM as R} from "../bancada-v20/contatos-ustr.js";
function keyed(points, r){
  const found=[];
  const a=Float64Array.from(points.flat()),index=indexarTerritorios(a,r);
  points.forEach((_,i)=>index.contatos(i,j=>found.push(i+":"+j)));
  assert.equal(new Set(found).size,found.length);
  return found.sort();
}
test("contato é local, inclui tangência e não depende do lado da célula do índice",()=>{
  assert.equal(R,.060);
  assert.deepEqual(keyed([[-.125,0,0],[0,0,0],[.12500001,0,0]],.0625),["0:1"]);
  assert.deepEqual(keyed([[0,0,0],[.12,0,0],[0,0,.121]],R),["0:1"]);
});
test("o índice espacial retorna os mesmos pares que a busca exaustiva",()=>{
  const p=Array.from({length:155},(_,i)=>[Math.sin(i*31)*.72,Math.cos(i*13)*.21,Math.sin(i*17)*.31]);
  const expected=[];
  for(let i=0;i<p.length;i++)for(let j=i+1;j<p.length;j++){
    if(p[i].reduce((s,v,k)=>s+(v-p[j][k])**2,0)<=(2*R)**2)expected.push(i+":"+j);
  }
  assert.deepEqual(keyed(p,R),expected.sort());
});
