// Instants of the overlay only. The playback clock and UVIS are read-only.
export function nascimentoN(instantes,n){
 const slots=instantes.filter(Number.isFinite).sort((a,b)=>a-b);
 return slots[n-1]??Infinity;
}
export function lotesUpro(trilhas){
 const ordem=[...trilhas].sort((a,b)=>a.ponto-b.ponto);
 const lotes=[];
 for(let i=0;i<ordem.length;){
   const limiar=i===0?4:5, grupo=ordem.slice(i,i+limiar);
   if(grupo.length<limiar)break;
   lotes.push({grupo,tempo:nascimentoN(grupo.map(p=>p.tempos[0]),limiar),limiar});
   i+=limiar;
 }
 return lotes;
}
export function pontaDaAbertura(t,libera,frente,base,limite){
 if(t<libera)return -Infinity;
 // Apenas a boca ilustrativa pode abrir cedo. A inspeção das Upros
 // nunca recebe este adiantamento, e a extensão segue a frente observada.
 return Math.min(limite,Math.max(frente,base+.24));
}
