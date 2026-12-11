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
  // Sparse display only: reciprocal closest neighbors. No camera, frame
  // quota, or traversal order can change which real pairs are displayed.
  const k=3, nearest=new Int32Array(k*centros.length/3).fill(-2);
  const distances=new Float64Array(k);
  function melhores(i){
    const base=k*i;
    if(nearest[base]!==-2)return base;
    nearest.fill(-1,base,base+k);distances.fill(Infinity);
    const x=centros[3*i],y=centros[3*i+1],z=centros[3*i+2];
    contatos(i,j=>{
      const d=(centros[3*j]-x)**2+(centros[3*j+1]-y)**2+(centros[3*j+2]-z)**2;
      for(let a=0;a<k;a++)if(d<distances[a]||(d===distances[a]&&j<nearest[base+a])){
        for(let b=k-1;b>a;b--){distances[b]=distances[b-1];nearest[base+b]=nearest[base+b-1];}
        distances[a]=d;nearest[base+a]=j;break;
      }
    },false);
    return base;
  }
  function contatosVisuais(i,visitar,unilateral=true){
    const base=melhores(i);
    for(let a=0;a<k;a++){
      const j=nearest[base+a];
      if(j<0||(unilateral&&j<=i))continue;
      const other=melhores(j);
      for(let b=0;b<k;b++)if(nearest[other+b]===i){visitar(j);break;}
    }
  }
  // Preserve one territorial contact for a unit the reciprocal filter
  // would make look isolated. This never adds a relationship to the model.
  function contatosDesenhaveis(i,visitar){
    let mutual=false;
    contatosVisuais(i,j=>{mutual=true;visitar(j);},false);
    const nearestTerritorial=nearest[melhores(i)];
    if(!mutual&&nearestTerritorial>=0)visitar(nearestTerritorial);
  }
  return {naCaixa,contatos,contatosVisuais,contatosDesenhaveis};
}
