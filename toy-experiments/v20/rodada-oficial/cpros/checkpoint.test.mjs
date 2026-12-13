import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import {join} from 'node:path';
import {Checkpoint} from './checkpoint.mjs';
import {trial} from './rodar.mjs';
const byte=s=>Buffer.concat([...s.binary()]);
const axis=(h)=>Array.from({length:19},(_,i)=>[i*.013,h+.00023*Math.sin(i/9),0]);
test('retomar conserva os bytes, os empates, recusas, a auditoria e o corte final',()=>{
  const base=fs.mkdtempSync(join(os.tmpdir(),'cpro-resume-'));
  try{
    const path=join(base,'esq'), cs=[
      {ear:0,band:0,axis_mm:axis(0),origins:[[0,0,.003,0,0],[1,0,.006,.003,0],[2,0,.006,.003,.001]]},
      {ear:0,band:1,axis_mm:axis(.011),origins:[[0,0,.007,.011,.002],[1,0,.006,.011,.005],[2,.0001,.008,.013,0]]}
    ];
    const full=trial(cs,{step:20,limit:-1});let saved=null,iterations=0;
    do{
      saved=trial(cs,{step:20,limit:-1,maxPassos:17,checkpoint:new Checkpoint(path,'teste')});
      assert(++iterations<80);
      if(!saved)fs.appendFileSync(path+'.segmentos',Buffer.alloc(33)); // interrupção antes do commit em disco
    }while(!saved);
    assert.deepEqual(byte(saved.store),byte(full.store));
    assert.deepEqual({...saved,store:null},{...full,store:null});
    assert(saved.bands.some(b=>b.cruzaram>0));
    assert.throws(()=>new Checkpoint(path,'outra'),/outra entrada/);
  }finally{fs.rmSync(base,{recursive:true,force:true});}
});
