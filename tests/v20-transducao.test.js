import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {agregarV18,foraDaCabeca,luzCoclearV18,obrasV18} from "../bancada-v20/transducao-v18.js";
test("V20 keeps the original V18 64-band magnitudes and separate ears",()=>{
  for(const id of Object.keys(obrasV18)){
    const root=new URL("../toy-experiments/v18/borda/visual/"+id+"/",import.meta.url);
    const read=n=>readFileSync(new URL(n,root));
    const meta=JSON.parse(read("meta.json")), sides=["esq","dir"];
    const g=sides.map(s=>read("grade-"+s+".bin")), a=sides.map(s=>read("som-"+s+".bin"));
    const out=agregarV18(meta,g,a);
    assert.equal(out.dur,meta.dur);
    assert.equal(out.CAN.length,meta.quadros*2);
    for(let ear=0;ear<2;ear++){
      let positives=0;
      for(let j=0;j<out.green[ear].length;j++){
        const bin=g[ear].subarray(j*meta.sub,(j+1)*meta.sub);
        const level=Math.floor(bin.reduce((acc,x)=>acc+x,0)/meta.sub);
        assert.equal(out.green[ear][j],Math.fround(Math.min(1,level/meta.verde_p99)**.85));
        positives+=Boolean(level);
      }
      assert(positives>0);
    }
  }
});
test("Exterior cutoff includes the head boundary and excludes the inside",()=>{
  const head={x:56,y:64,z:65,base:-23,cy:19,cz:-2};
  assert.equal(foraDaCabeca(0,19,-2,head),false);
  assert.equal(foraDaCabeca(56,19,-2,head),false);
  assert.equal(foraDaCabeca(57,19,-2,head),true);
  assert.equal(foraDaCabeca(0,-24,-2,head),true);
  assert.equal(foraDaCabeca(-42,10,0,head),false); // left cochlea
});
test("Green light belongs to the existing cochlear glyph, not new geometry",()=>{
 const points={geometry:{setAttribute(n,v){this[n]=v;}},material:{uniforms:{},
 vertexShader:"void main(){}",fragmentShader:"void main(){sombraUnidade(q, cor, ativa, vL);}"}};
 class A{constructor(a,n){this.array=a;this.n=n;}}
 const levels=luzCoclearV18({Color:class{},InstancedBufferAttribute:A},points,[2,6,6]);
 assert.deepEqual(Array.from(points.geometry.faixaV18.array),[2,6,6]);
 assert.equal(levels.reduce((a,b)=>a+b),0);
 assert.match(points.material.vertexShader,/faixasV18\[int\(faixaV18\)\]/);
});
