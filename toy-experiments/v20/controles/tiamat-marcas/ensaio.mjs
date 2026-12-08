/* V20 local Tiamat control. No Uint, acceptance, contact, retraction or braking.
   Synthetic cue sources and incidence arrival schedule isolate orientation and length. */
const pi=Math.PI, dt=1, end=240, rate=0.8/60, tau=60, expiry=180, peakThreshold=.15;
const angles=Array.from({length:11},(_,i)=>(15*i-75)*pi/180);
const ray=(a)=>[Math.cos(a),Math.sin(a)];
const d2=(p,q)=>(p[0]-q[0])**2+(p[1]-q[1])**2;
const makeTip=(k,sector,pos=[0,0],created=0)=>({k,sector,pos:[...pos],marks:[],length:0,lastCue:created,paused:false,cue:false,everCue:false,searchStart:0});
const schedule=[0,10,20,30];
// Orthogonal branch cues supported inside a radius of 5 µm; intensities synthetic.
// The simulated tip sees scalar samples and never a source's index or address.
const sources=[{p:ray(-pi/4).map(x=>x*10),strength:.85},{p:ray(pi/4).map(x=>x*10),strength:1}];
function sense(pos,t,emit){
  // Compact spatial and temporal support; no cue field after 34 s.
  return angles.map((a)=>{
    const p=ray(a).map((x,k)=>pos[k]+10*x);
    return emit.reduce((total,s)=>total+s.strength*Math.max(0,1-d2(p,s.p)/25)**2 *
      (s.times??schedule).reduce((u,x)=>u+(t>=x&&t<x+4?Math.exp(-(t-x)/4):0),0),0);
  });
}
function lobes(q){
  return q.flatMap((s,i)=>s>=peakThreshold && s>(q[i-1]??0) && s>(q[i+1]??0)?[{i,s}]:[])
    .sort((a,b)=>b.s-a.s||a.i-b.i);
}
export function run({branch=true,memory=true,emit=sources,arrivals=schedule,brake=null,brakeAudit=false,endAt=end}={}){
  const log=[], snapshots={}, track={};let tips=[makeTip(0,null)],fork=false;
  for(let t=0;t<=endAt;t+=dt){
    for(const tip of tips)tip.marks=tip.marks.filter(m=>t-m.t<expiry);
    const hit=arrivals.includes(t);
    if(hit){
      const read=tips.map(tip=>({tip,peaks:lobes(sense(tip.pos,t,emit))}));
      if(branch&&!fork&&read.length===1&&read[0].peaks.length>=2){
        const {tip,peaks}=read[0];
        // One split at most in this control. Peaks arise from local samples, not a target list.
        tips=peaks.slice(0,2).map(({i,s},k)=>{
          const child=makeTip(k+1,i,tip.pos,t);child.length=tip.length;child.searchStart=tip.length;child.everCue=true;child.marks=[{t,i,s}];return child;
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
      if(brake || brakeAudit){
        const on=brake?.on??.15,off=brake?.off??.10;
        const q=sense(tip.pos,t,emit);
        // Follow the branch's local sector, never a remote label. Unlike the
        // directional marks, this sensor reads current physical cue support.
        const cue=q.some((strength,i)=>(tip.sector==null||Math.abs(i-tip.sector)<=2)&&strength>=(tip.cue?off:on));
        if(cue!==tip.cue)log.push({t,event:cue?"cue_on":"cue_off",tip:tip.k});
        tip.cue=cue;
        if(cue){tip.lastCue=t;tip.everCue=true;}
        const virgin=brake?.searchBudget!=null&&!tip.everCue;
        const exhausted=virgin&&brake.searchBudget-(tip.length-tip.searchStart)<1e-10;
        const paused=Boolean(virgin?exhausted:brake&&!cue&&t-tip.lastCue>=brake.grace);
        if(paused!==tip.paused)log.push({t,event:paused?"pause":"resume",tip:tip.k,xyz:tip.pos,
          ...(brake?.searchBudget!=null?{reason:paused?(exhausted?"orçamento esgotado":"perdeu pista"):"pista local"}:{})});
        tip.paused=paused;
      }
      (track[tip.k]??=[]).push([t,...tip.pos,a,tip.length,max,tip.paused]);
      obs.push({tip:tip.k,len:tip.length,pos:tip.pos,heading:a,score:max,paused:tip.paused,cue:tip.cue});
      if(t<endAt&&!tip.paused){
         const budget=brake?.searchBudget;
         const room=budget!=null&&!tip.everCue?Math.max(0,budget-(tip.length-tip.searchStart)):Infinity;
         const step=Math.min(rate*dt,room);
         tip.pos=tip.pos.map((x,k)=>x+step*v[k]);tip.length+=step;
      }
    }
    if(t===endAt||[0,20,34,120,210,240].includes(t))snapshots[t]=obs;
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

export function checkBrake(){
 const settings={on:.15,off:.10,grace:25};
 const everyTen=Array.from({length:25},(_,i)=>i*10);
 const returnOne=[{...sources[0],times:[0,10,20,30,120,130,140]},{...sources[1],times:everyTen}];
 const far=[{p:[15.55,0],strength:1,times:everyTen}];
 const cases={
  reversible:run({brake:settings,emit:returnOne}),sameWithoutBrake:run({emit:returnOne,brakeAudit:true}),
  bothExpire:run({brake:settings}),blindWithBrake:run({brake:settings,emit:far}),
  blindWithoutBrake:run({emit:far,brakeAudit:true}),orthogonalMirrored:run({brake:settings,emit:returnOne.map(s=>({...s,p:[s.p[0],-s.p[1]]}))})
 };
 const require=(v,m)=>{if(!v)throw Error(m);};
 const motion=(c)=>c.log.filter(e=>e.event==="pause"||e.event==="resume");
 for(const c of Object.values(cases))for(const tr of Object.values(c.track))for(let i=1;i<tr.length;i++){
    const dx=tr[i][4]-tr[i-1][4];
    require(Math.abs(dx-(tr[i-1][6]?0:rate*dt))<1e-10,"constant while active; no shortening");
    if(tr[i-1][6])require(d2(tr[i].slice(1,3),tr[i-1].slice(1,3))===0,"stationary");
 }
 const logs=motion(cases.reversible);
 require(logs.map(e=>e.event).join(",")==="pause,resume,pause","full reversible cycle");
 require(new Set(logs.map(x=>x.tip)).size===1,"only unsupported branch pauses");
 require(logs[1].t===120,"resume on local cue (without any arrival after 30 s)");
 require(motion(cases.sameWithoutBrake).length===0,"matched no brake");
 require(motion(cases.bothExpire).length===2&&motion(cases.bothExpire).every(x=>x.event==="pause"),"both unsupported");
 require(!cases.blindWithBrake.log.some(x=>x.event==="cue_on"),"blind with brake never reaches cue");
 require(cases.blindWithoutBrake.log.some(x=>x.event==="cue_on"),"unbraked benchmark can reach future cue");
 require(JSON.stringify(motion(cases.orthogonalMirrored).map(x=>[x.event,x.t]))===JSON.stringify(logs.map(x=>[x.event,x.t])),"mirror");
 const report={settings,conditions:{}};
 for(const [k,c] of Object.entries(cases))report.conditions[k]={
   motion:motion(c),initialCue:c.log.find(x=>x.event==="cue_on")??null,
   end:c.snapshots[240].map(o=>({tip:o.tip,length_um:+o.len.toFixed(5),pos_um:o.pos.map(x=>+x.toFixed(5)),paused:o.paused})),
   samples:Object.entries(c.track).map(([tip,points])=>({tip, points:points.filter(p=>p[0]%10===0).map(([t,x,y,a,l,m,paused])=>[t,x,y,l,paused])}))
 };
 return report;
}

export function checkSearch(){
 const endAt=360, settings={on:.15,off:.10,grace:25};
 const times=Array.from({length:37},(_,i)=>i*10);
 const cue=(x,strength=1,t=times)=>({p:[x,0],strength,times:t});
 const scenarios={
   noCue: [],
   near:[cue(14.4)],
   moderate:[cue(15.55)],
   moderateWeak:[cue(15.55,.23)],
   farther:[cue(17.4)],
   beyond:[cue(18.3)],
   lateLocal:[cue(10,1,[220,230,240])]
 };
 const budgets=[.5,1,2,4];
 const evidence={conditions:{},horizon_s:endAt,search_budget_um:budgets,settings};
 const require=(v,m)=>{if(!v)throw Error(m);};
 const measure=(r)=>{
   const events=r.log.filter(e=>e.event==="pause"||e.event==="resume").map(({event,t,reason,xyz})=>({t,event,...(reason?{reason}:{}),x_um:+xyz[0].toFixed(6)}));
   const first=r.log.find(e=>e.event==="cue_on");
   const [o]=r.snapshots[endAt];
   return {firstCue_s:first?.t??null,finalAdvance_um:+o.len.toFixed(6),paused:o.paused,events};
 };
 for(const [name,emit] of Object.entries(scenarios)){
   const vanilla={emit,arrivals:[],brakeAudit:true,endAt};
   const c=evidence.conditions[name]={withoutBrake:measure(run(vanilla)),
     brakeFromStart:measure(run({...vanilla,brake:settings})),budgets:{}};
   for(const searchBudget of budgets){
     const r=run({...vanilla,brake:{...settings,searchBudget}});
     const rows=Object.values(r.track)[0];
     const report=c.budgets[searchBudget]=measure(r);
     for(let i=1;i<rows.length;i++){
        const step=rows[i][4]-rows[i-1][4];
        require(step>=0&&step<=rate*dt+1e-10,"constant upper bound, no recuo");
        if(rows[i-1][6])require(step===0&&d2(rows[i].slice(1,3),rows[i-1].slice(1,3))===0,"paused keeps trace");
     }
     if(report.firstCue_s==null)require(report.paused&&Math.abs(report.finalAdvance_um-searchBudget)<1e-8,"bounded blind search");
   }
 }
 const z=evidence.conditions;
 require(z.moderate.brakeFromStart.firstCue_s==null&&z.moderate.budgets[2].firstCue_s!==null,"recover arrival at accessible cue");
 require(z.farther.budgets[2].firstCue_s==null&&z.farther.budgets[4].firstCue_s!==null,"larger budget reaches farther cue");
 require(z.beyond.budgets[4].firstCue_s==null&&z.beyond.withoutBrake.firstCue_s!==null,"bounded search can miss cue");
 require(z.lateLocal.budgets[0.5].events.some(e=>e.event==="resume"&&e.t===220),"exhaustion is reversible, if cue reaches stationary tip");
 require(z.noCue.withoutBrake.finalAdvance_um===4.8,"unbounded control still extending");
 return evidence;
}
