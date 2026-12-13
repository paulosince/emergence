import {aberturaLocal} from "./abertura-local.mjs?v=1";
import {montarDesfasciculacao,TETOS_CPRO,TETOS_UPRO,capacidadeAcumulada} from "../toy-experiments/v20/rodada-oficial/visual/desfasciculacao.mjs?v=444-788";
const cap=Array.from({length:64},(_,i)=>i===23?445:200);
const distance=(a,b)=>Math.hypot(...a.map((v,k)=>v-b[k]));
const lerp=(a,b,t)=>a+(b-a)*t;
const spiral=(i,n,span)=>{
  const a=i*Math.PI*(3-Math.sqrt(5)), r=span*Math.sqrt((i+.65)/n);
  return [0,r*Math.cos(a),r*.83*Math.sin(a)];
};

// Illustration only: synthetic anchors and times are never read by the
// atlas, PCRT, audio, replay registry, or the archived V20.3 conditions.
export function exemploDesfasciculacao(modo){
  if(!["cpros","upros"].includes(modo))throw Error("Prévia desconhecida");
  const dentro=modo==="upros",n=dentro?445:64;
  const linhas=Array.from({length:n},(_,i)=>({
    lado:0,faixa:dentro?23:i,ponto:dentro?i:0,ancora_mm:spiral(i,n,dentro?2.6:2.43),
    nasceu_s:0,saiu_s:0
  }));
  const raiz=montarDesfasciculacao(linhas,cap)[0];
  const no=dentro?raiz.filhos[0]:raiz;
  const tetos=dentro?TETOS_UPRO:TETOS_CPRO;
  const maximo=tetos.length, capacidadePorNivel=capacidadeAcumulada(tetos);
  const canos=[],contagens=Array(maximo+1).fill(0), comprimento=9.65;
  const corpo=dentro?.68:.83;
  function ramificar(n,p,r,depth=0){
    if(depth>=maximo||(!dentro&&n.tipo==="Cpro")||n.tipo==="Upro")return;
    const stage=depth+1;
    const centro=[1,2].map(k=>n.filhos.reduce((a,f)=>a+f.ancora_mm[k],0)/n.filhos.length);
    n.filhos.forEach((f,i)=>{
      const bruto=f.ancora_mm;
      const peso=lerp(.63,1,stage/maximo),hint=(i-(n.filhos.length-1)/2)*.036;
      const ultimo=dentro?f.tipo==="Upro":f.tipo==="Cpro";
      const x=ultimo?comprimento-.67*(.5+.5*Math.sin(bruto[1]*12.7+bruto[2]*6.1)):
        1.0+(comprimento-1.3)*(stage/maximo)+.37*Math.sin(i*1.5+bruto[2]);
      const q=[x,bruto[1]*peso+hint,bruto[2]*peso];
      const afunila=ultimo?(dentro?.018:.061):r*(stage===1?.64:.59);
      const raiz=[p[0]-(depth===0?.61:.78),p[1],p[2]];
      const d=Math.max(.20,distance(raiz,q)),dx=q[0]-raiz[0];
      const controles=[raiz,
        [raiz[0]+dx*.26,lerp(p[1],q[1],.41),lerp(p[2],q[2],.38)],
        [q[0]-dx*.24,lerp(p[1],q[1],.86),lerp(p[2],q[2],.89)],q];
      const lateral=[bruto[1]-centro[0],bruto[2]-centro[1]];
      const norma=Math.hypot(...lateral)||1;
      canos.push({stage,controles,base:n.filhos.length===1?r:r*.70,
                  ponta:afunila,d,folha:ultimo,lado:lateral.map(v=>v/norma),amplitude:Math.min(r*1.38,dx*.27)});
      contagens[stage]++;
      ramificar(f,q,afunila,stage);
    });
  }
  ramificar(no,[0,0,0],corpo);
  return {dentro,n,maximo,corpo,comprimento,canos,contagens,capacidadePorNivel};
}
export function pontoCubico([a,b,c,d],t){
  const s=1-t;
  return a.map((x,k)=>s**3*x+3*s*s*t*b[k]+3*s*t*t*c[k]+t**3*d[k]);
}

export function pontoCano(c,t){
  const p=pontoCubico(c.controles,t);
  const a=aberturaLocal(t,.16,c.amplitude,.38,.94);
  return [p[0],p[1]+a*c.lado[0],p[2]+a*c.lado[1]];
}
