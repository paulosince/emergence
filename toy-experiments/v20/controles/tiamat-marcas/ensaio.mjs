/* V20 local Tiamat control. No Uint, acceptance, contact, retraction or braking.
   Synthetic cue sources and incidence arrival schedule isolate orientation and length. */
const pi=Math.PI, dt=1, end=240, rate=0.8/60, tau=60, expiry=180, peakThreshold=.15;
const angles=Array.from({length:11},(_,i)=>(15*i-75)*pi/180);
const ray=(a)=>[Math.cos(a),Math.sin(a)];
const d2=(p,q)=>(p[0]-q[0])**2+(p[1]-q[1])**2;
const makeTip=(k,sector,pos=[0,0])=>({k,sector,pos:[...pos],marks:[],length:0});
const schedule=[0,10,20,30];
// Orthogonal branch cues supported inside a radius of 5 µm; intensities synthetic.
// The simulated tip sees scalar samples and never a source's index or address.
const sources=[{p:ray(-pi/4).map(x=>x*10),strength:.85},{p:ray(pi/4).map(x=>x*10),strength:1}];
function sense(pos,t,emit){
  // Compact spatial and temporal support; no cue field after 34 s.
  return angles.map((a)=>{
    const p=ray(a).map((x,k)=>pos[k]+10*x);
    return emit.reduce((total,s)=>total+s.strength*Math.max(0,1-d2(p,s.p)/25)**2 *
      schedule.reduce((u,x)=>u+(t>=x&&t<x+4?Math.exp(-(t-x)/4):0),0),0);
  });
}
function lobes(q){
  return q.flatMap((s,i)=>s>=peakThreshold && s>(q[i-1]??0) && s>(q[i+1]??0)?[{i,s}]:[])
    .sort((a,b)=>b.s-a.s||a.i-b.i);
}
export function run({branch=true,memory=true,emit=sources,arrivals=schedule}={}){
  const log=[], snapshots={}, track={};let tips=[makeTip(0,null)],fork=false;
  for(let t=0;t<=end;t+=dt){
    for(const tip of tips)tip.marks=tip.marks.filter(m=>t-m.t<expiry);
    const hit=arrivals.includes(t);
    if(hit){
      const read=tips.map(tip=>({tip,peaks:lobes(sense(tip.pos,t,emit))}));
      if(branch&&!fork&&read.length===1&&read[0].peaks.length>=2){
        const {tip,peaks}=read[0];
        // One split at most in this control. Peaks arise from local samples, not a target list.
        tips=peaks.slice(0,2).map(({i,s},k)=>{
          const child=makeTip(k+1,i,tip.pos);child.length=tip.length;child.marks=[{t,i,s}];return child;
        });
        fork=true;log.push({t,event:"fork",sectors:tips.map(x=>angles[x.sector]*180/pi)});
        for(const x of tips)log.push({t,event:"marked",tip:x.k,origin:"A",sectors:x.marks.map(v=>v.i)});
      } else {
        for(const {tip,peaks} of read){
          // Branch sector is inherited from its own split direction, not a destination.
          const choices=tip.sector==null?peaks:peaks.filter(({i})=>Math.abs(i-tip.sector)<=2);
          for(const {i,s} of choices)tip.marks.push({t,i,s});
          if(choices.length)log.push({t,event:"marked",tip:tip.k,origin:"A",sectors:choices.map(v=>v.i)});
        }
      }
    }
    const obs=[];
    for(const tip of tips){
      const scores=angles.map((_,i)=>tip.marks.reduce((a,m)=>a+(m.i===i&&(memory||t===m.t)?m.s*Math.exp(-(t-m.t)/tau):0),0));
      const max=Math.max(...scores);const a=max>0?angles[scores.indexOf(max)]:0;
      const v=ray(a);
      (track[tip.k]??=[]).push([t,...tip.pos,a,tip.length,max]);
      obs.push({tip:tip.k,len:tip.length,pos:tip.pos,heading:a,score:max});
      if(t<end){tip.pos=tip.pos.map((x,k)=>x+rate*dt*v[k]);tip.length+=rate*dt;}
    }
    if([0,20,34,120,210,240].includes(t))snapshots[t]=obs;
  }
  const endingWhileStillGrowing=tips.every(tip=>{const steps=track[tip.k];return steps.at(-1)[4]>steps.at(-2)[4];});
  return {log,snapshots,track,origins:arrivals.length?1:0,endingWhileStillGrowing};
}
export function check(){
 const cases={
  two:run(),singleTip:run({branch:false}),oneCue:run({emit:[sources[1]]}),
  noCue:run({emit:[]}),noArrivals:run({arrivals:[]}),noMemory:run({memory:false}),
  mirrored:run({emit:sources.map(o=>({p:[o.p[0],-o.p[1]],strength:o.strength}))})};
 const invariant=(v,m)=>{if(!v)throw Error(m);};
 const split=(key)=>cases[key].log.filter(x=>x.event==="fork").length;
 invariant(split("two")===1&&split("mirrored")===1&&split("noMemory")===1,"two directions");
 for(const k of ["singleTip","oneCue","noCue","noArrivals"])invariant(split(k)===0,k);
 invariant(cases.two.log.filter(x=>x.event==="marked"&&x.t===20).length===2&&cases.two.origins===1,"one origin, two local marks");
 for(const c of Object.values(cases)){
   invariant(c.endingWhileStillGrowing,"advancing at observation cutoff");
   for(const o of c.snapshots[240])invariant(Math.abs(o.len-3.2)<1e-10&&o.score===0,"constant speed, expired marks");
 }
 invariant(cases.two.snapshots[120].every(x=>x.score>0&&Math.abs(x.heading)>0),"retained orientation during silence");
 invariant(cases.noMemory.snapshots[120].every(x=>x.score===0&&x.heading===0),"memory-free control");
 invariant(cases.two.snapshots[210].every(x=>x.score===0&&x.heading===0),"expiration");
 invariant(cases.two.snapshots[120][0].heading*cases.two.snapshots[120][1].heading<0,"exploration diverges");
 invariant(Math.abs(cases.two.snapshots[120][0].pos[1]+cases.mirrored.snapshots[120][0].pos[1])<1e-10,"reflect cues, reflect result");
 const format=({tip,len,pos,heading,score})=>({tip,len_um:+len.toFixed(4),xy_um:pos.map(x=>+x.toFixed(4)),heading_deg:+(heading*180/pi).toFixed(1),score:+score.toFixed(5)});
 return Object.fromEntries(Object.entries(cases).map(([name,r])=>[name,{
   splits:r.log.filter(e=>e.event==="fork"), marks:r.log.filter(e=>e.event==="marked"),
   outcomes:Object.fromEntries(Object.entries(r.snapshots).map(([t,s])=>[t,s.map(format)])),origins:r.origins,
   endingWhileStillGrowing:r.endingWhileStillGrowing}]));
}
