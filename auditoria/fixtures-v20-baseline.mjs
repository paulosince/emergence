import {readFile,readdir} from "node:fs/promises";
import {createHash} from "node:crypto";
import {gunzipSync} from "node:zlib";
const dir="bancada-v20/";
const hash=x=>createHash("sha256").update(x).digest("hex");
const names=["ensaios.json","mapa-sdom.json","disputas-atlas-1.json","v202-nascimento.json","v203r1-auditivo.json.gz","v203-som-real.json.gz","v203-pulsos-cpro.bin.gz","v204-resultado/manifesto.json"];
for(const p of await readdir(dir+"v204-resultado"))if(p!=="manifesto.json")names.push("v204-resultado/"+p);
const rows=[];
for(const p of names.sort()){
  const bytes=await readFile(dir+p);
  let descriptor=null;
  if(/\.json(?:\.gz)?$/.test(p)){
    const d=JSON.parse(p.endsWith(".gz")?gunzipSync(bytes):bytes);
    descriptor={schema:d.schema??null,seed:d.seed??null,resolucao:d.quantizacao??null,units:d.units??null,
      tolerancia_interpolacao_um:d.tolerancia_interpolacao_um??null,cases:Array.isArray(d.cases)?d.cases.map(c=>c.id):d.cases?Object.keys(d.cases):null,
      passos:d.steps??null,duracao:d.duration??null,origem:(d.meta?.room_audio_sha??null)};
  }
  rows.push({path:dir+p,sha256:hash(bytes),bytes:bytes.length,descriptor});
}
if(rows.find(r=>r.path.endsWith("disputas-atlas-1.json")).descriptor.seed!==4100)throw Error("seed diferente do inventário");
process.stdout.write(JSON.stringify(rows,null,2)+"\n");
