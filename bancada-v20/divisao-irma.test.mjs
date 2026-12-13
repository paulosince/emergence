import {test} from 'node:test';
import assert from 'node:assert/strict';
import {repartirTampa,calibreNivel} from './divisao-irma.mjs';
for(const sinal of [-1,1])for(const quant of [2,3,4]){
 test(`${quant} saídas em ${sinal}: mesma espessura, sem janelas e abrem cedo`,()=>{
 const sides=49,raio=.44,raioIrmas=calibreNivel(.53,1);
 const arco=Array.from({length:sides},(_,j)=>[0,raio*Math.cos(j*2*Math.PI/sides),raio*Math.sin(j*2*Math.PI/sides)]);
 const paths=Array.from({length:quant},(_,j)=>[sinal*6,.6*Math.cos(j*2*Math.PI/quant),.6*Math.sin(j*2*Math.PI/quant)]);
 const out=repartirTampa({paths,sides,sinal,centro:[0,0,0],raio,raioIrmas,boca:6*sinal,firstCap:504,
 arco,normais:arco,centroAtras:[-.1*sinal,0,0],lerBoca:p=>p});
 const ids=out.flatMap(p=>p.triangulos).sort((a,b)=>a-b);
 assert.deepEqual(ids,Array.from({length:sides},(_,j)=>504+3*j));
 assert(out.every(p=>p.face.length===0&&p.raioFolha===raioIrmas));
 const gap=d=>Math.min(...out.map((p,i)=>{
  const a=p.visual(d*sinal,0,0),b=out[(i+1)%quant].visual(d*sinal,0,0);
  return Math.hypot(a[1]-b[1],a[2]-b[2]);
 }));
 assert(gap(.6)>gap(0)*2.2&&gap(.6)>2*raioIrmas);
 for(const p of out)assert.deepEqual(p.visual(...p.path),p.path);
 });
}
