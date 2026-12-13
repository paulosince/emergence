import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {gunzipSync} from "node:zlib";
import test from "node:test";
import {montarDesfasciculacao,visivelEm,TETOS_CPRO,TETOS_UPRO,capacidadeAcumulada} from "./desfasciculacao.mjs";
const json=f=>JSON.parse(gunzipSync(readFileSync(new URL(f,import.meta.url))));
const base="../../../../bancada-v20/";
const v203=json(base+"v203r1-auditivo.json.gz");
const cap=json(base+"v203-transducao-todas.json.gz").capacidade_por_faixa;
const folhas=n=>!n?[]:n.tipo==="Upro"?[n]:n.filhos.flatMap(folhas);
function tetos(n,mode="c",d=0){
  if(n.tipo==="Upro")return;
  if(n.tipo==="Cpro"){mode="u";d=0;}
  const lim=(mode==="u"?TETOS_UPRO:TETOS_CPRO)[d];
  assert.ok(n.filhos.length>0&&n.filhos.length<=lim,`${n.tipo}: ${n.filhos.length}/${lim}`);
  for(const f of n.filhos)tetos(f,mode,d+1);
}
test("capacidade máxima do atlas cabe sem dividir nem misturar as Cpros",()=>{
  const rs=cap.flatMap((n,faixa)=>Array.from({length:n},(_,ponto)=>({
    lado:0,faixa,ponto,ancora_mm:[-6,faixa*.06,ponto*.002],nasceu_s:0,saiu_s:1
  })));
  const [n,segundo]=montarDesfasciculacao(rs,cap);
  assert.equal(segundo,null);
  assert.equal(folhas(n).length,21_731);
  assert.deepEqual(n,montarDesfasciculacao(rs.slice().reverse(),cap)[0]);
  tetos(n);
  const contar=n=>n.tipo==="Cpro"?[folhas(n)]:n.filhos.flatMap(contar);
  const cs=contar(n);
  assert.equal(cs.length,64);
  for(const fs of cs){const f=fs[0].faixa;assert.ok(fs.every(u=>u.faixa===f));assert.equal(fs.length,cap[f]);}
  assert.equal(Math.max(...cs.map(xs=>xs.length)),445);
});
test("o catálogo histórico mantém três duplas de Cpros e seis saídas em cada ouvido",()=>{
  for(const r of Object.values(v203.cases)){
    const dados=r.paths.map(p=>({lado:p.side,faixa:p.band,ponto:p.point,
      ancora_mm:p.points[0].slice(1),nasceu_s:p.points[0][0]/1000,saiu_s:1}));
    for(const n of montarDesfasciculacao(dados,cap)){
      assert.deepEqual(n.filhos.map(x=>folhas(x).length),[2,2,2]);
      tetos(n);
    }
  }
});
test("sem saída antes da hora, sem mudar identidade ao avançar ou recuar",()=>{
  const r={lado:0,faixa:0,ponto:0,ancora_mm:[1,0,0],nasceu_s:.1,saiu_s:1.3};
  const [n]=montarDesfasciculacao([r,{...r,ponto:1,saiu_s:2},{...r,ponto:2,saiu_s:null}],cap);
  assert.equal(visivelEm(n,.9),null);
  const a=visivelEm(n,1.3),b=visivelEm(n,2);
  assert.deepEqual(folhas(a).map(x=>x.ponto),[0]);
  assert.deepEqual(folhas(b).map(x=>x.ponto),[0,1]);
  assert.deepEqual(a,visivelEm(n,1.3));
  assert.throws(()=>montarDesfasciculacao([r,r],cap),/duplicada/);
  assert.throws(()=>montarDesfasciculacao([{...r,ponto:445}],cap),/registro válido/);
});

test("4–4–4 | 7–8–8: seis níveis no máximo, sem preencher níveis artificiais",()=>{
  assert.deepEqual(TETOS_CPRO,[4,4,4]);
  assert.deepEqual(TETOS_UPRO,[7,8,8]);
  assert.deepEqual(capacidadeAcumulada(TETOS_UPRO),[7,56,448]);
  const faixa=cap.indexOf(445);
  assert(faixa>=0);
  const registros=Array.from({length:445},(_,ponto)=>({lado:0,faixa,ponto,
    ancora_mm:[0,ponto/445,Math.sin(ponto)],nasceu_s:0,saiu_s:1}));
  const [umFeixe]=montarDesfasciculacao(registros,cap);
  const niveis=[];
  let fronteira=[umFeixe.filhos[0]];
  while(fronteira.some(n=>n.filhos)){
    fronteira=fronteira.flatMap(n=>n.filhos??[n]);
    niveis.push(fronteira.length);
  }
  assert.deepEqual(niveis,[7,56,445]);
  const [uma]=montarDesfasciculacao(registros.slice(0,1),cap);
  assert.equal(uma.filhos[0].filhos[0].tipo,"Upro");
});
