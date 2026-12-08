// Visual dimensions only. The territory radius and contact rule live elsewhere.
export const USTR_PONTA_FRACAO = .092;
const SIXTH=Math.PI/3, TURN=2*Math.PI;
export function setorUstr(centro,angulo){
  const seed=29.7*centro.x+121.3*centro.y+57.1*centro.z;
  const phase=(seed-Math.floor(seed))*TURN;
  return (Math.floor((angulo+phase)/SIXTH+.5)%6+6)%6;
}
