"""Bancada de desempenho e integridade da V19; não executa a campanha científica."""
import argparse
import hashlib
import importlib.metadata
import json
import os
import platform
import resource
import shutil
from pathlib import Path
import subprocess
import sys
import time

V19 = Path(__file__).resolve().parents[1]
MOTOR = V19 / "motor" / "teste_c.py"
GEOMETRIAS = ("faixa790", "faixa263", "compacta263", "compacta790")
# Mesmo conjunto de correções R7 da campanha. Rodada curta de engenharia, não medição de especificidade.
CORRECOES = "territorio,integracao,marca,ocupacao,glia,tiamat"
ESTIMULO = "satie-gymnopedie1-alciatore.ogg"
DURACAO, PAUSA = "15", "0,10"
# O piloto compara bits, não o pico de desempenho. Evitar despacho vetorial
# diferente entre hosts; não se desativa o conjunto básico x86-64 da wheel.
CPU_NUMPY = (
    "SSSE3,SSE41,POPCNT,SSE42,AVX,F16C,FMA3,AVX2,AVX512F,AVX512CD,"
    "AVX512_KNL,AVX512_KNM,AVX512_SKX,AVX512_CLX,AVX512_CNL,AVX512_ICL,"
    "AVX512_SPR,XOP,FMA4"
)


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def setup(geom, estimulos):
    files = [MOTOR, MOTOR.with_name("sdom_c.py"), estimulos / ESTIMULO]
    return dict(geometria=geom, ouvido="esq", correcoes=CORRECOES,
                duracao_s=DURACAO, pausa=PAUSA, bloco_s=5, borda="continua",
                versoes={n: importlib.metadata.version(n) for n in ("numpy","scipy","numba","llvmlite")},
                python=platform.python_version(), maquina=platform.machine(),
                ffmpeg=subprocess.check_output(["ffmpeg", "-version"], text=True).splitlines()[0],
                arquivos={p.name:sha(p) for p in files})


def run(geom, estimulos, dados, etapa, geometria, *, pausa="", rc=0):
    dados.mkdir(parents=True, exist_ok=True)
    med = dados.parent / f"{dados.name}-{etapa}.jsonl"
    env = {k:v for k,v in os.environ.items() if not k.startswith("V19_")}
    env.update(V19_DADOS=str(dados), V19_METRICAS=str(med),
               V19_RAIZ_ESTIMULOS=str(estimulos), V19_CORR=CORRECOES,
               V19_BORDA="continua", V19_BLOCO="5", V19_MAXDUR=DURACAO,
               V19_PREFIXO="bancada", V19_PAUSA=pausa, V19_LIMITE="1800",
               NUMBA_CACHE_DIR=str(dados.parent/"numba"), NUMBA_CPU_NAME="generic",
               NPY_DISABLE_CPU_FEATURES=CPU_NUMPY, OPENBLAS_CORETYPE="Nehalem",
               OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1", MKL_NUM_THREADS="1")
    if geom.startswith("compacta"):
        env["V19_GEOMETRIA"] = str(geometria)
    inicio = time.monotonic()
    result = subprocess.run([sys.executable, "-u", str(MOTOR), geom, "esq", str(estimulos/ESTIMULO)], env=env)
    minfo = Path("/proc/cpuinfo").read_text().splitlines()
    modelo = next((s.split(":", 1)[1].strip() for s in minfo if s.startswith("model name")), "indisponível")
    med.with_suffix(".time").write_text(
        f"elapsed_s={time.monotonic()-inicio:.6f}\n"
        f"peak_child_rss_kib={resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss}\n"
        f"cpu={modelo}\n")
    log = dados / f"bancada-{geom}-esq.log"
    if log.exists():
        print(log.read_text(), end="", flush=True)
    if result.returncode != rc:
        raise SystemExit(f"{etapa}: retorno {result.returncode}; esperado {rc}")
    return med


def resumo(resultados, geom):
    import numpy as np
    jsonpath = resultados / f"bancada-{geom}-esq.json"
    npzpath = jsonpath.with_suffix(".npz")
    result = json.loads(jsonpath.read_text())
    if not result or not result[0]["contadores"]["emissões"] or result[0]["contadores"]["heap cheio"]:
        raise SystemExit("Teste vazio ou fila de eventos esgotada.")
    # Hash sem depender de metadados/compressão ZIP, discriminando tipo e forma de cada array.
    with np.load(npzpath, allow_pickle=False) as z:
        arrays = {k: [z[k].dtype.str, list(z[k].shape), hashlib.sha256(z[k].tobytes()).hexdigest()]
                  for k in sorted(z.files)}
    return {"resultado": result, "arrays": arrays}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("etapa", choices=("partida","retomada"))
    p.add_argument("geometria", choices=GEOMETRIAS)
    p.add_argument("saida", type=Path)
    p.add_argument("--estimulos", type=Path, default=V19/"estimulos")
    a=p.parse_args()
    out, e = a.saida.resolve(), a.estimulos.resolve()
    geom = a.geometria
    out.mkdir(parents=True, exist_ok=True)
    transfer = out/"transferencia"
    ck = f"bancada-{geom}-estado-esq.pkl"
    info = setup(geom, e)
    geometria = transfer/"geometria.npz"
    entrada = transfer/"entrada"
    if a.etapa == "partida":
        transfer.mkdir()
        run(geom, e, out/"direta", "sem-pausa", geometria)
        # Compartilhar a pressão dos microfones já calculada, não a fita de
        # eventos: a retomada continua rodando filtros, transdução e Sdom.
        shutil.copytree(out/"direta"/"entrada", entrada)
        shutil.copytree(entrada, out/"interrompida"/"entrada")
        (transfer/"esperado.json").write_text(json.dumps(resumo(out/"direta", geom)))
        run(geom, e, out/"interrompida", "pausa", geometria, pausa=PAUSA, rc=3)
        log = (out/"interrompida"/f"bancada-{geom}-esq.log").read_text()
        if "pausa (estado salvo): apresentação 1, 10.0 s" not in log:
            raise SystemExit("A saída 3 não foi a pausa planejada aos 10 s.")
        (out/"interrompida"/ck).replace(transfer/ck)
        info["checkpoint_sha256"] = sha(transfer/ck)
        info["entrada_sha256"] = {p.name:sha(p) for p in sorted(entrada.glob("*.npy"))}
        if len(info["entrada_sha256"]) != 3:
            raise SystemExit("Esperados os três arrays da entrada contínua.")
        info["geometria_sha256"] = sha(geometria) if geom.startswith("compacta") else None
        (transfer/"manifesto.json").write_text(json.dumps(info, indent=2))
        print(f"Checkpoint aos 10 s: {(transfer/ck).stat().st_size:,} bytes.")
    else:
        # Só se deve usar o checkpoint gerado pelo job anterior deste mesmo workflow.
        # Pickle não é formato seguro para arquivos de terceiros. SHA verifica integridade, não confiança.
        manifest=json.loads((transfer/"manifesto.json").read_text())
        checksum=manifest.pop("checkpoint_sha256")
        entrada_sha = manifest.pop("entrada_sha256")
        geom_sha = manifest.pop("geometria_sha256")
        if len(entrada_sha) != 3 or entrada_sha != {p.name:sha(p) for p in sorted(entrada.glob("*.npy"))}:
            raise SystemExit("Dados dos microfones divergiram.")
        if geom.startswith("compacta") and sha(geometria) != geom_sha:
            raise SystemExit("A geometria do instante zero divergiu.")
        if manifest != info or sha(transfer/ck) != checksum:
            raise SystemExit("Metadados ou checksum do checkpoint divergiram.")
        target=out/"retomada"
        target.mkdir()
        (transfer/ck).replace(target/ck)
        shutil.copytree(entrada, target/"entrada")
        run(geom, e, target, "retomada", geometria)
        log = (target / f"bancada-{geom}-esq.log").read_text()
        if "retomado: apresentação 1, 10.0 s" not in log:
            raise SystemExit("O motor não retomou do ponto esperado.")
        expected=json.loads((transfer/"esperado.json").read_text())
        actual=resumo(target, geom)
        if actual != expected:
            keys=sorted(k for k in expected["arrays"].keys() | actual["arrays"].keys()
                        if expected["arrays"].get(k) != actual["arrays"].get(k))
            raise SystemExit(f"Retomada divergiu: JSON={expected['resultado'] != actual['resultado']}; arrays={keys}")
        (out/"equivalencia.json").write_text(json.dumps(dict(geometria=geom, identico=True,
            arrays=len(actual["arrays"]), checkpoint_sha256=checksum), indent=2))
        print(f"Retomada idêntica: JSON e {len(actual['arrays'])} arrays.")


if __name__ == "__main__":
    main()
