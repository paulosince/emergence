// A topologia abaixo pertence ao observador. A PCRT não recebe seus nós.
export const TETOS_CPRO = Object.freeze([4,4,4]);
export const TETOS_UPRO = Object.freeze([7,8,8]);
const capacidade = tetos => tetos.reduce((a,b)=>a*b,1);
export const capacidadeAcumulada = tetos => tetos.map((_,i)=>capacidade(tetos.slice(0,i+1)));
const media = itens => [0,1,2].map(k=>itens.reduce((s,p)=>s+p.ancora_mm[k],0)/itens.length);
const xyz=x=>Array.isArray(x)&&x.length===3&&x.every(Number.isFinite);
const indice=(n,lim)=>Number.isSafeInteger(n)&&n>=0&&n<lim;

function ordenar(itens){
  // Maior extensão transversal em coordenadas do atlas. O desempate por
  // chave de auditoria é apenas visual; nunca chega à física.
  const ranges=[1,2,0].map(k=>{
    let min=Infinity,max=-Infinity;
    for(const n of itens){min=Math.min(min,n.ancora_mm[k]);max=Math.max(max,n.ancora_mm[k]);}
    return [k,max-min];
  }).sort((a,b)=>b[1]-a[1]).map(x=>x[0]);
  return itens.slice().sort((a,b)=>{
    for(const k of ranges){const d=a.ancora_mm[k]-b.ancora_mm[k];if(d)return d;}
    return a.faixa-b.faixa||(a.ponto??0)-(b.ponto??0);
  });
}
// Partição estável de uma população conhecida. Nunca agrupa pela posição
// móvel de uma ponta, nunca divide uma folha nem descarta o resto.
function dividir(itens,tetos,tipo,id){
  if(itens.length===1)return itens[0];
  if(!tetos.length||itens.length>capacidade(tetos))throw Error("Capacidade visual excedida; não truncar");
  const [lim,...resto]=tetos;
  const minimo=Math.ceil(itens.length/capacidade(resto));
  // Quando houver folga, preferir grupos que ainda terão algo a separar.
  // Seis folhas, por exemplo, abrem em três duplas em vez de seis saídas.
  const n=Math.max(2,minimo,Math.min(lim,Math.ceil(itens.length/2)));
  const ordenados=ordenar(itens), base=Math.floor(itens.length/n), extra=itens.length%n;
  let start=0;
  const filhos=Array.from({length:n},(_,i)=>{
    const end=start+base+Number(i<extra);
    const child=dividir(ordenados.slice(start,end),resto,tipo,`${id}.${i}`);
    start=end;return child;
  });
  return {tipo,id,ancora_mm:media(itens),filhos};
}

/** Registros validados de Upros realmente constituídas, no atlas oficial.
 *  lado: 0/1; faixa: 0..63; ponto: posição V18 na faixa.
 *  ancora_mm é uma referência espacial fixa (não ponta instantânea).
 *  nasceu_s é obrigatório; saiu_s pode ser null para a Upro que não saiu.
 *  capacidadePorFaixa vem da V18: as 64 capacidades, não o teto 448.
 *  IDs daqui não são parceiros, fontes de pulsos, rotas ou destinos.
 */
export function montarDesfasciculacao(registros,capacidadePorFaixa){
  if(!Array.isArray(registros)||!Array.isArray(capacidadePorFaixa)||capacidadePorFaixa.length!==64
     ||capacidadePorFaixa.some(n=>!Number.isSafeInteger(n)||n<1||n>capacidade(TETOS_UPRO)))
    throw Error("Catálogo e capacidades das 64 faixas são obrigatórios");
  const lados=Array.from({length:2},()=>Array.from({length:64},()=>[]));
  const vistos=new Set();
  for(const r of registros){
    const {lado,faixa,ponto,ancora_mm,nasceu_s,saiu_s=null}=r;
    if(!indice(lado,2)||!indice(faixa,64)||!indice(ponto,capacidadePorFaixa[faixa])
       ||!xyz(ancora_mm)||!Number.isFinite(nasceu_s)||nasceu_s<0
       ||(saiu_s!==null&&(!Number.isFinite(saiu_s)||saiu_s<nasceu_s)))
      throw Error("Não é registro válido de uma Upro constituída");
    const id=`${lado}:${faixa}:${ponto}`;
    if(vistos.has(id))throw Error("Upro duplicada; ramos da mesma Upro não são outras Upros");
    vistos.add(id);
    lados[lado][faixa].push({tipo:"Upro",id,lado,faixa,ponto,ancora_mm:[...ancora_mm],nasceu_s,saiu_s});
  }
  return lados.map((faixas,lado)=>{
    const cpros=faixas.flatMap((us,faixa)=>{
      if(!us.length)return [];
      const id=`${lado}:${faixa}`,estrutura=dividir(us,TETOS_UPRO,"invólucro",id);
      return [{tipo:"Cpro",id,lado,faixa,ancora_mm:media(ordenar(us)),
               filhos:estrutura.tipo==="Upro"?[estrutura]:estrutura.filhos}];
    });
    if(!cpros.length)return null;
    const id=`feixe:${lado}`,estrutura=dividir(cpros,TETOS_CPRO,"subfeixe",id);
    return {tipo:"feixe",lado,id,ancora_mm:media(cpros),
            filhos:estrutura.tipo==="Cpro"?[estrutura]:estrutura.filhos};
  });
}

// Recuar o replay é o mesmo filtro puro. Não reorganiza vizinhas quando
// outra folha emerge; mantém referências da topologia e não cria ramos.
export function visivelEm(no,tempo_s){
  if(!Number.isFinite(tempo_s)||tempo_s<0)throw Error("Relógio de replay inválido");
  function vis(n){
    if(!n)return null;
    if(n.tipo==="Upro")return n.saiu_s!==null&&n.saiu_s<=tempo_s?n:null;
    const filhos=n.filhos.map(vis).filter(Boolean);
    return filhos.length?{...n,filhos}:null;
  }
  return vis(no);
}
