// S145: auditoria estática dos guias Cpro históricos V20.
// Os guias são observador, não material de Upro. Medir antes de decidir
// se podem servir à geometria inicial: não reaproveitar ordem de desenho
// como tonotopia física sem verificar.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../../..');
const base=path.join(root,'bancada-v20');
const {parseCochlearReference}=await import(pathToFileURL(path.join(base,'geometria-coclear.js')));
const {feixeCoclear}=await import(pathToFileURL(path.join(base,'feixe-coclear.js')));
const {eixosNucleo}=await import(pathToFileURL(path.join(base,'ustr-iniciais.js')));
const raw=fs.readFileSync(path.join(base,'v19-origens.bin'));
const rawAtlas=fs.readFileSync(path.join(base,'mapa-sdom.json'));
const ref=parseCochlearReference(raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength));
const atlas=JSON.parse(rawAtlas);
const eixos=eixosNucleo(atlas.cn_reference_mm3);
const saidas=[];const vias=[];
for(let ear=0;ear<2;ear++){
  const n=atlas.nuclei_mm[ear], g=feixeCoclear(ref,atlas.cochleae_mm[ear],n,ear,eixos[0]);
  if(g.length!==64)throw Error('capacidade inesperada');
  vias.push(g.map(({band,points})=>({band,points})));
  const linhas=g.map(({band,points})=>{
    const root=points[0], end=points.at(-1);
    const L=points.slice(1).reduce((sum,q,i)=>sum+Math.hypot(...q.map((x,k)=>x-points[i][k])),0);
    // Referência geométrica: maior preferência R no eixo dorsomedial.
    // Aqui, todos os outlets são do lado lateral e a diferença vertical
    // é o componente diretamente comparável. É uma proposta de
    // orientação, não uma alegação sobre o ângulo histológico.
    const [r,y,z]=end;
    const medial=-(ear===0?-1:1)*(r-n[0])/eixos[0];
    const superior=(y-n[2])/eixos[2];
    return {band,root_rup_mm:root,saida_rup_mm:end,comprimento_guia_mm:L,score_r:medial+superior};
  }).sort((a,b)=>a.band-b.band);
  let inversoes=0,ordem=0,empates=0;
  for(let i=0;i<64;i++)for(let j=i+1;j<64;j++){
    const d=linhas[j].score_r-linhas[i].score_r;
    if(d>0)ordem++;else if(d<0)inversoes++;else empates++;
  }
  const mins=xs=>Math.min(...xs),maxs=xs=>Math.max(...xs);
  saidas.push({ear,pares_monotonicos:ordem,inversoes,empates,distancias_mm:[mins(linhas.map(x=>x.comprimento_guia_mm)),maxs(linhas.map(x=>x.comprimento_guia_mm))],linhas});
}
const hash=x=>createHash('sha256').update(x).digest('hex');
const out={status:'auditoria somente da geometria histórica de observador, não constitui nem transporta Upros',fonte:{cochlea:hash(raw),atlas:hash(rawAtlas)},eixos_ras_mm:eixos,saidas};
fs.mkdirSync(process.argv[2],{recursive:true});
fs.writeFileSync(path.join(process.argv[2],'guias-ril.json'),JSON.stringify(out,null,2)+'\n');
fs.writeFileSync(path.join(process.argv[2],'vias-visuais.json'),JSON.stringify({status:"linhas centrais visuais de referência, não rotas de Upro",vias})+'\n');
for(const a of saidas)console.log('S145',JSON.stringify({ear:a.ear,pares_monotonicos:a.pares_monotonicos,inversoes:a.inversoes,empates:a.empates,distancias_mm:a.distancias_mm}));
