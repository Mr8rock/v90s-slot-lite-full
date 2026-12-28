"""Build 60 Hz Slot launch assets from the original movies (FFmpeg, python-lz4, NumPy)."""
import argparse
import io
import json
import struct
import subprocess
from pathlib import Path

import numpy as np
import lz4.block


def frames(data, size):
    w, h = size
    return np.frombuffer(data, np.uint8).reshape(-1, h, w, 3)


def interpolate(ffmpeg, anchors, size):
    # Pad before motion estimation: its two-frame lookahead otherwise drops the tail.
    w, h = size
    motion = "format=yuv444p,tpad=stop_mode=clone:stop=3,minterpolate=fps=60:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1:mb_size=8"
    raw = subprocess.check_output([ffmpeg, "-v", "error", "-f", "rawvideo", "-pixel_format", "rgb24",
        "-video_size", f"{w}x{h}", "-framerate", "30", "-i", "-", "-vf", motion,
        "-frames:v", str(len(anchors)*2), "-pix_fmt", "rgb24", "-f", "rawvideo", "-"], input=anchors.tobytes())
    result = frames(raw, size).copy()
    assert len(result) == len(anchors)*2
    result[::2] = anchors
    result[-1] = anchors[-1]
    return result


def to_sixty(ffmpeg, video, size, rate):
    if rate == 30:
        return interpolate(ffmpeg, video, size)
    if rate != 60:
        raise ValueError(f"Expected 30 or 60 fps, got {rate}")
    # Some 60 Hz exports contain duplicate pairs with tiny differences from H.264.
    diffs = np.abs(np.diff(video.astype(np.int16), axis=0)).mean(axis=(1, 2, 3))
    pair = min((0, 1), key=lambda p: diffs[p::2].sum())
    if diffs[pair::2].mean() > 0.12 * diffs[1-pair::2].mean():
        return video
    anchors = video[pair::2]
    smooth = interpolate(ffmpeg, anchors, size)
    result = video.copy()
    for i in range(pair+1, len(video)-1, 2):
        if diffs[i-1] < 0.15:
            result[i] = smooth[i-pair]
    return result


def gba_correct(rgb):
    # gba-color.glsl channel matrix, reference gamma and luminance.
    linear=(rgb.astype(np.float32)/255.)**3.2 * 0.94
    matrix=np.array([[0.82,0.125,0.195],[0.24,0.665,0.075],[-0.06,0.21,0.73]],dtype=np.float32)
    return np.rint(np.clip(linear @ matrix,0.,1.)**(1./2.2)*255.).astype(np.uint8)

def encode(ffmpeg, source, dest, size, level_quiet):
    probe = Path(ffmpeg).with_name("ffprobe" + Path(ffmpeg).suffix)
    meta = json.loads(subprocess.check_output([str(probe), "-v", "error", "-select_streams", "v:0",
            "-show_entries", "stream=avg_frame_rate", "-of", "json", str(source)]))
    num, den = map(int, meta["streams"][0]["avg_frame_rate"].split("/"))
    command = [ffmpeg, "-v", "error", "-i", str(source)]
    w, h = size
    video = frames(subprocess.check_output(command + ["-an", "-vf", f"scale={w}:{h}:flags=area",
        "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]), size)
    video = to_sixty(ffmpeg, video, size, num/den)
    stereo = np.frombuffer(subprocess.check_output(command + ["-vn", "-ac", "2", "-af",
        "aresample=48000:filter_size=128:phase_shift=12:exact_rational=1", "-f", "f32le", "-"]), dtype="<f4")
    peak = np.abs(stereo).max()
    gain = max(1.0, 10**(-9/20) / peak) if level_quiet and peak > 0 else 1.0
    pcm = np.clip(np.rint(stereo.astype(np.float64) * gain * 32768), -32768, 32767).astype("<i2")
    payload = io.BytesIO()
    offsets = [0]
    for frame in video:
        scanout = np.zeros((160,240,4), dtype=np.uint8)
        y, x = (160-h)//2, (240-w)//2
        picture = scanout[y:y+h, x:x+w]
        picture[:,:,:3] = (gba_correct(frame) if dest.stem=="GBA" else frame)[:,:,::-1]
        picture[:,:,3] = 255
        payload.write(lz4.block.compress(scanout.tobytes(), mode="high_compression", compression=9, store_size=False))
        offsets.append(payload.tell())
    header = struct.pack(f"<{len(offsets)+1}I", len(offsets)-1, *offsets)
    dest.write_bytes(header + payload.getvalue() + pcm.tobytes())
    print(f"{dest.stem}: {len(video)} frames at 60 fps, {len(pcm)//2} stereo samples, gain {20*np.log10(gain):.2f} dB", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--gba-source", type=Path)
    parser.add_argument("--ffmpeg", default="ffmpeg")
    args = parser.parse_args()
    target = Path(__file__).resolve().parents[1] / "crates/slot/assets/intro"
    for platform, size in [("GB",(160,144)),("GBC",(160,144)),("GBA",(240,160))]:
        source = args.gba_source if platform == "GBA" and args.gba_source else args.folder / f"{platform}.mp4"
        if platform == "GBA":
            from encode_gba_hd import encode_source
            encode_source(args.ffmpeg, source, target/"GBA.clip")
        else:
            encode(args.ffmpeg, source, target/f"{platform}.clip", size, True)
