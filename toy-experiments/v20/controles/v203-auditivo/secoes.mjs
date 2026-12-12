/* Auditoria de separação das Cpros na geometria legada. */
import fs from "node:fs";
import path from "node:path";
import {pathToFileURL} from "node:url";
const [dir]=process.argv.slice(2);
const load=f=>import(pathToFileURL(path.resolve(dir,f)).href);
const {parseCochlearReference}=await load("geometria-coclear.js");
const {feixeCoclear,RAIO_CPRO_INTERNO_MM:R}=await load("feixe-coclear.js");
const {eixosNucleo}=await load("ustr-iniciais.js");
const bin=fs.readFileSync(path.join(dir,"v19-origens.bin"));
const ref=parseCochlearReference(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength));
const atlas=JSON.parse(fs.readFileSync(path.join(dir,"mapa-sdom.json")));
const [ra]=eixosNucleo(atlas.cn_reference_mm3);
function yz(points,x){
  for(let i=1;i<points.length;i++){
    const a=points[i-1],b=points[i];
    if(a[0]===b[0]||(x-a[0])*(x-b[0])>0)continue;
    const s=(x-a[0])/(b[0]-a[0]);
    return [a[1]+s*(b[1]-a[1]),a[2]+s*(b[2]-a[2])];
  }
  throw Error("Sem seção");
}
const answer=[0,1].map(side=>{
  const guides=feixeCoclear(ref,atlas.cochleae_mm[side],atlas.nuclei_mm[side],side,ra);
  const ranges=guides.map(g=>{
    const xs=g.points.map(p=>p[0]);
    if(!xs.slice(1).every((x,i)=>side===0 ? x>xs[i] : x<xs[i]))throw Error("Eixo não monotônico");
    return [Math.min(...xs),Math.max(...xs)];
  });
  const minX=Math.max(...ranges.map(([min])=>min)),maxX=Math.min(...ranges.map(([,max])=>max));
  if(maxX<=minX)throw Error("Sem intervalo comum");
  let min={mm:Infinity},maxOverlap=0,affected=0;
  for(let n=0;n<=2048;n++){
    const x=n===2048?maxX:minX+(maxX-minX)*n/2048;
    const p=guides.map(g=>yz(g.points,x));
    let overlaps=0;
    for(let i=0;i<p.length;i++)for(let j=0;j<i;j++){
      const d=Math.hypot(p[i][0]-p[j][0],p[i][1]-p[j][1]);
      if(d<min.mm)min={mm:d,x,i,j};
      if(d<2*R)overlaps++;
    }
    maxOverlap=Math.max(overlaps,maxOverlap);
    affected+=overlaps>0?1:0;
  }
  return {side,minX,maxX,menor_distancia_entre_eixos_mm:min,passo_mm:(maxX-minX)/2048,
    max_pares_sob_raio_duplo:maxOverlap,secoes_afetadas:affected,secoes:2049,raio_nominal_mm:R};
});
console.log(JSON.stringify(answer,null,2));
