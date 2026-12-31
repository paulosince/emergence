"""S419: read-only analysis of published CN electrophysiology data.
No EMERGENCE simulation, no private data, no publication of individual cells.
Source Jing et al., doi:10.1038/s41467-024-55257-z; CC BY 4.0 data Mendeley doi:10.17632/2n8m8k6b2g.1.
"""
import csv, io, json, math, statistics, urllib.request, urllib.parse, hashlib, zipfile
from collections import defaultdict
BASE="https://data.mendeley.com/public-api/datasets/2n8m8k6b2g"
NAME="CN_patchseq_Ephysi_metaInformation_integrated.csv"
LIMIT=50*1024*1024
def get(url,maxlen=LIMIT):
    req=urllib.request.Request(url,headers={"User-Agent":"EMERGENCE-public-research-audit/1.0","Accept":"*/*"})
    with urllib.request.urlopen(req,timeout=45) as r:
        raw=r.read(maxlen+1)
        if len(raw)>maxlen:raise ValueError("Size ceiling")
        return raw
def query(u):
    raw=get(u,4*1024*1024)
    j=json.loads(raw)
    print("S419b metadata shape",urllib.parse.urlparse(u).hostname,type(j).__name__, list(j.keys()) if isinstance(j,dict) else len(j) if isinstance(j,list) else "none")
    return j
def summarize(rows):
    groups=defaultdict(list)
    for row in rows:
        if str(row.get("recording","")).strip().lower() not in ("good","ok"): continue
        group=str(row.get("Expert_label","")).strip()
        if not group:continue
        groups[group].append(row)
    def val(row,k):
        try:
            x=float(row[k])
            return x if math.isfinite(x) else None
        except (KeyError,TypeError,ValueError):return None
    def stats(v):
        v=sorted(x for x in v if x is not None)
        if not v:return None
        def p(q):
            j=(len(v)-1)*q;i=math.floor(j)
            return v[i]+(v[min(i+1,len(v)-1)]-v[i])*(j-i)
        return dict(n=len(v),min=round(v[0],6),p10=round(p(.1),6),median=round(statistics.median(v),6),p90=round(p(.9),6),max=round(v[-1],6))
    for g,rr in sorted(groups.items()):
        vs={}
        for k in ["RheoBase (pA)","Threshold (mV)","RMP (mV)"]:
            vs[k]=stats([val(r,k) for r in rr])
        delta=[]
        for r in rr:
            a=val(r,"Threshold (mV)");b=val(r,"RMP (mV)")
            if a is not None and b is not None:delta.append(a-b)
        vs["Threshold-RMP (mV)"]=stats(delta)
        print("S419 aggregate",json.dumps(dict(celltype=g,records=len(rr),features=vs),ensure_ascii=False))
    return bool(groups)
def safe_data_url(url):
    p=urllib.parse.urlparse(url)
    return p.scheme=="https" and (p.hostname=="data.mendeley.com" or p.hostname.endswith(".mendeley.com") or p.hostname.endswith(".elsevier.com") or p.hostname.endswith(".amazonaws.com") or p.hostname.endswith(".springer-cdn.net") or p.hostname=="pmc.ncbi.nlm.nih.gov")
def load_csv(raw):
    print("S419 data bytes",len(raw),"sha256",hashlib.sha256(raw).hexdigest())
    rdr=csv.DictReader(io.StringIO(raw.decode("utf-8-sig")))
    print("S419 columns",rdr.fieldnames)
    need={"recording","Expert_label","RheoBase (pA)","Threshold (mV)","RMP (mV)"}
    if not need.issubset(rdr.fieldnames or []):return False
    return summarize(list(rdr))
def mendeley():
    todo=[None];visited=set();files=[]
    for _ in range(120):
        if not todo:break
        folder=todo.pop()
        if folder in visited:continue
        visited.add(folder)
        q=BASE+"/files?version=1"+("&folder_id="+urllib.parse.quote(folder) if folder else "")
        try: j=query(q)
        except Exception as e:print("S419 list unavailable",folder,type(e).__name__);continue
        if not isinstance(j,list):
            if isinstance(j,dict): j=j.get("files") or j.get("data") or j.get("items") or j.get("results") or []
        for x in j:
            if not isinstance(x,dict):continue
            name=x.get("filename") or x.get("name") or ""
            print("S419 file entry",name,x.get("id"),x.get("type"),x.get("size") or x.get("content_details",{}).get("size"))
            files.append(x)
        try:
            q=BASE+"/folders?version=1"+("&parent_id="+urllib.parse.quote(folder) if folder else "")
            j=query(q)
            if isinstance(j,dict):j=j.get("folders") or j.get("data") or []
            for x in j:
                if isinstance(x,dict) and isinstance(x.get("id"),str):
                    print("S419 folder",x.get("name"),x.get("id"))
                    if x["id"] not in visited:todo.append(x["id"])
        except Exception as e:print("S419 folder list unavailable",type(e).__name__)
        for x in files:
            name=x.get("filename") or x.get("name") or ""
            if name.casefold()==NAME.casefold():
                detail=x.get("content_details") or {}
                url=detail.get("download_url") or x.get("download_url")
                if not isinstance(url,str) or not safe_data_url(url):raise ValueError("Unverified download URL")
                print("S419 exact named data file",name,"id",x.get("id"))
                if load_csv(get(url)):return True
        if folder is None and not todo:todo.append("root")
    return False
def xlsx_source():
    # Publisher's explicitly linked source data file; do not claim it
    # contains all the cell summaries unless columns and labels match.
    url="https://static-content.springer-cdn.net/esm/art%3A10.1038%2Fs41467-024-55257-z/MediaObjects/41467_2024_55257_MOESM14_ESM.xlsx"
    try:raw=get(url)
    except Exception:
        # PMC article's explicitly listed source workbook, public CC BY.
        raw=get("https://pmc.ncbi.nlm.nih.gov/articles/instance/11717940/bin/41467_2024_55257_MOESM14_ESM.xlsx")
    print("S419 publisher workbook sha256",hashlib.sha256(raw).hexdigest())
    import openpyxl
    wb=openpyxl.load_workbook(io.BytesIO(raw),read_only=True,data_only=True)
    for sh in wb:
        print("S419 sheet",sh.title,"rows",sh.max_row,"cols",sh.max_column)
        # Identify the actual header; if present use only verified features.
        for i,row in enumerate(sh.iter_rows(min_row=1,max_row=min(8,sh.max_row),values_only=True),1):
            vals=[str(x) if x is not None else "" for x in row]
            if "Expert_label" in vals and "Threshold (mV)" in vals and "RheoBase (pA)" in vals and "RMP (mV)" in vals and "recording" in vals:
                rows=[dict(zip(vals,r)) for r in sh.iter_rows(min_row=i+1,values_only=True)]
                if summarize(rows):return True
    return False
if __name__=="__main__":
    ok=False
    try:ok=mendeley()
    except Exception as e: print("S419 Mendeley error",type(e).__name__,str(e)[:200])
    if not ok:
        # Official public dataset API documented at data.mendeley.com/api/docs.
        # If the endpoint requires authentication, do not attempt to bypass it.
        try:
            BASE="https://api.data.mendeley.com/datasets/publics/2n8m8k6b2g"
            ok=mendeley()
        except Exception as e:print("S419b official API",type(e).__name__,str(e)[:120])
    if not ok:
        try:ok=xlsx_source()
        except Exception as e:print("S419 workbook error",type(e).__name__,str(e)[:200])
    print("S419 exact aggregate available",ok)
