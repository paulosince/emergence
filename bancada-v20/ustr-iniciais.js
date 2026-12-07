// Provisional static initialization; no PCRT, activity or connections.
export const USTR_POR_NUCLEO=106500;
export const USTR_SEMENTES=Object.freeze([0x53444f45,0x53444f44]);
export const USTR_RAIO_MM=.0084;
export function eixosNucleo(volume){
  const lateral=1.12, anterior=1.64;
  return [lateral,anterior,3*volume/(4*Math.PI*lateral*anterior)];
}
function rng(seed){
  return ()=>{
    seed=(seed+0x6D2B79F5)|0;
    let z=Math.imul(seed^(seed>>>15),1|seed);
    z^=z+Math.imul(z^(z>>>7),61|z);
    return ((z^(z>>>14))>>>0)/4294967296;
  };
}
const cache=new WeakMap();
export function ustrIniciais(data){
  if(cache.has(data))return cache.get(data);
  if(data.units!=="mm"||data.nuclei_mm.length!==2||!(data.cn_reference_mm3>0))throw Error("Geometria dos núcleos incompatível");
  const axes=eixosNucleo(data.cn_reference_mm3);
  const population=data.nuclei_mm.map(([cx,cy,cz],side)=>{
    const out=new Float32Array(USTR_POR_NUCLEO*3), random=rng(USTR_SEMENTES[side]);
    const outward=side===0?-1:1;
    // Independent draws inside the ellipsoid. Local density is proportional
    // to 1.5 + 0.5*u, from medial u=-1 to lateral (provisional entry) u=+1.
    for(let j=0;j<out.length;){
      const x=2*random()-1,y=2*random()-1,z=2*random()-1;
      if(x*x+y*y+z*z>=1||random()>.75+.25*outward*x)continue;
      out[j++]=cx+axes[0]*x;out[j++]=cy+axes[1]*y;out[j++]=cz+axes[2]*z;
    }
    return out;
  });
  cache.set(data,population);return population;
}
// Render an unbiased prefix of each fixed population at low zoom, not bigger cells.
export function ustrVisiveis(pixelsPorMm){
  return Math.min(USTR_POR_NUCLEO,Math.max(25,Math.round(2*pixelsPorMm*pixelsPorMm)));
}
