import struct,subprocess,sys
from pathlib import Path
import lz4.block,numpy as np
def encode_source(ffmpeg, source, dest):
 audio=subprocess.check_output([ffmpeg,'-loglevel','error','-i',str(source),'-vn','-ac','2','-af','aresample=48000:filter_size=128:phase_shift=12:exact_rational=1','-f','f32le','-'])
 pcm=np.clip(np.rint(np.frombuffer(audio,'<f4').astype(np.float64)*32768),-32768,32767).astype('<i2').tobytes()
 p=subprocess.Popen([ffmpeg,'-loglevel','error','-i',str(source),'-an','-vf','fps=60,scale=480:320:flags=lanczos','-pix_fmt','rgb24','-f','rawvideo','-'],stdout=subprocess.PIPE)
 chunks=[];offset=[0]
 # A luminance transfer curve preserves neutral glyph edges.
 lut=np.rint(255*(np.arange(256)/255.)**1.13).astype(np.uint8)
 while True:
  raw=p.stdout.read(480*320*3)
  if not raw:break
  a=lut[np.frombuffer(raw,np.uint8)].reshape(320,480,3)
  b=np.empty((320,480,4),np.uint8);b[:,:,:3]=a[:,:,::-1];b[:,:,3]=255
  chunks.append(lz4.block.compress(b.tobytes(),store_size=False))
  offset.append(offset[-1]+len(chunks[-1]))
 assert p.wait()==0 and chunks
 dest.write_bytes(struct.pack('<I',len(chunks))+struct.pack(f'<{len(offset)}I',*offset)+b''.join(chunks)+pcm)
if __name__=='__main__':encode_source(sys.argv[1],Path(sys.argv[2]),Path(sys.argv[3]))
