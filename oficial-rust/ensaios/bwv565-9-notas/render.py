"""Estímulo candidato, não execução oficial da V21.
Fonte: Bach-Gesellschaft-Ausgabe, vol. XV, Wilhelm Rust, 1867, p. 267,
https://s9.imslp.org/files/imglnks/usimg/f/f4/IMSLP01335-BWV0565.pdf
Leitura da mesma edição em partitura de domínio público:
https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1780
Realização explícita do ornamento inicial, duas oitavas escritas.
Sem gravação de terceiros. Os tempos são escolhas de interpretação, não marcações metronômicas de Bach.
Nenhuma transdução ou agrupamento é executado por este arquivo.
"""
import array, hashlib, json, math, pathlib, sys, wave
folder = pathlib.Path(__file__).resolve().parent
SR = 48_000
# Nove ataques melódicos incluindo o ornamento inicial;
# cada ataque traz a oitava inferior escrita. As três primeiras
# durações e a pausa seguem o recorte comparativo de 25/12.
eventos = [
    ("A",81,0.00,0.110), ("G",79,0.110,0.110), ("A",81,0.220,1.100),
    ("G",79,1.670,0.105), ("F",77,1.780,0.105), ("E",76,1.890,0.105),
    ("D",74,2.000,0.105), ("C#",73,2.110,0.105), ("D",74,2.220,0.225),
]
duration = 3.08
n = round(duration*SR)
mix = [0.0]*n
# Registro de órgão por síntese aditiva, sem vibrato nem reverberação,
# para que a espacialização possa ser produzida pela própria V18.
partials = [(1,1.0),(2,0.48),(3,0.25),(4,0.14),(5,0.082),
            (6,0.05),(7,0.026),(8,0.018)]
for nome, midi, start, hold in eventos:
    idx = round(start*SR)
    env_len = round((hold+0.036)*SR)
    for pitch, weight in ((midi,0.77),(midi-12,1.0)):
        freq = 440.0 * 2.0**((pitch-69)/12.0)
        harmonics = [(k,a) for k,a in partials if k*freq<SR/2]
        # Não adicionar efeitos de sala ou fonte secundária de áudio.
        for i in range(env_len):
            t = i/SR
            if idx+i >= n:
                break
            if t<0.008:
                env=0.5-0.5*math.cos(math.pi*t/0.008)
            elif t<hold:
                env=1.0
            else:
                env=max(0.0,0.5+0.5*math.cos(math.pi*min(1.0,(t-hold)/0.036)))
            y=sum(a*math.sin(2*math.pi*k*freq*t + 0.13*k*k) for k,a in harmonics)
            mix[idx+i]+=weight*env*y
peak = max(abs(x) for x in mix)
scale = 0.80/peak
pcm = array.array("h", [round(x*scale*32767) for x in mix])
if sys.byteorder != "little":
    pcm.byteswap()
wav=folder/"bwv565-9-notas.wav"
with wave.open(str(wav),"wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
    w.writeframes(pcm.tobytes())
with wave.open(str(wav),"rb") as w:
    assert w.getnchannels()==1 and w.getframerate()==48000 and w.getnframes()==n
assert len(eventos)==9 and max(abs(x) for x in mix)*scale<=0.80000001
metadata={
 "status":"candidato para aprovação auditiva; nenhuma incidência gerada",
 "fonte":"J. S. Bach, BWV 565; Bach-Gesellschaft-Ausgabe XV, Wilhelm Rust, 1867, p. 267",
 "partitura":"https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1780",
 "render":"síntese aditiva própria de órgão, nota escrita em oitavas, ornamentação inicial realizada em três ataques",
 "referencia_hz":440, "sample_rate_hz":SR,"canais":1,"pcm_bits":16,
 "duration_s":duration,"peak_fraction":0.8,
 "eventos":[{"ordem":i+1,"nota":name,"midi_superior":midi,"midi_inferior":midi-12,
            "inicio_s":start,"duracao_s":hold,"f_superior_hz":440*2**((midi-69)/12),"f_inferior_hz":440*2**((midi-81)/12)} for i,(name,midi,start,hold) in enumerate(eventos)],
 "sha256_wav":hashlib.sha256(wav.read_bytes()).hexdigest()
}
(folder/"estimulo.json").write_text(json.dumps(metadata,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
print(json.dumps(metadata,ensure_ascii=False))
