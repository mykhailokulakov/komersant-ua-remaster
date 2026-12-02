import struct,sys
d=open(sys.argv[1],'rb').read()
h=struct.unpack('<14H',d[:28])
hdr=h[4]; cs=h[11]
lp=(cs+hdr)*16
inf=struct.unpack('<8H',d[lp:lp+16])
src=(cs-inf[4]+hdr)*16
pos=src
def w():
    global pos; v=d[pos]|d[pos+1]<<8; pos+=2; return v
def b():
    global pos; v=d[pos]; pos+=1; return v
buf=w(); cnt=16
def bit():
    global buf,cnt
    r=buf&1; buf>>=1; cnt-=1
    if cnt==0: buf=w(); cnt=16
    return r
out=bytearray()
while True:
    if bit(): out.append(b()); continue
    if not bit():
        ln=(bit()<<1|bit())+2; span=b()-256
    else:
        lo=b(); hi=b(); span=(lo|((hi&~7)<<5)|0xe000)-0x10000; ln=(hi&7)+2
        if ln==2:
            ln=b()
            if ln==0: break
            if ln==1: continue
            ln+=1
    for _ in range(ln): out.append(out[span])
open(sys.argv[2],'wb').write(out)
print(len(out), 'entry CS:IP', hex(inf[1]),hex(inf[0]))
