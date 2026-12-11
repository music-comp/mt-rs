import subprocess,sys
p=subprocess.Popen([sys.argv[1],"oth","export"],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
p.stdout.close()
e=p.stderr.read();status=p.wait()
print("child_exit",status,"stderr_hex",e.hex())
assert status==0 and e==b""
