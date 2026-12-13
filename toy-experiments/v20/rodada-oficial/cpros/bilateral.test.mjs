import {test} from 'node:test';
import assert from 'node:assert/strict';
import {sincronizar,provarCorredores,etapasCpro} from './rodar-bilateral.mjs';
import {trial} from './rodar.mjs';
function* eventos(lado,seq,gravados){for(const t of seq){yield t;gravados.push([t,lado]);}yield Infinity;return 'fim';}
test('Intercala pelo relógio comum, preserva eventos empatados e audita só ao fim do crescimento',()=>{
 const g=[],f=[eventos(0,[.08,.1,.1,.3],g),eventos(1,[.07,.1,.2],g)];
 assert.deepEqual(sincronizar(f),{eventos:[4,3],primeiro:.07,ultimo:.3,instantesCompartilhados:1});
 assert.deepEqual(g.map(a=>a[0]),[.07,.08,.1,.1,.1,.2,.3]);assert(f.every(x=>x.next().value==='fim'));
});
test('A fila intercalada preserva trajetos isolados quando os corredores são disjuntos',()=>{
 const cs=[0,1].map(ear=>{const x=ear?2:-2,d=ear?-1:1;
 return [{ear,band:0,axis_mm:Array.from({length:16},(_,i)=>[x+d*i*.015,0,0]),
 origins:[[0,ear*.0001,x,0,0],[1,0,x,.003,0]]}];});
 assert(provarCorredores(cs).folga_x_mm>.002);
 assert.throws(()=>provarCorredores([cs[0],cs[0]]),/podem se tocar/);
 const g=cs.map(c=>etapasCpro(c,{step:20,limit:-1}));sincronizar(g);
 for(const [i,f] of g.entries()){
   const a=trial(cs[i],{step:20,limit:-1}),b=f.next().value;
   assert.deepEqual({...a,store:null},{...b,store:null});
   assert(Buffer.concat([...a.store.binary()]).equals(Buffer.concat([...b.store.binary()])));
 }
});
