import subprocess,os,sys
r,w=os.pipe();os.close(r)
p=subprocess.run([sys.argv[1],"oth","export"],stdout=w,stderr=subprocess.PIPE);os.close(w)
assert p.returncode==0 and not p.stderr,(p.returncode,p.stderr)
print("Actual pre-closed receiving pipe: quiet status0")
