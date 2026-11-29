"""V0.19 — A07/A08: Uints criadas em território cheio (não entram em mem). Quando uma delas dispara sem ramo adiante, o fracasso
é comparado no território com k = 0 (o emissor não é achado em mem), e as coincidências são creditadas ao par (membro 0, outro).
Estimativa (só leitura): pares com o membro 0 do território criados depois da primeira Uint 'de fora' daquele território."""
import json, pickle, pathlib, sys
import numpy as np
D = pathlib.Path(__file__).resolve().parent.parent / "motor" / "dados"; out = {}
for b in ["faixa790", "faixa263", "compacta263"]:
    d = np.load(D / f"principal-{b}-esq.npz"); st = pickle.load(open(D / f"principal-{b}-estado-esq.pkl", "rb")); N = int(d["N"])
    mem, nmem, eu = st["mem"], st["nmem"], st["S"]["eu"]; ut = d["log_u"][:, 0]; nU = len(ut)
    membro = np.zeros(N + nU, bool)
    for U in range(len(nmem)): membro[mem[U, :nmem[U]]] = True
    fora = np.flatnonzero(~membro[N:]) ; t_fora = {}
    for u in fora:
        U = eu[N + u]; t_fora[U] = min(t_fora.get(U, np.inf), ut[u])
    p_a, p_b, pt = d["p_a"], d["p_b"], d["p_t"]; suspeitos = 0; suspeitos_entrada = 0
    for U, t0 in t_fora.items():
        m0 = mem[U, 0]; s = ((p_a == m0) | (p_b == m0)) & (pt > t0); suspeitos += int(s.sum())
        suspeitos_entrada += int((s & (p_a < N) & (p_b < N)).sum())
    out[b] = dict(uints_fora=int(len(fora)), territorios_afetados=len(t_fora), pares_com_membro0_depois=suspeitos,
                  dos_quais_entre_chegadas=suspeitos_entrada, pares_total=int(len(pt)),
                  primeira_uint_de_fora_s=float(min(t_fora.values())) if t_fora else None)
print(json.dumps(out, indent=1)); (pathlib.Path(__file__).parent / "dados" / "fora_de_mem.json").write_text(json.dumps(out, indent=1))
