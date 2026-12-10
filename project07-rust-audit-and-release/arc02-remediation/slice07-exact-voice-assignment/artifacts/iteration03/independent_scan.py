import pathlib, re, sys, json
root=pathlib.Path(sys.argv[1])
bs=chr(92)
queries=[("assignment_calls", "minimal_movement|VoiceLeading|VoiceMovement|min_voiced_chord_l1"), ("width_and_metric", "total_distance|"+bs+".semitones|voice_leading|positional|PERMS")]
for name,pattern in queries:
 regex=re.compile(pattern)
 for rel in sys.argv[2:]:
  for n,line in enumerate((root/rel).read_text(encoding="utf-8").splitlines(),1):
   if regex.search(line): print(json.dumps([name,rel,n,line],ensure_ascii=False))
