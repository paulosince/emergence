import {test} from 'node:test';
import assert from 'node:assert/strict';
import {aberturaLocal, abrirRamoPai} from './abertura-local.mjs';
import {validarCrescimento} from './crescimento-replay.js';

test('abertura na escala da junção, sem degrau, retorna ao caminho registrado',()=>{
 for(const e of [.002,.04,.3,.8]){
  const a=d=>aberturaLocal(d,e,3*e,2*e,7*e);
  assert.equal(a(0),0);
  assert(a(e/1000)/(e/1000)<.002);
  assert(a(e)>.7*e);
  assert(a(3*e)>a(e));
  assert.equal(a(7*e),0);
  assert.equal(a(-e),0);
 }
});
const pai=[[0,0,0,0],[1,1,0,0],[2,2,0,0]];
const esquerda=[[1,1,0,0],[2,1.25,.02,0],[4,3,.16,0]];
const direita=[[1,1,0,0],[2,1.25,-.02,0],[4,3,-.16,0]];
test('ramificações saem em lados próprios, sem mover pai, raiz ou destino',()=>{
 const s=abrirRamoPai(esquerda,pai,.025),t=abrirRamoPai(direita,pai,.025);
 assert.deepEqual(s.deslocar([1,0,0],0),[1,0,0]);
 assert.deepEqual(s.deslocar([3,.16,0],2),[3,.16,0]);
 const x=s.deslocar([1.1,.009,0],0,.4), y=t.deslocar([1.1,-.009,0],0,.4);
 assert(x[1]>.035&&y[1]<-.035);
 assert.equal(abrirRamoPai([[0,1,0,0]],pai,.025),null);
});
test('aceita descendentes explícitos e recusa origem não percorrida',()=>{
 const input={schema:"emergence.crescimento.v1", duration_ms:10, release:{radius_mm:1,expiry_ms:1,decay_ms:1}, focus_mm:[0,0,0],paths:[{points:pai}],releases:[],units:[]};
 assert.doesNotThrow(()=>validarCrescimento({...input,ramificacoes:[{pai:0,points:esquerda},{pai:1,points:[[2,1.25,.02,0],[3,1.25,.26,0]]}]}));
 assert.throws(()=>validarCrescimento({...input,ramificacoes:[{pai:0,points:[[0,1,0,0]]}]}),/origem já percorrida/);
 assert.throws(()=>validarCrescimento({...input,ramificacoes:[{pai:1,points:esquerda}]}),/pai anterior/);
});
