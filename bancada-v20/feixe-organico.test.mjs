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

import {distribuirCornetas, recortarPele} from './cornetas-feixe.js';
class Indices {
  constructor(array){this.array=array;this.count=array.length;}
}
for(const side of [0,1])test(`cornetas · ouvido ${side}: bases sem sobreposição, pele fecha ao recuar`,()=>{
  const dados=envelopeCpro(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,eixosNucleo(atlas.cn_reference_mm3)[0]);
  const m={
    position:{getX:i=>dados.position[i*3],getY:i=>dados.position[i*3+1],getZ:i=>dados.position[i*3+2]},
    normal:{getX:()=>dados.sinal,getY:()=>0,getZ:()=>0}
  };
  const original=new Indices(dados.index);
  const geo={attributes:m,index:original,setIndex(i){this.index=i;}};
  const feixe={...dados,malha:{geometry:geo},indicesInteiros:original};
  const paths=traces['auditivo-com-guia'].paths.filter(p=>p.side===side);
  const portas=distribuirCornetas(feixe,paths);
  assert.equal(portas.length,6);
  const faces=portas.flatMap(p=>p.face);
  assert.equal(new Set(faces).size,faces.length);
  for(const p of portas){
    assert.ok(p.borda.length>=8);
    assert.deepEqual(p.visual(...p.path.points.at(-1).slice(1)),p.path.points.at(-1).slice(1));
  }
  const roots=portas.map(p=>p.root);
  assert.ok(mediaDist(roots)>.70);
  const recortar=recortarPele({Uint16BufferAttribute:Indices},feixe,portas);
  recortar(portas.map(()=>true));
  assert.equal(geo.index.count,original.count-faces.length*6);
  recortar(portas.map(()=>false));
  assert.equal(geo.index,original);
});

import {agruparSaidas,planoAbertura,SAIDAS_MAXIMAS} from './subfeixes-cpro.js';
for(const side of [0,1])test(`subfeixes · ouvido ${side}: agrupamento conserva toda origem sem teto de seis`,()=>{
  const f=envelopeCpro(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,eixosNucleo(atlas.cn_reference_mm3)[0]);
  const medidas=traces["auditivo-com-guia"].paths.filter(p=>p.side===side);
  assert.deepEqual(agruparSaidas(medidas,f,3).map(g=>g.length),[2,2,2]);
  const  teste64=Array.from({length:64},(_,i)=>({...medidas[i%medidas.length],band:i}));
  const p=planoAbertura(64,true);
  const grupos=agruparSaidas(teste64,f,p.n,p.cap);
  assert.equal(grupos.length,4);
  assert.ok(grupos.every(g=>g.length<=16));
  for(const grupo of grupos){
    const q=planoAbertura(grupo.length,false);
    for(const sub of agruparSaidas(grupo,f,q.n,q.cap)){
      assert.ok(sub.length<=4);
      assert.ok(planoAbertura(sub.length,false).n<=SAIDAS_MAXIMAS);
    }
  }
  assert.equal(grupos.flat().length,64);
  assert.equal(new Set(grupos.flat()).size,64);
  assert.ok(teste64.every(p=>grupos.flat().includes(p)));
});
import {dividirFrenteDoBulbo,patamarDoSubfeixe} from './cornetas-feixe.js';
for(const side of [0,1])test(`lado ${side}: a partição usa toda a frente do bulbo sem sobrepor bases`,()=>{
  const dados=envelopeCpro(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,eixosNucleo(atlas.cn_reference_mm3)[0]);
  const m={
    position:{count:dados.position.length/3,getX:i=>dados.position[i*3],getY:i=>dados.position[i*3+1],getZ:i=>dados.position[i*3+2]},
    normal:{getX:()=>dados.sinal,getY:()=>0,getZ:()=>0}
  };
  const original=new Indices(dados.index);
  const geo={attributes:m,index:original,setIndex(i){this.index=i;}};
  const feixe={...dados,malha:{geometry:geo},indicesInteiros:original};
  const paths=traces['auditivo-com-guia'].paths.filter(p=>p.side===side);
  for(const n of [1,2,3,4]){
    const portas=dividirFrenteDoBulbo(feixe,paths.slice(0,n));
    assert.equal(portas.length,n);
    const todos=portas.flatMap(p=>p.triangulos);
    assert.equal(patamarDoSubfeixe(1.20),1);
    const centros=portas.map(p=>{
      assert.ok(Math.abs(p.raioSubfeixe/p.raioAntes-.95)<1e-12);
      return p.visual(p.root[0]+1.20*feixe.sinal,p.root[1],p.root[2]);
    });
    for(let a=0;a<centros.length;a++)for(let b=0;b<a;b++)
      assert.ok(Math.hypot(...centros[a].map((v,i)=>v-centros[b][i]))>2*portas[0].raioSubfeixe);
    const inicio=portas[0].anel*feixe.lados*6;
    assert.equal(todos.length,(original.count-inicio)/3);
    assert.deepEqual(todos.slice().sort((a,b)=>a-b),
      Array.from({length:todos.length},(_,j)=>inicio+j*3));
    const recorte=recortarPele({Uint16BufferAttribute:Indices},feixe,portas);
    recorte(portas.map((_,i)=>i===0));
    assert.equal(geo.index.count,original.count-portas[0].triangulos.length*3);
    recorte(portas.map(()=>true));
    assert.equal(geo.index.count,inicio);
    recorte(portas.map(()=>false));
    assert.equal(geo.index,original);
    for(const p of portas){
      assert.ok(p.rBase>0&&p.borda.length>=8&&p.borda.every(b=>b.every(Number.isFinite)));
      const distal=p.path.points.at(-1).slice(1);
      assert.deepEqual(p.visual(...distal),distal);
    }
  }
});

import {dimensoesEntrada,perfilEmX} from './pele-continua-cpro.js';
for(const side of [0,1])test(`lado ${side}: o primeiro leque encurta de fato o trecho comum`,()=>{
  const f=envelopeCpro(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,eixosNucleo(atlas.cn_reference_mm3)[0]);
  const d=dimensoesEntrada(f);
  assert.ok((d.corte-d.entrada)*d.sinal>0);
  assert.ok(Math.abs(d.corte-d.entrada)<.55*Math.abs(f.bulbo-f.entrada));
  assert.equal(d.boca,f.boca);
  const p=perfilEmX(f,d.corte);
  assert.ok(p.r>0&&p.x===d.corte&&Number.isFinite(p.y)&&Number.isFinite(p.z));
});
