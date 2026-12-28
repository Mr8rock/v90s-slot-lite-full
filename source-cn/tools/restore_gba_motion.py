"""Restore 60 Hz motion to the 480x320 R26 GBA clip. Leave PCM and timing intact."""
import struct
import subprocess
import sys
from pathlib import Path

import lz4.block
import numpy as np

width, height = 480, 320
ffmpeg, source, target = sys.argv[1:]
blob = Path(source).read_bytes()
count, = struct.unpack_from("<I", blob)
offsets = struct.unpack_from(f"<{count + 1}I", blob, 4)
base = 4 * (count + 2)
def decode(i):
    raw = lz4.block.decompress(blob[base+offsets[i]:base+offsets[i+1]], uncompressed_size=width*height*4)
    return np.frombuffer(raw, np.uint8).reshape(height,width,4)

# In R26, each odd frame starts a new 30 Hz sample. Pad the lookahead
# at the end so minterpolate can flush the last real pair.
anchors = [decode(i) for i in range(1,count,2)]
stream = b"".join(a[:,:,:3].tobytes() for a in anchors + anchors[-1:]*3)
cmd = [ffmpeg,"-v","error","-f","rawvideo","-pixel_format","bgr24","-video_size","480x320","-framerate","30","-i","pipe:0",
       "-vf","format=yuv444p,minterpolate=fps=60:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1:scd=fdiff",
       "-pix_fmt","bgr24","-f","rawvideo","pipe:1"]
output = subprocess.run(cmd,input=stream,stdout=subprocess.PIPE,check=True).stdout
interp = np.frombuffer(output,np.uint8).reshape(-1,height,width,3)
def difference(a,b):
    return np.abs(a.astype(np.int16)-b).mean()
new_offsets=[0]
parts=[]
changed=0
for i in range(count):
    frame=decode(i)
    if 0<i<count-1 and i%2==0:
        a,b=anchors[i//2-1][:,:,:3],anchors[i//2][:,:,:3]
        span=difference(a,b)
        if span>0.04 and difference(frame[:,:,:3],a)<0.21*span:
            # Apply the interpolation displacement relative to the two converted
            # anchor samples. This cancels any RGB/YUV conversion offset.
            j=i-1
            mid=(a.astype(np.float32)+b)*0.5 + interp[j].astype(np.float32)-(interp[j-1].astype(np.float32)+interp[j+1])*0.5
            frame=frame.copy()
            frame[:,:,:3]=np.clip(mid.round(),0,255).astype(np.uint8)
            changed+=1
    packed=lz4.block.compress(frame.tobytes(),store_size=False)
    parts.append(packed)
    new_offsets.append(new_offsets[-1]+len(packed))
assert changed>70
Path(target).write_bytes(struct.pack("<I",count)+struct.pack(f"<{count+1}I",*new_offsets)+b"".join(parts)+blob[base+offsets[-1]:])
print(f"{count} frames, reconstructed {changed} intermediate frames")
