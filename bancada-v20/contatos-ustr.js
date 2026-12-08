// V20: contacto de territórios esféricos no primeiro controle geométrico.
// 3 cubos × 0,020 mm. Não é o raio de detecção nem o do símbolo.
export const RAIO_TERRITORIAL_USTR_MM = .060;
export function indexarTerritorios(centros, raio) {
  if(!Number.isFinite(raio)||raio<=0||centros.length%3)throw new Error("Territórios incompatíveis");
  const reach=2*raio, reach2=reach*reach, cells=new Map();
  const cell=x=>Math.floor(x/reach), key=(x,y,z)=>x+","+y+","+z;
  for(let i=0;i<centros.length;i+=3){
    const k=key(cell(centros[i]),cell(centros[i+1]),cell(centros[i+2]));
    const ids=cells.get(k);
    if(ids)ids.push(i/3);else cells.set(k,[i/3]);
  }
  function naCaixa(lo,hi,visitar){
    for(let x=cell(lo[0]);x<=cell(hi[0]);x++)
      for(let y=cell(lo[1]);y<=cell(hi[1]);y++)
        for(let z=cell(lo[2]);z<=cell(hi[2]);z++){
          const ids=cells.get(key(x,y,z));
          if(ids)for(const j of ids)visitar(j);
        }
  }
  function contatos(i,visitar,unilateral=true){
    const [x,y,z]=centros.subarray(3*i,3*i+3);
    naCaixa([x-reach,y-reach,z-reach],[x+reach,y+reach,z+reach],j=>{
      if(j===i||(unilateral&&j<i))return;
      const dx=centros[3*j]-x,dy=centros[3*j+1]-y,dz=centros[3*j+2]-z;
      if(dx*dx+dy*dy+dz*dz<=reach2)visitar(j);
    });
  }
  return {naCaixa,contatos};
}
