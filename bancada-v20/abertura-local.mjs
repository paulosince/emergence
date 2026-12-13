// Geometria do observador, não uma força na PCRT: a haste sai para o lado
// livre da junção e volta suavemente à coordenada registrada.
const s=(a,b,d)=>{const u=Math.max(0,Math.min(1,(d-a)/(b-a)));return u*u*(3-2*u);};
export function aberturaLocal(d,escala,amplitude,manter,voltar){
  if(d<=0||d>=voltar||!(escala>0&&amplitude>0&&voltar>manter))return 0;
  const q=d/escala;
  return (1-(1+q)*Math.exp(-q))*amplitude*(1-s(manter,voltar,d));
}
const sub=(a,b)=>[0,1,2].map(k=>a[k]-b[k]);
const unit=v=>{const n=Math.hypot(...v);return n>1e-12?v.map(a=>a/n):null;};
const mag=(a,b)=>Math.hypot(...sub(a,b));
// Handles only an explicit parent and the recorded coordinate of origin.
// Earlier emitted branches can be parents of descendants; no implicit link.
export function abrirRamoPai(points,parent,radius){
  const origem=points[0].slice(1),tempo=points[0][0];let ia=-1;
  for(let i=0;i<parent.length&&parent[i][0]<=tempo;i++){
    if(mag(parent[i].slice(1),origem)<=1e-8){ia=i;break;}
  }
  if(ia<0)return null;
  const eixo=unit(sub(parent[ia+1]?.slice(1)??origem,parent[ia-1]?.slice(1)??origem));
  let lateral=null;
  for(let i=1;eixo&&i<points.length&&!lateral;i++){
    const d=sub(points[i].slice(1),origem),a=d.reduce((sum,k,j)=>sum+k*eixo[j],0);
    lateral=unit(d.map((k,j)=>k-a*eixo[j]));
  }
  const arcos=[0];for(let i=1;i<points.length;i++)arcos.push(arcos.at(-1)+mag(points[i].slice(1),points[i-1].slice(1)));
  const len=arcos.at(-1),esc=Math.min(radius*2.8,len*.13), fim=Math.min(len*.88,esc*8);
  return {raiz:origem,deslocar(p,i,f=0){
    if(!lateral)return p;
    const d=arcos[i]+(arcos[i+1]==null?0:(arcos[i+1]-arcos[i])*f);
    const delta=aberturaLocal(d,esc,esc*3,Math.min(fim*.45,esc*2.2),fim);
    return p.map((k,j)=>k+delta*lateral[j]);
  }};
}
