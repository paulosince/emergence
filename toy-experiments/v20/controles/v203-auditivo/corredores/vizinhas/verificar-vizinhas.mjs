import assert from 'node:assert/strict';
import fs from 'node:fs';
const [input,...logs]=process.argv.slice(2);
const ref=JSON.parse(fs.readFileSync(input));
for(const logfile of logs){
  const {metrics:m,rows}=JSON.parse(fs.readFileSync(logfile));
  const dir=m.ear===0?1:-1;
  const cases=ref.filter(c=>c.ear===m.ear&&m.bands.some(b=>b.band===c.band));
  const root=cases[0].axis_mm[0];
  const sec=m.limit==='boca da Cpro'?-1:Number(m.limit.split(' ').at(-1));
  const coordinate=(p,i)=>(p-root[i])*1000*(i===0?dir:1);
  for(const c of cases){
    const jobs=rows.filter(r=>r.band===c.band);
    const origins=new Map(c.origins.map(([i,t,...p])=>[i,[t,...p]]));
    let births=0,exits=0;
    assert.equal(jobs.length,origins.size);
    for(const j of jobs){
      const [birth,...p]=origins.get(j.id);origins.delete(j.id);
      if(!j.points.length){assert(j.nascimento_bloqueado);continue;}
      births++;
      assert.equal(j.points[0][0],birth);
      assert.deepEqual(j.points[0].slice(1),p.map((x,i)=>coordinate(x,i)||0));
      for(let i=1;i<j.points.length;i++){
        const [t,x,y,z]=j.points[i-1],[u,a,b,d]=j.points[i];
        assert(u>=t+m.step/20000-1e-9&&a>x&&Math.hypot(a-x,b-y,d-z)<=m.step+1e-9);
      }
      if(j.passou!==undefined){
        const final=j.points.at(-1),section=c.axis_mm.at(sec);
        assert.equal(j.passou,final[0]);assert.equal(final[1],coordinate(section[0],0));exits++;
        if(sec===14||sec===-1)
          assert(Math.hypot(final[2]-coordinate(section[1],1),final[3]-coordinate(section[2],2))<=34+1e-8);
      }
    }
    assert.equal(origins.size,0);
    assert.equal(births,m.bands.find(b=>b.band===c.band).nascidas);
    assert.equal(exits,m.bands.find(b=>b.band===c.band).cruzaram);
  }
  assert.equal(m.pares_com_penetracao,0);
  console.log(logfile,'origens, continuidade e passagens conferidas');
}
