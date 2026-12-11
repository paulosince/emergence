import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';
import {strict as assert} from 'node:assert';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {validarCrescimento} from '../bancada-v20/crescimento-replay.js';
const read=name=>readFileSync(new URL('../bancada-v20/'+name,import.meta.url));
const manifest=JSON.parse(gunzipSync(read('v203r1-auditivo.json.gz')));
const samples=Buffer.concat(Array.from({length:manifest.release_parts},(_,i)=>gunzipSync(read(`v203r1-sinais-${i}.bin.gz`))));
const releases=Array.from({length:samples.length/40},(_,i)=>Array.from({length:5},(_,j)=>samples.readDoubleLE(i*40+j*8)));
const sumFor=(run,kind)=>run.eventos_locais.filter(x=>x[1]===kind).length;

test('V20.3: both controls use the same recorded presentation and clock',()=>{
  const [a,b]=Object.values(manifest.cases);
  assert.equal(releases.length,131257);
  assert.equal(releases.length,manifest.release_count);
  assert.deepEqual(a.meta,b.meta);
  assert.equal(a.meta.source_fade_s,3);
  assert.equal(a.audio_s,60.1);
  assert.deepEqual(a.ear_deposits,[65662,65595]);
  assert.deepEqual(a.ear_upros,[6,6]);
  assert.equal(a.guiamento,true);assert.equal(b.guiamento,false);
  assert.equal(a.auditoria.model_sha256,createHash('sha256').update(
    readFileSync(new URL('../toy-experiments/v20/controles/v203-auditivo/rodar.py',import.meta.url))).digest('hex'));
  for(const c of [a,b]){
    assert.equal(c.releases.length,108);
    validarCrescimento({...c,releases:releases.concat(c.releases)});
    assert.equal(c.its_detected,3);
    assert.equal(c.units.length,3);
    assert.equal(c.criacao.length,c.units.length);
    assert.equal(sumFor(c,'contato'),0);
    assert.equal(sumFor(c,'aceite'),0);
    assert.equal(c.chegadas_uint.length,0);
    assert.ok(c.auditoria.closest_gap_um>100*c.auditoria.max_local_growth_um);
  }
});
test('V20.3: rendered buds start inside their recorded parent, then move and grow',()=>{
  for(const c of Object.values(manifest.cases))for(const [i,e] of c.criacao.entries()){
    const [initial,last]=[e.quadros[0],e.quadros.at(-1)];
    const displacement=q=>Math.hypot(...q.slice(1,4).map((v,k)=>v-e.ustr[k]));
    assert.equal(initial[0],c.units[i][0]);
    assert.ok(displacement(initial)+initial[4]<.00336);
    assert.deepEqual(last.slice(1,4),c.units[i].slice(1));
    assert.equal(last[4],.032);
    for(const x of e.quadros)if(x[4]>.003)assert.ok(displacement(x)-.003>.01165);
    assert.ok(e.quadros.some((x,j)=>j>0&&displacement(x)>displacement(e.quadros[j-1])&&x[4]>e.quadros[j-1][4]&&x[4]<.032));
  }
});
