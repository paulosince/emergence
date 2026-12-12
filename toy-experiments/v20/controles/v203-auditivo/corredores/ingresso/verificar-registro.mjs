import fs from 'node:fs';
import assert from 'node:assert/strict';
const [input,log]=process.argv.slice(2);
const source=JSON.parse(fs.readFileSync(input));
for(const out of JSON.parse(fs.readFileSync(log))){
  const c=source.find(c=>c.ear===out.ear&&c.band===out.band);
  const orig=new Map(c.origins.map(([id,t,...xyz])=>[id,[t,...xyz]]));
  const s=out.ear===0?1:-1;
  const dt=3/20000;
  let born=0,passed=0;
  for(const row of out.rows){
    const [t,...xyz]=orig.get(row.id);orig.delete(row.id);
    if(!row.points.length){assert(row.nascimento_bloqueado);continue;}
    born++;
    const [t0,...p0]=row.points[0];
    assert.equal(t,t0);
    assert(Math.hypot(...xyz.map((x,i)=>((x-c.first_shared_mm[i])*1000*(i===0?s:1))-p0[i]))<1e-9);
    for(let i=1;i<row.points.length;i++){
      const [a,x,y,z]=row.points[i-1], [b,u,v,w]=row.points[i];
      assert(u>x && Math.hypot(u-x,v-y,w-z)<=3+1e-9);
      assert(b-a>=dt-1e-10);
    }
    if(row.passou!==undefined){
      passed++;
      const last=row.points.at(-1);
      assert.equal(row.passou,last[0]);
      assert(Math.hypot(last[2],last[3]) <= 34+1e-9);
    }
  }
  assert.equal(orig.size,0);
  assert.equal(born,out.nascidas);assert.equal(passed,out.cruzaram_secao_de_35um);
  assert.equal(out.pares_com_penetracao,0);
  console.log(out.ear,out.band,'registro consistente:',born,'nascimentos;',passed,'passagens');
}
