import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {feixeCoclear,secaoFeixe,RAIO_CPRO_EXTERNO_MM as outer,RAIO_CPRO_INTERNO_MM as inner,PASSO_CPRO_MM as pitch} from "../bancada-v20/feixe-coclear.js";
import {malhaCpros,secoesCpro,anelCpro} from "../bancada-v20/canais-cpro.js";
import {parseCochlearReference} from "../bancada-v20/geometria-coclear.js";
import {eixosNucleo} from "../bancada-v20/ustr-iniciais.js";
test("64 separate lumens have distinct centres and no overlapping cross-sections in the packed bundle",()=>{
  assert(inner>0&&outer>inner);
  const sections=Array.from({length:64},(_,i)=>secaoFeixe(i));
  for(let a=0;a<64;a++)for(let b=a+1;b<64;b++)
    assert(Math.hypot(sections[a][0]-sections[b][0],sections[a][1]-sections[b][1])>2*outer);
});
test("64 lumens fill a centred circular outline rather than a square grid",()=>{
  const sections=Array.from({length:64},(_,i)=>secaoFeixe(i));
  for(let k=0;k<2;k++)assert(Math.abs(sections.reduce((sum,p)=>sum+p[k],0))<1e-10);
  assert(Math.max(...sections.map(p=>Math.hypot(...p)))<4.2*pitch);
  assert(Math.min(...sections.map(p=>Math.hypot(...p)))<pitch);
  for(const p of sections)assert(sections.some(q=>Math.hypot(p[0]+q[0],p[1]+q[1])<1e-10));
});
test("open-ended shell has an inner wall, outer wall and annular lips, no lumen cap",()=>{
  const points=[[0,0,0],[1,0,0],[2,1,0]],s=secoesCpro(points);
  const m=malhaCpros([{band:12,points}]),n=anelCpro(s[0],outer).length;
  assert.equal(m.position.length/3,(2*points.length+4)*n);
  assert.equal(m.normal.length,m.position.length);
  assert.equal(m.index.length,2*(points.length-1)*n*6+2*n*6);
  for(let j=0;j<m.position.length/3;j++){
    const p=m.position.slice(j*3,j*3+3);
    const section=j<points.length*n?s[Math.floor(j/n)]:j<2*points.length*n?s[Math.floor(j/n)-points.length]:j<(2*points.length+2)*n?s[0]:s.at(-1);
    const r=Math.hypot(...p.map((x,k)=>x-section.p[k]));
    assert(Math.min(Math.abs(r-inner),Math.abs(r-outer))<1e-9);
  }
});
test("all original 64 paths on each side generate finite hollow meshes",()=>{
  const asset=n=>new URL("../bancada-v20/"+n,import.meta.url);
  const bin=readFileSync(asset("v19-origens.bin"));
  const ref=parseCochlearReference(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength));
  const atlas=JSON.parse(readFileSync(asset("mapa-sdom.json"),"utf8"));
  const [rx]=eixosNucleo(atlas.cn_reference_mm3);
  for(let side=0;side<2;side++){
    const g=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,rx);
    const m=malhaCpros(g);
    assert.equal(g.length,64);
    // The bundles stay distinct across the actual sampled common lateral planes.
    const sign=side===0?1:-1;
    const start=Math.min(...g.map(c=>sign*c.points[0][0])),end=sign*g[0].points.at(-1)[0];
    for(let k=0;k<=500;k++){
      const x=start+(end-start)*k/500;
      const slice=g.flatMap(({points})=>{
        if(x<sign*points[0][0])return [];
        const j=points.findIndex(p=>sign*p[0]>=x);
        if(j<0)return [];
        if(j===0)return [points[0].slice(1)];
        const a=points[j-1],b=points[j],t=(x-sign*a[0])/(sign*(b[0]-a[0]));
        return [[a[1]+t*(b[1]-a[1]),a[2]+t*(b[2]-a[2])]];
      });
      for(let a=0;a<slice.length;a++)for(let b=a+1;b<slice.length;b++)
        assert(Math.hypot(slice[a][0]-slice[b][0],slice[a][1]-slice[b][1])>2*outer);
    }
    assert(m.position.every(Number.isFinite)&&m.normal.every(Number.isFinite));
    assert(m.index.every(i=>i>=0&&i<m.position.length/3));
  }
});
