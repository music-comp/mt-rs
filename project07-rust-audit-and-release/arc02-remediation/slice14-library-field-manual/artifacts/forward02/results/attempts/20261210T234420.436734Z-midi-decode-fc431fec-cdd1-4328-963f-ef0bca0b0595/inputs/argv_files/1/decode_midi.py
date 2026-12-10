import sys,json,struct,hashlib
from pathlib import Path
path=Path(sys.argv[1]); data=path.read_bytes(); cursor=0
assert data[:4]==b'MThd'
header_length=int.from_bytes(data[4:8],'big'); assert header_length==6
fmt,tracks,division=struct.unpack('>HHH',data[8:14]); cursor=14
result={'file':str(path),'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data),'hex':data.hex(),'format':fmt,'tracks':tracks,'ticks_per_quarter':division,'decoded_tracks':[]}
for ti in range(tracks):
    assert data[cursor:cursor+4]==b'MTrk'
    size=int.from_bytes(data[cursor+4:cursor+8],'big'); start=cursor+8; end=start+size; cursor=start
    absolute=0; events=[]; running=None
    def vlq():
        global cursor
        n=0
        for _ in range(4):
            b=data[cursor];cursor+=1;n=(n<<7)|(b&127)
            if not b&128:return n
        raise ValueError('overlong variable-length integer')
    while cursor<end:
        delta=vlq();absolute+=delta
        status=data[cursor]
        if status>=128:cursor+=1
        else:assert running is not None;status=running
        item={'delta':delta,'tick':absolute}
        if status==255:
            kind=data[cursor];cursor+=1; length=vlq();payload=data[cursor:cursor+length];cursor+=length
            item.update(type='meta',meta_type=kind,payload_hex=payload.hex())
            if kind==81:item['microseconds_per_quarter']=int.from_bytes(payload,'big')
            if kind==88:item['time_signature']=[payload[0],2**payload[1]]
        elif status in (240,247):
            length=vlq();cursor+=length;item.update(type='sysex')
        else:
            running=status;kind=status>>4;channel=status&15
            length=1 if kind in (12,13) else 2;payload=list(data[cursor:cursor+length]);cursor+=length
            item.update(type={8:'note_off',9:'note_on',12:'program_change'}.get(kind,'channel'),channel=channel,values=payload)
        events.append(item)
    assert cursor==end
    result['decoded_tracks'].append({'index':ti,'chunk_bytes':size,'end_tick':absolute,'events':events})
assert cursor==len(data)
# Literal check for the requested Q777/A7 quarter-note realization.
assert (fmt,tracks,division)==(1,2,480)
notes=[e for t in result['decoded_tracks'] for e in t['events'] if e['type']=='note_on']
assert [(e['channel'],e['values'],e['tick']) for e in notes]==[(0,[n,80],0) for n in [105,112,119,126]]
offs=[e for t in result['decoded_tracks'] for e in t['events'] if e['type']=='note_off']
assert [(e['values'],e['tick']) for e in offs]==[([n,0],480) for n in [105,112,119,126]]
assert any(e.get('microseconds_per_quarter')==500000 for t in result['decoded_tracks'] for e in t['events'])
print(json.dumps(result,indent=2))
