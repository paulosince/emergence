"""Validação de fronteira e do formato; não é rodada de simulação."""
import gzip
import json
import struct
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from rotas_cpro import saidas_cpro

def falsos_registros():
    with TemporaryDirectory() as tmp:
        prefixo = Path(tmp)/"teste"
        arq_json = prefixo.with_suffix(".json")
        arq_gz = prefixo.with_suffix(".upro.gz")
        meta = {
            "rows": [{"band": 2, "id": 1, "b": 1., "last": 1, "passou": 2.},
                     {"band": 2, "id": 3, "b": 1., "last": -1}],
            "metrics": {"ear": 1, "ear_x_direction": -1, "reference_mm": [0., 2., 3.],
                        "limit": "boca da Cpro", "step": 20, "pontos_registrados": 2,
                        "pares_com_penetracao": 0}
        }
        arq_json.write_text(json.dumps(meta))
        cab = struct.pack("<4sIQ", b"UPRO", 1, 2)
        primeiro = struct.pack("<ddddII", 3., 1., 4., 1., 0, 0)
        segundo = struct.pack("<ddddII", 6., 1., 8., 2., 0, 0)
        payload = cab + primeiro + segundo
        arq_gz.write_bytes(gzip.compress(payload))
        rotas = saidas_cpro(prefixo)
        assert set(rotas) == {(1, 2, 1)}
        saida = rotas[(1, 2, 1)]
        assert saida.comprimento_mm == .005 and saida.abertura_s == 2.
        assert saida.xyz_atlas_mm == (-.006, 2.001, 3.008)
        for quebrado in (payload[:-1], payload + b"a", payload[:-4] + b"\x01\x00\x00\x00"):
            arq_gz.write_bytes(gzip.compress(quebrado))
            try:
                saidas_cpro(prefixo)
            except ValueError:
                pass
            else:
                raise AssertionError("trilha inválida aceita")

falsos_registros()
if len(sys.argv) == 2:
    p = sys.argv[1]
    try:
        saidas_cpro(p)
    except ValueError as e:
        assert "corte intermediário" in str(e)
    else:
        raise AssertionError("corte intermediário aceito como saída")
    assert not saidas_cpro(p, aceitar_corte_para_auditoria=True)
print("OK: cadeia, arclength, transformação de atlas e distinção corte/saída")
