"""Consolidação dos resultados observacionais, sem alterar motor ou dados."""
import json,pathlib,statistics,itertools
H=pathlib.Path(__file__).resolve().parent
D={}
for obra in ("bach","beethoven","vivaldi"):
    p=pathlib.Path("artefatos")/f"cubo-musical-{obra}"/"resultado.json"
    d=json.loads(p.read_text());assert d["obra"]==obra;D[obra]=d
    (H/f"resultado-{obra}.json").write_text(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
s=lambda z:statistics.mean(z) if z else None
m=lambda z:min(z) if z else None
allnames=sorted({r["eixos"] for d in D.values() for r in d["rows"]})
keys=("espectro","chroma","nivel","variacao_envelope","ocupacao_temporal")
rank={}
for mode in ("comum_7s","integral"):
    C=[]
    for name in allnames:
        rows=[r[mode] for d in D.values() for r in d["rows"] if r["eixos"]==name]
        v=[r[k] for r in rows for k in ("espectro","chroma") if r.get(k) is not None]
        per={k:[r[k] for r in rows if r.get(k) is not None] for k in keys}
        d32={o:next(r[mode] for r in d["rows"] if r["eixos"]==name and r["resolucao"]==32) for o,d in D.items()}
        C.append({"eixos":name,"min_identidade_proxy":m(v),"media_identidade_proxy":s(v),"n_identidade_proxy":len(v),"metricas_media":{k:s(z) for k,z in per.items()},"metricas_min":{k:m(z) for k,z in per.items()},"res32_por_obra":d32})
    C.sort(key=lambda r:((r["min_identidade_proxy"] if r["min_identidade_proxy"] is not None else -2),(r["media_identidade_proxy"] if r["media_identidade_proxy"] is not None else -2)),reverse=True)
    rank[mode]=C
perobra={}
for obra,d in D.items():
    perobra[obra]={}
    for mode in ("comum_7s","integral"):
        rr=[]
        for n in allnames:
            vs=[r[mode][k] for r in d["rows"] if r["eixos"]==n for k in ("espectro","chroma") if r[mode].get(k) is not None]
            rr.append({"eixos":n,"min":m(vs),"media":s(vs),"n":len(vs)})
        rr.sort(key=lambda x:(x["min"] if x["min"] is not None else -2,x["media"] if x["media"] is not None else -2),reverse=True)
        perobra[obra][mode]=rr
ustr=[]
for name in allnames:
    for N in (1728,2197):
        rr=[r for d in D.values() for r in d["ustr"] if r["eixos"]==name and r["N"]==N]
        if rr:
            ustr.append({"eixos":name,"N":N,"min_cobertura":min(r["cobertura"] for r in rr),"media_cobertura":s([r["cobertura"] for r in rr]),"max_novas":max(r["novas"] for r in rr),"min_dominio":min(r["dominio"] for r in rr),"max_ocupacao_proxy":max(r["ocupacao_proxy"] for r in rr)})
bar=[]
for r in D["vivaldi"]["rows"]:
    b=r.get("vivaldi_barras_transpostas")
    if b:bar.append({"eixos":r["eixos"],"resolucao":r["resolucao"],**b,"contraste":b["mesma_posicao_media"]-b["outra_posicao_media"]})
summary={"status":"observacional, não constitui Uints nem verifica reconhecimento; ranhuras acústicas independentes usadas apenas pelo observador","run_aquisicao":52551534747,"dados":{k:{x:d[x] for x in ("duracao_s","hash_stim","orelhas","ancoras","relacoes_janelas_completas","janelas","janelas_ativas","roundtrip_rms","roundtrip_max")} for k,d in D.items()},"ranking_proxy_identidade":rank,"ranking_por_obra":perobra,"ustr":ustr,"vivaldi_transposicao":bar,"limites":"Associação Spearman com espectro/chroma não é acurácia de discriminação. Comparações de obras confundem timbre, articulação, temporalidade e conteúdo; nenhuma prova isolada de abstração. Ustr em espaço analítico normalizado, não anatomia."}
(H/"resultado-comparativo.json").write_text(json.dumps(summary,ensure_ascii=False,indent=2)+"\n")
print("METADADOS",json.dumps(summary["dados"]))
print("TOP7",json.dumps(rank["comum_7s"][:5]))
print("TOPINTEGRAL",json.dumps(rank["integral"][:5]))
print("POR_OBRA",json.dumps({o:{k:v[:5] for k,v in d.items()} for o,d in perobra.items()}))
print("BAR32",json.dumps([r for r in bar if r["resolucao"]==32]))
print("USTR",json.dumps([r for r in ustr if r["eixos"] in {r["eixos"] for r in rank["comum_7s"][:5]}|{"RIP","RIN","RIM","RMP","RLP","RLM","RMN"}]))
