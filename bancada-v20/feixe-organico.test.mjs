import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';
import {eixosNucleo} from './ustr-iniciais.js';
import {parseCochlearReference} from './geometria-coclear.js';
import {envelopeCpro,saidaVisual,foraDoFeixe,larguraSaida} from './feixe-organico.js';

const file=n=>readFileSync(new URL(n,import.meta.url));
const atlas=JSON.parse(file('mapa-sdom.json'));
const raw=file('v19-origens.bin');
const ref=parseCochlearReference(raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength));
const traces=JSON.parse(gunzipSync(file('v203r1-auditivo.json.gz'))).cases;
const mediaDist=ps=>{
  let soma=0,n=0;
  for(let i=1;i<ps.length;i++)for(let j=0;j<i;j++){
    soma+=Math.hypot(ps[i][1]-ps[j][1],ps[i][2]-ps[j][2]);n++;
  }
  return soma/n;
};
for(const [name,r] of Object.entries(traces))for(const side of [0,1]){
  test(`${name} · lado ${side}: saída abre o leque sem deslocar a Upro distal`,()=>{
    const f=envelopeCpro(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,eixosNucleo(atlas.cn_reference_mm3)[0]);
    const caminhos=r.paths.filter(p=>p.side===side);
    assert.equal(caminhos.length,6);
    const distancias=[-.65,0,.65,1.7].map(d=>mediaDist(caminhos.map(({points})=>{
      const x=f.bulbo+d*f.sinal;
      const n=points.findIndex(p=>(p[1]-x)*f.sinal>=0);
      const [a,b]=points.slice(n-1,n+1),t=(x-a[1])/(b[1]-a[1]);
      return saidaVisual(f,x,a[2]+t*(b[2]-a[2]),a[3]+t*(b[3]-a[3]));
    })));
    assert.ok(distancias.every((v,i)=>!i||v>distancias[i-1]));
    for(const {points} of caminhos){
      const distal=points.at(-1).slice(1);
      assert.deepEqual(saidaVisual(f,...distal),distal);
      assert.ok(foraDoFeixe(f,...distal)>0);
    }
    const c=f.perfil[Math.floor(f.perfil.length*.8)];
    assert.ok(foraDoFeixe(f,c.x,c.y,c.z)<0);
    assert.ok(larguraSaida(0,-2.55,.0022)>larguraSaida(.94,-1.61,.0022)*4);
    assert.equal(larguraSaida(1.1,.10,.0022),.0022);
  });
}
