import subprocess,sys
p=subprocess.Popen([sys.argv[1],"oth","export"],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
p.stdout.close()
e=p.stderr.read();c=p.wait()
print("child_exit",c,"stderr_hex",e.hex())
assert c==0 and e==b""
