"""Preflight of private checkpoint retention. No snapshot deletion/approval/limit change.
Execute in GitHub Actions with authorized credentials or --controle (synthetic).
Bytes are measured, not an ETA; 3h real cut is unchanged.
"""
import argparse, json, os

CAP_ATUAL = 536870912

def projetar(ocupado, cap, reservas, maior, margem, extras_egresso, egresso_disponivel, branch_disponivel, fator_armazenamento):
    vals=(ocupado,cap,reservas,maior,margem,extras_egresso,egresso_disponivel,branch_disponivel,fator_armazenamento)
    if any(not isinstance(v,int) or v<0 for v in vals) or not reservas or not maior or not cap or fator_armazenamento<100:
        raise ValueError("preflight inválido")
    # Reservas inclui explicitamente inicial, testes, todos mundos,
    # cortes, novas tentativas que precisem persistir outro estado.
    # Margem adicional de bytes por estado, escolhida antes da rodada.
    por_estado=(maior*(100+margem)+99)//100
    payload=reservas*por_estado
    total=ocupado+payload
    # Espaço lógico de branch informado pela API, não pg_database_size.
    # Fator de armazenamento inclui TOAST/índices/futuro overhead.
    storage=(payload*fator_armazenamento+99)//100
    # Uma leitura completa por estado, mais leituras/retries de auditoria.
    egress=(reservas+extras_egresso)*por_estado
    return dict(byte_estado_reservado=por_estado,payload_total=payload,manifesto_projetado=total,
        branch_requerido=storage,egresso_requerido=egress,
        cabe_manifesto=total<=cap,cabe_branch=storage<=branch_disponivel,
        cabe_egresso=egress<=egresso_disponivel,
        pronto=total<=cap and storage<=branch_disponivel and egress<=egresso_disponivel)

def consultar():
    import psycopg
    with psycopg.connect(os.environ["EMERGENCE_CHECKPOINT_DATABASE_URL"],sslmode="require") as c,c.cursor() as q:
        q.execute("SELECT coalesce(sum(bytes_comprimidos),0),max(bytes_comprimidos) FROM emergence_checkpoint.manifesto")
        ocupado,maior=q.fetchone()
        # O limite implantado não é reconfigurado neste script.
        q.execute("SELECT pg_get_functiondef('emergence_checkpoint.guardar_manifesto()'::regprocedure)")
        definicao=q.fetchone()[0]
        # Fail closed if guard was changed: explicitly confirm and
        # revise this version of the preflight before allowing a run.
        if f">{CAP_ATUAL}" not in "".join(definicao.split()):
            raise RuntimeError("limite implantado não confirmado; revisar preflight")
    return int(ocupado), int(maior or 0)

def controle():
    s=26714058
    a=projetar(0,CAP_ATUAL,10,s,0,0,10**10,10**10,100)
    b=projetar(0,CAP_ATUAL,11,s,0,0,10**10,10**10,100)
    c=projetar(0,CAP_ATUAL,16,s,0,0,10**10,10**10,100)
    assert a["pronto"] and b["pronto"] and c["manifesto_projetado"]==427424928 and c["pronto"]
    assert projetar(0,CAP_ATUAL,20,s,0,0,10**10,10**10,100)["pronto"]
    assert not projetar(0,CAP_ATUAL,21,s,0,0,10**10,10**10,100)["pronto"]
    assert projetar(267302537,CAP_ATUAL,10,s,0,0,10**10,10**10,100)["pronto"]
    assert not projetar(267302537,CAP_ATUAL,11,s,0,0,10**10,10**10,100)["pronto"]
    assert not projetar(0,256<<20,11,s,0,0,10**10,10**10,100)["pronto"]
    assert not projetar(0,CAP_ATUAL,2,s,25,3,100,10**10,110)["pronto"]
    assert not projetar(0,CAP_ATUAL,2,s,25,3,10**10,1,110)["pronto"]
    print("S672 preflight: teto 512 MiB, 20 estados hipotéticos cabem, 21 não; 16=427424928 bytes; egress/branch independentes, nenhum dado alterado.")

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--controle",action="store_true")
    for k in ("reservas","maior","margem","extras-egresso","egresso-disponivel","branch-disponivel","fator-armazenamento"):
        p.add_argument("--"+k,type=int)
    a=p.parse_args()
    if a.controle: controle()
    else:
        if any(getattr(a,k.replace("-","_")) is None for k in ("reservas","maior","margem","extras-egresso","egresso-disponivel","branch-disponivel","fator-armazenamento")): p.error("fornecer medidas e reservas explícitas")
        ocupado,maior=consultar()
        out=projetar(ocupado,CAP_ATUAL,a.reservas,max(maior,a.maior),a.margem,a.extras_egresso,a.egresso_disponivel,a.branch_disponivel,a.fator_armazenamento)
        print(json.dumps(out,sort_keys=True))
        if not out["pronto"]: raise SystemExit("capacidade não certificada; não iniciar trecho longo")
