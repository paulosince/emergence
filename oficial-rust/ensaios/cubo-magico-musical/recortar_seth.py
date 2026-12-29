"""60 s de fala de Anil Seth. Fonte oficial SDG Academy/SDSN.
Recorte somente de trecho falado (100-160 s), fora da abertura/encerramento
com tema musical, segundo transcrição temporal oficial. Atribuição em LICENCA-SETH.md.
Sem TTS, sem alteração de voz, sem execução de V18 antes da aprovação."""
import json,subprocess,pathlib,hashlib,urllib.request
H=pathlib.Path(__file__).resolve().parent
URL="https://www.buzzsprout.com/1648477/episodes/10543716-season-2-episode-5-anil-seth-being-you-a-new-science-of-consciousness.mp3"
TRANS="https://www.buzzsprout.com/1648477/10543716/transcript.json"
start=100; end=160
req=urllib.request.Request(TRANS,headers={"User-Agent":"EMERGENCE-research/1.0"})
d=json.load(urllib.request.urlopen(req,timeout=45))
seg=[s for s in d["segments"] if s["endTime"]>start and s["startTime"]<end]
assert seg and {s["speaker"] for s in seg}=={"SPEAKER_01"}
# Read just selected interval using remote seek, not full recording.
out=H/"anil-seth-being-you-60s.wav"
subprocess.run(["ffmpeg","-hide_banner","-loglevel","error","-ss",str(start),"-i",URL,"-t","60","-vn","-map","0:a:0","-c:a","pcm_s16le","-y",str(out)],check=True,timeout=120)
probe=json.loads(subprocess.check_output(["ffprobe","-v","error","-show_format","-show_streams","-of","json",str(out)]))
st=probe["streams"][0]; dur=float(probe["format"]["duration"]);assert abs(dur-60)<.05
meta={"status":"candidato para aprovação auditiva; não é endosso do pesquisador","source":URL,"transcript":TRANS,"source_page":"https://bookclubwithjeffreysachs.buzzsprout.com/1648477/episodes/10543716-season-2-episode-5-anil-seth-being-you-a-new-science-of-consciousness","official_video":"https://www.youtube.com/watch?v=NQJCp7j8gtI","license_reference":"https://sdgacademy.org/faqs/","license":"CC BY-NC-SA (publicação oficial do vídeo); CC BY-NC 4.0 política geral da SDG Academy; aplicar BY-NC-SA 4.0 ao recorte por cautela","speaker":"Anil Seth (SPEAKER_01 no transcript oficial)","segment_start_s":start,"segment_end_s":end,"speaker_turn_s":[95.6,165.52],"duration_s":dur,"sample_rate":int(st["sample_rate"]),"channels":int(st["channels"]),"sha256":hashlib.sha256(out.read_bytes()).hexdigest(),"transformations":"seek e recorte temporal; decodificação PCM 16-bit; sem normalização, sem música adicionada"}
(H/"anil-seth-60s.json").write_text(json.dumps(meta,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(meta,ensure_ascii=False))
