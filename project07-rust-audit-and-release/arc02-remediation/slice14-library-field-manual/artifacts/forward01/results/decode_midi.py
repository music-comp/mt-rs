#!/usr/bin/env python3
"""Small strict SMF decoder for this lesson's MIDI artifact, with full events."""
import hashlib,json,pathlib,struct,sys
path=pathlib.Path(sys.argv[1]); data=path.read_bytes()
assert data[:4]==b'MThd'; length=struct.unpack('>I',data[4:8])[0]
fmt,count,division=struct.unpack('>HHH',data[8:14]); pos=8+length
tracks=[]
def vlq(buf,i):
    value=0
    for _ in range(4):
        byte=buf[i];i+=1;value=(value<<7)|(byte&127)
        if byte<128:return value,i
    raise ValueError('VLQ exceeds four bytes')
for index in range(count):
    assert data[pos:pos+4]==b'MTrk'; size=struct.unpack('>I',data[pos+4:pos+8])[0]
    buf=data[pos+8:pos+8+size];pos+=8+size;i=0;tick=0;running=None;events=[]
    while i<len(buf):
        delta,i=vlq(buf,i);tick+=delta
        status=buf[i]
        if status>=128:i+=1
        else:
            assert running is not None;status=running
        event={'delta':delta,'tick':tick,'status_hex':f'{status:02x}'}
        if status==255:
            typ=buf[i];i+=1;n,i=vlq(buf,i);payload=buf[i:i+n];i+=n
            event.update(kind='meta',type_hex=f'{typ:02x}',data_hex=payload.hex())
            if typ==81:event['microseconds_per_quarter']=int.from_bytes(payload,'big')
            if typ==88:event['time_signature']=[payload[0],2**payload[1],payload[2],payload[3]]
            running=None
        elif status in (240,247):
            n,i=vlq(buf,i);event.update(kind='sysex',data_hex=buf[i:i+n].hex());i+=n;running=None
        else:
            assert status<240;running=status;kind=status>>4;channel=status&15
            n=1 if kind in (12,13) else 2;payload=list(buf[i:i+n]);i+=n
            event.update(kind={8:'note_off',9:'note_on',12:'program_change'}.get(kind,'channel'),channel=channel,data=payload)
        events.append(event)
    tracks.append({'index':index,'bytes':size,'ending_tick':tick,'events':events})
assert pos==len(data)
result={'path':str(path),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),'header_hex':data[:14].hex(),'format':fmt,'track_count':count,'ticks_per_quarter':division,'tracks':tracks}
assert (fmt,count,division)==(1,2,480)
notes=[e for e in tracks[1]['events'] if e['kind']=='note_on']
offs=[e for e in tracks[1]['events'] if e['kind']=='note_off']
assert [e['data'] for e in notes]==[[105,80],[112,80],[119,80],[126,80]]
assert [e['tick'] for e in notes]==[0]*4
assert [e['data'] for e in offs]==[[105,0],[112,0],[119,0],[126,0]]
assert [e['tick'] for e in offs]==[480]*4
assert tracks[1]['ending_tick']==480
print(json.dumps(result,indent=2))
