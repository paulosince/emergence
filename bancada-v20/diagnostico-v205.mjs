import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';
import {lerUprosVisuais} from './upros-visual.mjs';
import {campoDosTrajetos} from './pele-adaptativa-v205.mjs';
const r=new URL('./v204-resultado/',import.meta.url),m=JSON.parse(readFileSync(new URL('manifesto.json',r)));
for(const l of m.lados){
 const trails=l.arquivos.flatMap(p=>{const b=gunzipSync(readFileSync(new URL(p.url,r)));return lerUprosVisuais(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength),l,p);});
 for(const resolucao of [76,102,140]){
 const g=campoDosTrajetos(trails,{resolucao}),[nx,ny,nz]=g.n;
 const a=[];
 for(let x=4;x<nx-4;x+=4){
  const seen=new Set();let sizes=[];
  for(let z=1;z<nz-1;z++)for(let y=1;y<ny-1;y++){
   const i=y+ny*z,k=i*nx+x;
   if(seen.has(i)||g.field[k]<g.iso)continue;
   const q=[i];seen.add(i);let s=0;
   while(q.length){const c=q.pop();s++;for(const h of [-1,1,-ny,ny]){const j=c+h;
    if(!seen.has(j)&&g.field[j*nx+x]>=g.iso){seen.add(j);q.push(j);}
   }}
   sizes.push(s);
  }
  a.push([Number((g.origem[0]+x*g.passo[0]).toFixed(2)),sizes.sort((a,b)=>b-a).slice(0,12)]);
 }
 console.log('lado',l.lado,'resolucao',resolucao,'passo',g.passo,'componentes por seção (em células)',JSON.stringify(a));
 }
}