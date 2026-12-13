import {test} from 'node:test';
import assert from 'node:assert/strict';
import {campoDosTrajetos,contornoOcupado} from './pele-adaptativa-v205.mjs';
const via=yz=>({xyz:Float32Array.from(yz.flatMap(([y,z],i)=>[i,y,z])),tempos:Float32Array.from(yz,(_,i)=>i+1)});
function secoes(g,worldX){
 const [nx,ny,nz]=g.n, i=Math.round((worldX-g.origem[0])/g.passo[0]);
 const memo=new Set();let k=0;
 for(let z=1;z<nz-1;z++)for(let y=1;y<ny-1;y++){
  const j=y+ny*z;
  if(memo.has(j)||g.field[i+nx*j]<g.iso)continue;
  k++;const queue=[j];memo.add(j);
  while(queue.length){const q=queue.pop();for(const d of [-1,1,-ny,ny]){
   const m=q+d;
   if(!memo.has(m)&&g.field[i+nx*m]>=g.iso){memo.add(m);queue.push(m);}
  }}
 }
 return k;
}

test('só separa quando há afastamento registrado; sem cota de divisões',()=>{
 const T=Array.from({length:8},(_,j)=>via(Array.from({length:21},(_,x)=>[(j-3.5)*Math.max(0,x-6)*.04,0])));
 const inicial=T[0].xyz.slice();const g=campoDosTrajetos(T);
 assert.equal(secoes(g,2),1);assert.equal(secoes(g,17),8);
 assert.deepEqual(T[0].xyz,inicial);
 const m=contornoOcupado(g);
 assert(m.pos.length>0);assert.equal(m.pos.length,m.normal.length);
 assert.equal(m.pos.length,3*m.time.length);
 assert(m.time.every(t=>Number.isFinite(t)&&t>=1&&t<=21));
});
test('linhas que nunca se afastam não ganham bifurcações',()=>{
 const g=campoDosTrajetos([via(Array.from({length:21},()=>[0,0])),via(Array.from({length:21},()=>[.005,.005]))]);
 assert.equal(secoes(g,4),1);assert.equal(secoes(g,15),1);
});
