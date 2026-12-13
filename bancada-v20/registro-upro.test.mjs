import assert from 'node:assert/strict';
import fs from 'node:fs';
import {Readable} from 'node:stream';
import {createGunzip,gzipSync} from 'node:zlib';
import {pontosUpro,abrirRegistroUpro} from './registro-upro.mjs';
const source=process.argv[2];
const raw=Buffer.alloc(16+2*40);
raw.write('UPRO');raw.writeUInt32LE(1,4);raw.writeBigUInt64LE(2n,8);
raw.writeDoubleLE(3,16);raw.writeDoubleLE(4,24);raw.writeDoubleLE(5,32);raw.writeDoubleLE(1,40);
raw.writeDoubleLE(6,56);raw.writeDoubleLE(4,64);raw.writeDoubleLE(5,72);raw.writeDoubleLE(2,80);
const metrics={reference_mm:[0,2,3],ear_x_direction:-1,ear:1,pontos_registrados:2};
const bytes=Readable.toWeb(Readable.from(Array.from(raw,c=>Buffer.from([c]))));
let rows=[];
for await(const bloco of pontosUpro(bytes,metrics)){
  assert.equal(bloco.idx,rows.length);
  rows.push(...bloco.tempo_s);
  assert.deepEqual([...bloco.xyz], [rows.length===1?-.003:-.006,3.005,-2.004]);
}
assert.deepEqual(rows,[1,2]);
const truncated=Readable.toWeb(Readable.from([raw.subarray(0,-1)]));
await assert.rejects(async()=>{for await(const _ of pontosUpro(truncated,metrics)){}},/incompleto/);
for (const bytes of [raw,gzipSync(raw)]){
  const depack=await abrirRegistroUpro('data:application/octet-stream;base64,'+bytes.toString('base64'),metrics);
  let read=0;
  for await(const bloco of depack)read+=bloco.tempo_s.length;
  assert.equal(read,2);
}
if(source){
  const m=JSON.parse(fs.readFileSync(source+'.json')).metrics;
  const stream=Readable.toWeb(fs.createReadStream(source+'.upro.gz').pipe(createGunzip()));
  let n=0,births=0;
  for await(const x of pontosUpro(stream,m)){
    assert.equal(x.idx,n);
    for(let j=0;j<x.predecessor.length;j++)if(x.predecessor[j]===n+j)births++;
    n+=x.tempo_s.length;
  }
  assert.equal(n,m.pontos_registrados);
  assert.equal(births,m.bands.reduce((n,x)=>n+x.nascidas,0));
  console.log(n+' pontos e '+births+' nascimentos decodificados no eixo do atlas');
}
