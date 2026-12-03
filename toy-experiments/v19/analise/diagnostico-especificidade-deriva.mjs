// node diagnostico-deriva.mjs — ensaio reduzido, sem treino nem poda.
function run(seed,noise){
 let state=seed; const rnd=()=>((state=(Math.imul(state,1664525)+1013904223)>>>0)/4294967296);
 const U=300,F=8, bands=32, freq=Array.from({length:2},()=>Array.from({length:bands},()=>.25+.55*rnd()));
 const units=Array.from({length:U},()=>Array.from({length:F},()=>[Math.floor(rnd()*bands),.5+.02*(rnd()-.5)]));
 const durations=[0,60,3600,86400], out=[];
 // Exact solution for y=2*rho-1: y/sqrt(1-y²) grows by exp(t/(4*tau)).
 const rho=(x,t)=>{let y=2*x-1,z=y/Math.sqrt(1-y*y)*Math.exp(t/(4*346.3615));return (1+z/Math.hypot(1,z))/2};
 const shifts=Array.from({length:4},(_,i)=>freq[i===3?1:0].map(p=>Math.min(.99,Math.max(.01,p+noise*(rnd()-.5)))));
 const samples=shifts.map(ps=>Array.from({length:160},()=>ps.map(p=>rnd()<p?1:0)));
 const cos=(x,y)=>x.reduce((a,b,i)=>a+b*y[i],0)/(Math.hypot(...x)*Math.hypot(...y));
 for(let t of durations){let wt=units.map(u=>u.map(([b,x])=>[b,(2*(1.5/4.6)/6.41)*(1+4.41*rho(x,t))]));let v=samples.map(rows=>wt.map(u=>rows.reduce((n,row)=>n+(u.reduce((a,[b,x])=>a+row[b]*x,0)>1.5),0)));
 let gg=(cos(v[0],v[1])+cos(v[0],v[2])+cos(v[1],v[2]))/3,gc=v.slice(0,3).reduce((a,x)=>a+cos(x,v[3]),0)/3;let sur=v.map((x,j)=>{let cnt=Array.from({length:bands},(_,b)=>samples[j].reduce((n,r)=>n+r[b],0));let order=units.map((u,i)=>[i,u.reduce((n,[b])=>n+cnt[b],0)]).sort((a,b)=>a[1]-b[1]);let z=[],xs=x.slice().sort((a,b)=>a-b);order.forEach(([i],k)=>z[i]=xs[k]);return z});let ng=(cos(sur[0],sur[1])+cos(sur[0],sur[2])+cos(sur[1],sur[2]))/3, nc=sur.slice(0,3).reduce((a,x)=>a+cos(x,sur[3]),0)/3;out.push([gg-gc,gg-gc-ng+nc])}return out}
for(let noise of [.12,.40]){let a=Array.from({length:24},(_,i)=>run(i+1,noise));console.log(noise,a[0].map((_,j)=>[0,1].map(k=>a.reduce((s,r)=>s+r[j][k],0)/a.length)),a.filter(x=>x[0][0]>x[3][0]).length)}
