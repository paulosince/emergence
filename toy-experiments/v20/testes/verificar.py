"""Testes de configuração e casos mínimos herdados, sem campanha de áudio."""
import json
import os
import pathlib
import subprocess
import sys
import tempfile

PASTA = pathlib.Path(__file__).resolve().parent
EXECUTOR = PASTA.parent / "simulacao" / "rodada_estimulos_auditivos.py"


def main():
    with tempfile.TemporaryDirectory() as temporaria:
        env = dict(os.environ, V20_DADOS=temporaria, V19_CORR="territorio,territorio")
        r = subprocess.run([sys.executable, str(EXECUTOR)], env=env, capture_output=True, text=True)
        if r.returncode == 0 or "correção repetida" not in r.stderr:
            raise RuntimeError(r.stderr or "configuração duplicada não foi rejeitada")
    totais = []
    for teste in ("tiamat", "podas"):
        subprocess.run([sys.executable, str(PASTA / f"teste_{teste}.py")], check=True)
        casos = json.loads((PASTA / "dados" / f"teste-{teste}.json").read_text())
        registros = list(casos.values()) if isinstance(casos, dict) else casos
        julgados = [c for c in registros if c.get("passou") is not None]
        if not julgados or any(c["passou"] is not True for c in julgados):
            raise RuntimeError(f"teste {teste} não passou")
        totais.append(f"{teste}: {len(julgados)}/{len(julgados)}")
    print("Configuração duplicada rejeitada; " + "; ".join(totais))


if __name__ == "__main__":
    main()
