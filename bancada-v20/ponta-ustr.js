// Mirrors the organic glyph's polar silhouette in v19-componentes.js.
const ray=Math.PI/3,turn=2*Math.PI;
function contornoUstr(a,r){
  const peak=Math.abs(Math.cos(3*(a+.43*r*r)));
  return Math.min(1,.39+.18*peak*peak+(.34+.10*Math.cos(2*a+.5)+.09*Math.sin(3*a))*peak**12);
}
export function pontaUstr(centro,direcao,raio){
  const seed=29.7*centro.x+121.3*centro.y+57.1*centro.z;
  const fase=(seed-Math.floor(seed))*turn;
  const eixo=Math.round((direcao+fase+.43*.7**2)/ray)*ray;
  let fim=.88;
  for(let i=0;i<4;i++)fim=contornoUstr(eixo-.43*fim*fim,fim);
  // Just inside the rounded end: use the actual cross section of the
  // displayed process, not the mathematical point at which its width is zero.
  const r=.82*fim,a=eixo-.43*r*r;
  const boundary=sign=>{
    let lo=0,hi=ray/2;
    for(let i=0;i<9;i++){
      const mid=(lo+hi)/2;
      if(contornoUstr(a+sign*mid,r)>=r)lo=mid;else hi=mid;
    }
    return lo;
  };
  return {angulo:a-fase,distancia:r*raio,
    diametro:r*raio*(Math.sin(boundary(-1))+Math.sin(boundary(1)))};
}
