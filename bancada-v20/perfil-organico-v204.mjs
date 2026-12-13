// Camada do observador da V20.4. Este perfil nunca entra na PCRT.
export const limitar=f=>Math.max(0,Math.min(1,f));
export const suave204=f=>{const u=limitar(f);return u*u*(3-2*u);};
export function fatorRaio204(f,divide){
  f=limitar(f);
  // Afina desde a saída. Uma próxima divisão pede um alargamento curto e
  // côncavo no último quarto; uma folha não precisa desse alargamento.
  const afinar=divide?(1-.29*f):(1-.69*(f*.70+.30*suave204(f)));
  return afinar+(divide?.19*suave204((f-.71)/.29):0);
}
export const abertura204=(ganho,f)=>ganho*(1+.44*(1-suave204(f/.66)));
