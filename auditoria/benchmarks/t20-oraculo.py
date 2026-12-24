"""Generate independent fixtures and verify exact candidate + characterize Float64."""
import sys,csv,json,struct,statistics,collections,itertools
from fractions import Fraction
from pathlib import Path

def generate():
    lines=[]; corpus={}
    def case(name,scale,threshold,duration,steps,events,initial=0):
        lines.append(f"C,{name},{scale},{threshold},{duration},{initial},{steps}")
        corpus[name]=dict(scale=scale,threshold=threshold,refractory=duration,initial=initial,steps=steps,arrivals=[])
        for id,(t,dt,mag) in enumerate(events,1):
            assert 0<=t<steps and dt>0 and 0<=mag<2**64
            lines.append(f"A,{t},{id},{dt},{mag}")
            corpus[name]["arrivals"].append([t,id,dt,mag])
    for s in (10,1000,10**6,10**9):
        for delta in (-1,0,1):
            for order in (0,1):
                arr=[(0,3,s//10),(0,3,s//5+delta)]
                if order: arr.reverse()
                case(f"decimal_{s}_{delta}_{order}",s,3*s//10,2,7,arr)
        # Test arrival + expiration + refractory release at same tick.
        case(f"release_{s}",s,3*s//10,4,12,[(0,4,s//10),(1,6,s//5),(4,4,s//10)],initial=4)
        case(f"cycles_{s}",s,10*s,3,1802,[(t,1+(t%3),[s//10,s//5,3*s//10][t%3]) for t in range(1799)])
        # Long accumulation, cancellation, and near threshold at specific decimal scale.
        case(f"dense_{s}",s,1000*s,7,1100,[(t,101,s//10 if t%2 else s//5) for t in range(999)])
        case(f"fire_{s}",s,3*s//10,3,1002,[(t,5,[s//10,s//5,s//10][t%3]) for t in range(998)])
    for direction in (0,1):
        for delta in (-1,0,1):
            vals=[(0,2,2**53),(0,4,1)]
            if direction: vals.reverse()
            case(f"near53_{direction}_{delta}",1,2**53+delta,2,7,vals)
        vals=[(0,1,2**53),(0,3,1)]
        if direction: vals.reverse()
        case(f"loss_{direction}",1,2**64-1,3,7,vals)
    case("max",1,2**64-1,2,6,[(0,3,2**64-2),(0,3,1)])
    case("tiny_after_large",10**9,2**64-1,2,8,[(0,2,2**63),(1,4,1),(3,4,1)])
    # Six permutations of exactly equal decimal threshold.
    for i,perm in enumerate(itertools.permutations([1,2,3])):
        case(f"perm_{i}",10,6,2,5,[(0,3,m) for m in perm])
    Path("fixtures.csv").write_text("\n".join(lines)+"\n")
    Path("fixtures.json").write_text(json.dumps(corpus,indent=1))
    # Quantization at threshold of 3/10: two separable errors, before accumulation.
    out=[]
    for s in (10,1000,10**6,10**9):
        for offset in (-1,0,1):
            x=Fraction(3,10)+Fraction(offset,2*s)
            th=Fraction(3,10);z=x*s
            for policy,k in [("floor",z.numerator//z.denominator),("nearest_even",round(z)),("ceil",-(-z.numerator//z.denominator))]:
                q=Fraction(k,s)
                out.append(dict(scale=s,offset=offset,policy=policy,exact=str(x),rounded=str(q),actual_fire=x>th,quantized_fire=q>th))
    Path("quantization.json").write_text(json.dumps(out,indent=1))
    print(json.dumps(dict(kind="fixtures",cases=len(corpus),steps=sum(c["steps"] for c in corpus.values()),arrivals=sum(len(c["arrivals"]) for c in corpus.values()),quantization=len(out),quantization_changed=sum(x["actual_fire"]!=x["quantized_fire"] for x in out))))
def fbits(s):
    return struct.unpack(">d",int(s).to_bytes(8,"big"))[0]
def ids(s):
    return tuple(map(int,s.split(";"))) if s else ()
def read_trace():
    corpus=json.loads(Path("fixtures.json").read_text())
    groups=collections.defaultdict(list)
    for row in csv.DictReader(open("trace.csv")): groups[(row["case"],row["kind"])].append(row)
    stats=collections.Counter(); reports=[]; diffs=[]
    for name,c in corpus.items():
        s=c["scale"]; th=c["threshold"]; dt=c["refractory"]; bytime=collections.defaultdict(list)
        for t,id,d,m in c["arrivals"]: bytime[t].append((id,d,m))
        original={}
        for kind in ["int","float"]:
            rows=groups[(name,kind)]; assert len(rows)==c["steps"]
            live={};ref=c["initial"] or None
            first=None; counter=collections.Counter()
            for t,row in enumerate(rows):
                assert int(row["t"])==t
                expired=sorted(id for id,(end,m) in live.items() if end==t)
                for id in expired: del live[id]
                for id,d,m in bytime[t]: live[id]=(t+d,m)
                expected=sum((m for end,m in live.values()),0)
                exact=Fraction(expected,s)
                release=ref==t
                if release:ref=None
                expected_fire=ref is None and expected>th
                f=bool(int(row["fired"])); assert bool(int(row["released"]))==release
                assert tuple(expired)==ids(row["expired"])
                if kind=="int":
                    assert 0<=expected<2**64
                    assert int(row["integrated"])==expected and f==expected_fire,(name,t,row,expected)
                    observed=Fraction(int(row["integrated"]),s)
                else:
                    observed=Fraction.from_float(fbits(row["integrated"]))
                    binary_exact=sum((Fraction.from_float(float(m)/float(s)) for end,m in live.values()),Fraction(0))
                    binary_threshold=Fraction.from_float(float(th)/float(s))
                    binary_fire=ref is None and binary_exact>binary_threshold
                    if observed!=exact: counter["sum_error"]+=1
                    if observed!=binary_exact: counter["accumulation_error"]+=1
                    if binary_exact!=exact: counter["input_sum_quantized"]+=1
                    if binary_fire!=expected_fire:counter["input_decision_changed"]+=1
                    if binary_fire!=f:counter["arithmetic_decision_changed"]+=1
                    if f!=expected_fire:
                        counter["false_positive" if f else "false_negative"]+=1
                        if len(diffs)<200:diffs.append(dict(case=name,t=t,exact=str(exact),encoded_sum=str(binary_exact),float_value=repr(float(observed)),threshold=str(Fraction(th,s)),expected_fire=expected_fire,binary_exact_fire=binary_fire,float_fire=f))
                    if expected==0 and observed!=0:counter["residue_when_empty"]+=1
                    if observed<0:counter["negative_sum"]+=1
                consumed=tuple(sorted(live)) if f else ()
                assert consumed==ids(row["consumed"])
                if f:live.clear();ref=t+dt
                wakes=([ref] if ref is not None else [])+[end for end,m in live.values()]
                assert row["next"]==(str(min(wakes)) if wakes else "-")
                if kind=="int":
                    assert int(row["remaining"])==(0 if f else expected)
                    original[t]=(f,release,row["next"],row["expired"],row["consumed"])
                else:
                    expected_remaining=Fraction(0) if f else observed
                    assert Fraction.from_float(fbits(row["remaining"]))==expected_remaining
                    if original[t]!=(f,release,row["next"],row["expired"],row["consumed"]):
                        counter["trajectory_mismatch"]+=1
                        if first is None:first=t
            counter["steps"]=len(rows)
            if kind=="int":stats["integer_steps_verified"]+=len(rows)
            else:
                stats.update(counter)
                if first is not None:stats["trajectory_cases_diverged"]+=1
                reports.append(dict(case=name,first_divergence=first,**counter))
    assert len(groups)==2*len(corpus)
    stats["cases"]=len(corpus);stats["arrivals"]=sum(len(c["arrivals"]) for c in corpus.values())
    Path("differences.json").write_text(json.dumps(diffs,indent=1))
    Path("case-results.json").write_text(json.dumps(reports,indent=1))
    print(json.dumps(dict(kind="trace",**stats)))
    for d in diffs[:8]:print(json.dumps(dict(kind="counterexample",**d)))
def perf():
    data=collections.defaultdict(list)
    for row in csv.DictReader(open("perf.csv")):data[(row["profile"],row["scale"],row["rep"])].append(row)
    pairs=collections.defaultdict(list)
    for (p,s,r),rows in data.items():
        assert len(rows)==2
        a,b=sorted(rows,key=lambda row:row["kind"],reverse=True)
        assert a["kind"]=="int" and b["kind"]=="float"
        assert (a["steps"],a["digest"],a["fires"])==(b["steps"],b["digest"],b["fires"])
        i=int(a["ns"])/int(a["steps"]);f=int(b["ns"])/int(b["steps"])
        pairs[(p,s)].append((i,f,f/i))
    for (p,s),v in pairs.items():
        assert len(v)==9
        print(json.dumps(dict(kind="perf",profile=p,scale=int(s),int_ns=statistics.median(x[0] for x in v),float_ns=statistics.median(x[1] for x in v),float_over_int=statistics.median(x[2] for x in v))))
if __name__=="__main__":
    {"generate":generate,"trace":read_trace,"perf":perf}[sys.argv[1]]()
