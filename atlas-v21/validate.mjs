import fs from "node:fs";
import assert from "node:assert/strict";
const data=JSON.parse(fs.readFileSync(new URL("./dados.json",import.meta.url)));
const panelIds=new Set(data.panels.map(x=>x.id));assert.equal(panelIds.size,data.panels.length);
assert.ok(data.editions.some(x=>x.id===data.defaultEdition));
const statuses=new Set(["decisao","instrumental","certificado","fisico","pendente"]);
for(const p of data.panels){assert.match(p.id,/^[a-z0-9-]+$/);assert.ok(statuses.has(p.status));for(const k of ["title","period","stage","question","rule","evidence","limit"]){assert.equal(typeof p[k],"string");assert.ok(p[k].length>0);}assert.equal(p.metrics.length,3);assert.ok(p.visual.steps.length);assert.ok(p.links.length);for(const l of p.links){const u=new URL(l.url);assert.equal(u.protocol,"https:");assert.equal(u.hostname,"github.com");assert.ok(u.pathname.startsWith("/paulosince/emergence/"));}}
for(const ed of data.editions){assert.ok(ed.panels.length);assert.equal(new Set(ed.panels).size,ed.panels.length);for(const id of ed.panels)assert.ok(panelIds.has(id));assert.ok(ed.cutoff&&ed.source.url);}
assert.equal(data.editions.find(x=>x.id==="2026-12-31-1041").panels.length,16);
console.log("Atlas validado:",data.editions.map(x=>[x.id,x.panels.length]));
