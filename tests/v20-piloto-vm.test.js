import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {gunzipSync} from "node:zlib";
import {sensorsAt} from "../bancada-v20/piloto-vm-replay.js";
const bin=n=>readFileSync(new URL("../bancada-v20/"+n,import.meta.url));
const report=JSON.parse(gunzipSync(bin("piloto-vm.json.gz")));
test("Only the measured active intervals appear in the pilot",()=>{
 const {sintetico:p,original:q}=report.cases;
 assert.equal(report.run,48097689561);
 assert.equal(p.intervals.length,6833);
 assert.equal(p.positions.length,98);
 assert.equal(p.releases.length,1814);
 assert.deepEqual(p.paths,[]);assert.deepEqual(p.units,[]);
 assert.deepEqual(q.intervals,[]);assert.deepEqual(q.units,[]);assert.deepEqual(q.paths,[]);
 const source=JSON.parse(gunzipSync(bin("crescimento-mozart.json.gz")));
 assert.deepEqual(q.releases,source.releases);
 for(const [i,r] of p.releases.entries()){
   assert.equal(r[0],q.releases[i][0]);assert.equal(r[4],q.releases[i][4]);
 }
 assert.equal(sensorsAt(p,0).size,0);
 assert.equal(sensorsAt(p,p.duration_ms).size,0);
 assert.equal(sensorsAt(q,440).size,0);
 const [start,end,id]=p.intervals[0];
 assert(!sensorsAt(p,(start-.5)*p.tick_ms).has(id));
 assert(sensorsAt(p,start*p.tick_ms).has(id));
 assert(!sensorsAt(p,(end+.5)*p.tick_ms).has(id));
});
