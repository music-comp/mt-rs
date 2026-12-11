from native import HERE,OWN,run
cwd=OWN/'g01-work';mt=str(OWN/'install/bin/mt')
for label,args,status in [
 ('installed-version',['--version'],0),('installed-cb',['chord','Cb','Major'],0),
 ('installed-export',['oth','export'],0),('installed-geodesic',['oth','geodesic-distribution','--from-pcs','0,2,7,9','--format','json'],0),
 ('installed-application-negative',['oth','modes','--orbit','Q777suffix','--opening','1'],1),
 ('installed-usage-negative',['oth','modes','--opening','300'],2)]:run(label,[mt,*args],cwd,expected=status)
run('installed-closed-pipe',[mt,'oth','export'],cwd,closed_pipe=True)
