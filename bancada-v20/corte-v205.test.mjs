import {test} from 'node:test';
import assert from 'node:assert/strict';
import {contornoOcupado,campoDosTrajetos} from './pele-adaptativa-v205.mjs';

for(const sinal of [1,-1])test('não cobre a cóclea: lado '+sinal,()=>{
 const trilhas=Array.from({length:24},(_,k)=>{
  const a=k*Math.PI/12;
  const xyz=Float32Array.from(Array.from({length:80},(_,i)=>{
   const x=i/4,r=x<4?4-.6*x:1;
   return [sinal*x,r*Math.cos(a),r*Math.sin(a)];
  }).flat());
  const tempos=Float32Array.from({length:80},(_,i)=>.05+i/10);
  return {xyz,tempos};
 });
 const reference=trilhas[0].xyz.slice();
 const m=contornoOcupado(campoDosTrajetos(trilhas,{sinal,entrada:sinal*4}));
 const xs=m.pos.filter((_,i)=>i%3===0).map(x=>x*sinal);
 assert(xs.length>100);
 assert(xs.every(x=>x>=4),'superfície invadiu a região da cóclea');
 assert(xs.some(x=>x>16),'não eliminou o restante do feixe');
 assert.deepEqual(trilhas[0].xyz,reference);
});