"""Recorte de fala científica licenciada; não é transdução."""
import json,pathlib,hashlib,subprocess
H=pathlib.Path(__file__).resolve().parent
u="https://upload.wikimedia.org/wikipedia/commons/2/2a/Learning_%28and_compressing%29_stochastic_sequences_of_events_by_the_brain.webm"
out=H/"claudia-vargas-neuromat-60s.wav"
t=120
# Apenas o intervalo de fala, sem introdução/encerramento e sem música adicionada.
subprocess.run(["ffmpeg","-hide_banner","-loglevel","warning","-user_agent","EMERGENCE-research/1.0 (noncommercial research; public licensed lecture)","-ss",str(t),"-i",u,"-t","60","-map","0:a:0","-vn","-c:a","pcm_s16le","-y",str(out)],check=True,timeout=120)
pr=json.loads(subprocess.check_output(["ffprobe","-v","error","-show_streams","-show_format","-of","json",str(out)]))
st=pr["streams"][0];dur=float(pr["format"]["duration"]);assert abs(dur-60)<.05
meta={"status":"candidato a aprovação auditiva; não houve transdução","palestrante":"Claudia D. Vargas","titulo":"Learning (and compressing) stochastic sequences of events by the brain","autor":"CEPID NeuroMat / RIDC NeuroMat","evento":"8th International Conference on Mathematical Neuroscience (ICMNS 2022)","source_page":"https://commons.wikimedia.org/wiki/File:Learning_(and_compressing)_stochastic_sequences_of_events_by_the_brain.webm","source_media":u,"source_date":"2022-07-12","licenca":"CC BY-SA 4.0","license_url":"https://creativecommons.org/licenses/by-sa/4.0/","alteracoes":"extracao de faixa de audio, recorte 120–180s, decodificacao PCM 16-bit sem ganho ou reverb","start_s":t,"end_s":t+60,"duration_s":dur,"sample_rate":int(st["sample_rate"]),"channels":int(st["channels"]),"sha256":hashlib.sha256(out.read_bytes()).hexdigest()}
(H/"claudia-vargas-60s.json").write_text(json.dumps(meta,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(meta,ensure_ascii=False))
