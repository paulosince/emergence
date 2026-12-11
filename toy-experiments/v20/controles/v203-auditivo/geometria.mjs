import fs from "node:fs";
import path from "node:path";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
const dir=process.argv[2], base=process.argv[3];
const load=name=>import(pathToFileURL(path.join(dir,name)).href);
const {parseCochlearReference,placeCochlea}=await load("geometria-coclear.js");
const {feixeCoclear}=await load("feixe-coclear.js");
const {ustrIniciais,eixosNucleo}=await load("ustr-iniciais.js");
const bytes=fs.readFileSync(path.join(dir,"v19-origens.bin"));
const atlasRaw=fs.readFileSync(path.join(dir,"mapa-sdom.json"));
const atlas=JSON.parse(atlasRaw);
const source=JSON.parse(fs.readFileSync(base));
const ref=parseCochlearReference(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength));
const positions=[[],[]], bandix=Array.from({length:64},()=>[]);
for(let j=0;j<ref.n;j++)bandix[ref.bands[j]].push(j);
const [ra]=eixosNucleo(atlas.cn_reference_mm3);
const keys=[...new Set(source.events.map(x=>x.slice(0,2).join(":")))].map(x=>x.split(":").map(Number));
for(let side=0;side<2;side++){
  const xyz=placeCochlea(ref,atlas.cochleae_mm[side],side);
  const guides=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra);
  for(const [band,point] of keys){
    const index=bandix[band][point];
    if(index===undefined)throw Error("ponto fora da faixa");
    const origin=Array.from(xyz.subarray(index*3,index*3+3));
    const guide=guides.find(x=>x.band===band).points.slice(1);
    positions[side].push({band,point,origin,guide});
  }
}
const hash=x=>createHash("sha256").update(x).digest("hex");
const population=ustrIniciais(atlas);
const ustr=population.map(pop=>{const a=new Float32Array(pop.length);for(let j=0;j<a.length;j+=3){a[j]=pop[j];a[j+1]=pop[j+2];a[j+2]=-pop[j+1];}return Buffer.from(a.buffer).toString("base64")});
process.stdout.write(JSON.stringify({positions,ustr,nucleus_axes:eixosNucleo(atlas.cn_reference_mm3),atlas_sha256:hash(atlasRaw),cochlea_sha256:hash(bytes)}));
