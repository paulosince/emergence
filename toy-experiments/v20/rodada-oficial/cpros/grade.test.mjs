import {test} from 'node:test';
import assert from 'node:assert/strict';
import {Grade} from './grade.mjs';
const chave=(x,y,z)=>x*2**34+y*2**17+z;
test('grade mantém ordem, limites assinados, chaves e vizinhanças',()=>{
  const g=new Grade(), ref=new Map();
  for(let i=0;i<140000;i++){
    const k=chave(i%2-1, ((i%172271)*8387)%131072-65536,((i%119819)*7699)%131072-65536);
    if(!ref.has(k))ref.set(k,[]);
    ref.get(k).push(i);g.adicionar(k,i);
    if(i%13===0){ref.get(k).push(i+400000);g.adicionar(k,i+400000);}
  }
  for(const x of [-65536,65535]) for(const y of [-65536,65535]) for(const z of [-65536,65535]){
    const k=chave(x,y,z);ref.set(k,[42,43]);g.adicionar(k,42);g.adicionar(k,43);
  }
  for(const [k,arr] of ref){const s=new Set();g.coletar(k,s);assert.deepEqual([...s],arr);}
  const s=new Set();g.coletar(chave(55,0,0),s);assert.equal(s.size,0);
});
