"""Roda a borda V18 sem mudanças (mesma cena, calibração e motor) no trecho pedido,
com capacidade de eventos maior (só tamanho de memória) e grava uma orelha por arquivo."""
import sys, json, time, os, numpy as np
B_DIR = "/home/claude/emergence/toy-experiments/v18/borda"
sys.path.insert(0, B_DIR); os.chdir(B_DIR)
import cena, coclea, pontos, motor
ini, dur, cap, outdir = float(sys.argv[1]), float(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
par = json.load(open("calibracao.json"))["parametros"]
P = pontos.construir(); t0 = time.time()
mic, _, nivel = cena.microfones(ini, dur, None, cru=True)
ATEN = coclea.atenuacao_reflexo(nivel)
print(f"atenuação máx {ATEN.max():.1f} dB; nível máx {nivel.max():.1f} dB SPL", flush=True)
for ear in ("esq", "dir"):
    D = coclea.comando(mic[ear], reflexo_db=ATEN)
    Bd = motor.Borda(P, par)
    ev = Bd.rodar(D, 0.0, cap=cap)
    T = np.concatenate([e[0] for e in ev]); F = np.concatenate([np.full(len(e[0]), b, np.int8) for b, e in enumerate(ev)])
    K = np.concatenate([e[1] for e in ev]).astype(np.int16); M = np.concatenate([e[2] for e in ev]).astype(np.float32)
    del ev
    o = np.argsort(T, kind="stable")
    rec = np.empty(len(T), dtype=[("t","<f8"),("f","<u2"),("k","<u2"),("m","<f4")])
    rec["t"]=T[o]; rec["f"]=F[o]; rec["k"]=K[o]; rec["m"]=M[o]
    rec.tofile(f"{outdir}/incidencias-{ear}-{ini:g}-{dur:g}.bin"); del rec
    np.savez(f"{outdir}/meta-{ear}-{ini:g}-{dur:g}.npz", cont=Bd.cont.copy(),
             cap=np.array([len(p["limiar_db"]) for p in P]), fc=coclea.centros(), aten_max=float(ATEN.max()))
    print(ear, f"{len(T):,} incidências", f"{time.time()-t0:.1f} s", flush=True)
    del T, F, K, M, o
