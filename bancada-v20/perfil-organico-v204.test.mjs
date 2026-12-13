import {test} from "node:test";
import assert from "node:assert/strict";
import {fatorRaio204,abertura204} from "./perfil-organico-v204.mjs";
test("Afina ao longo da folha, sem degrau ou quebra de junção",()=>{
 const r=Array.from({length:101},(_,i)=>fatorRaio204(i/100,false));
 assert.equal(r[0],1);assert(r.at(-1)>.25&&r.at(-1)<.4);
 for(let i=1;i<r.length;i++)assert(r[i]<r[i-1]&&r[i-1]-r[i]<.02);
});
test("Parte mais larga próxima à próxima divisão e mais espaço no começo das irmãs",()=>{
 assert(fatorRaio204(.94,true)>fatorRaio204(.71,true));
 assert(fatorRaio204(.94,true)<1);
 assert(abertura204(1,.2)>abertura204(1,.7));
 assert.equal(abertura204(0,.2),0);
});
