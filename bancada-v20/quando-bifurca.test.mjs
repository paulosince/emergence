import {test} from 'node:test';import assert from 'node:assert/strict';
import {nascimentoN,lotesUpro,pontaDaAbertura} from './quando-bifurca.mjs';
test('aguarda a quarta Cpro e abre apenas a corneta antes da frente',()=>{
 assert.equal(nascimentoN([3,1,5,.5],4),5);
 assert.equal(nascimentoN([1,2,3],4),Infinity);
 assert.equal(pontaDaAbertura(4.99,5,18,20,27),-Infinity);
 assert.equal(pontaDaAbertura(5,5,18,20,27),20.24);
 assert.equal(pontaDaAbertura(8,5,22,20,27),22);
});
test('quatro, depois cinco vizinhas; não repete Upros nem conta resto',()=>{
 const rows=Array.from({length:20},(_,ponto)=>({ponto,tempos:[.25*ponto]})).reverse();
 const l=lotesUpro(rows);
 assert.deepEqual(l.map(v=>v.limiar),[4,5,5,5]);
 assert.deepEqual(l.map(v=>v.tempo),[.75,2,3.25,4.5]);
 assert.equal(new Set(l.flatMap(g=>g.grupo.map(x=>x.ponto))).size,19);
 assert.equal(rows[0].ponto,19);
});
test('irmãs têm relógios independentes: as quatro de A não abrem B',()=>{
 const cedo=nascimentoN([.01,.03,.07,.08],4), tarde=nascimentoN([.7,.8,.9,1],4);
 assert(pontaDaAbertura(.1,cedo,1,2,4)>2);
 assert.equal(pontaDaAbertura(.1,tarde,1,2,4),-Infinity);
 assert(pontaDaAbertura(1,tarde,1,2,4)>2);
});