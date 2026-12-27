#!/usr/bin/env python3
"""
Builds assets/sounds.pak (format: PCSND001) preserving original clips 0..42
and appending curated real wildlife & organic foley clips 43..78 as 44.1kHz mono u-law.
"""
import os
import struct
import wave

SAMPLE_RATE = 44100
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ORIG_PAK = os.path.join(ROOT, "scratch", "sound_src_2_0", "orig_sounds_43.pak")
WAV_DIR = os.path.join(ROOT, "scratch", "sound_src_2_0", "curated_wav")
OUT_PAK = os.path.join(ROOT, "assets", "sounds.pak")

# (clip_index, filename, playback_peak_scale)
# Peak scales are calibrated to match the loudness envelope of clips 0..42
NEW_CLIPS = [
    (43, "43_SiameseMeow1.wav", 0.46),
    (44, "44_KittenMew1.wav",   0.38),
    (45, "45_PurrDeep.wav",     0.22),
    (46, "46_LionRoar1.wav",    0.50),
    (47, "47_LionRoar2.wav",    0.48),
    (48, "48_LionGrunt.wav",    0.34),
    (49, "49_TigerRoar1.wav",   0.50),
    (50, "50_TigerRoar2.wav",   0.48),
    (51, "51_TigerChuff.wav",   0.32),
    (52, "52_WolfHowl1.wav",    0.46),
    (53, "53_WolfHowl2.wav",    0.42),
    (54, "54_FoxBark1.wav",     0.44),
    (55, "55_FoxBark2.wav",     0.44),
    (56, "56_LionGrunt2.wav",   0.36),
    (57, "57_CapyChirp2.wav",   0.30),
    (58, "58_GiantPanda1.wav",  0.42),
    (59, "59_RedPanda1.wav",    0.42),
    (60, "60_CapyChirp1.wav",   0.42),
    (61, "61_BambooMunch.wav",  0.22),
    (62, "62_DuckQuack1.wav",   0.46),
    (63, "63_DuckQuack2.wav",   0.44),
    (64, "64_FrogCroak1.wav",   0.44),
    (65, "65_FrogCroak2.wav",   0.44),
    (66, "66_FrogChorus.wav",   0.20),
    (67, "67_PenguinCall1.wav", 0.42),
    (68, "68_PenguinCall2.wav", 0.34),
    (69, "69_WaterBloop1.wav",  0.38),
    (70, "70_WaterBloop2.wav",  0.38),
    (71, "71_WaterSplash.wav",  0.28),
    (72, "72_WaterLoop.wav",    0.18),
    (73, "73_ShellClick1.wav",  0.34),
    (74, "74_ShellClick2.wav",  0.28),
    (75, "75_ShellClack.wav",   0.38),
    (76, "76_LeafScurry1.wav",  0.20),
    (77, "77_GravelTap.wav",    0.28),
    (78, "78_ShellClick3.wav",  0.36),
]


def rust_decode_ulaw_byte(u: int) -> float:
    """Exact mirror of decode_ulaw_byte in src/audio.rs."""
    u = (~u) & 0xFF
    sign = -1.0 if (u & 0x80) != 0 else 1.0
    exp = (u >> 4) & 0x07
    mant = u & 0x0F
    mag = (((mant << 3) + 0x84) << exp) - 0x84
    return sign * (mag / 32768.0)


def build_ulaw_encoder():
    # Match every signed 16-bit PCM value to the closest decoded u-law level.
    lut = [rust_decode_ulaw_byte(i) for i in range(256)]
    pos = sorted([(lut[i], i) for i in range(256) if lut[i] >= 0.0], key=lambda x: x[0])
    neg = sorted([(lut[i], i) for i in range(256) if lut[i] <= 0.0], key=lambda x: x[0])

    import bisect
    pos_vals = [x[0] for x in pos]
    neg_vals = [x[0] for x in neg]

    def encode_pcm16(samples):
        out = bytearray(len(samples))
        for idx, s in enumerate(samples):
            v = s / 32768.0
            if v >= 0.0:
                k = bisect.bisect_left(pos_vals, v)
                if k == 0:
                    out[idx] = pos[0][1]
                elif k >= len(pos):
                    out[idx] = pos[-1][1]
                else:
                    out[idx] = pos[k - 1][1] if (v - pos_vals[k - 1]) <= (pos_vals[k] - v) else pos[k][1]
            else:
                k = bisect.bisect_left(neg_vals, v)
                if k == 0:
                    out[idx] = neg[0][1]
                elif k >= len(neg):
                    out[idx] = neg[-1][1]
                else:
                    out[idx] = neg[k - 1][1] if (v - neg_vals[k - 1]) <= (neg_vals[k] - v) else neg[k][1]
        return bytes(out)

    return encode_pcm16


def read_orig_clips():
    src = ORIG_PAK if os.path.exists(ORIG_PAK) else OUT_PAK
    with open(src, "rb") as f:
        data = f.read()
    assert data[:8] == b"PCSND001"
    cnt = struct.unpack("<I", data[8:12])[0]
    assert cnt >= 43, f"expected >=43 base clips, got {cnt}"
    clips = []
    for i in range(43):
        off, length, peak = struct.unpack_from("<IIf", data, 12 + i * 12)
        clips.append((data[off : off + length], peak))
    return clips


def main():
    clips = read_orig_clips()
    encode_pcm16 = build_ulaw_encoder()

    for idx, fname, peak in NEW_CLIPS:
        assert idx == len(clips), f"unexpected clip index {idx} != {len(clips)}"
        wpath = os.path.join(WAV_DIR, fname)
        with wave.open(wpath, "rb") as wf:
            assert wf.getnchannels() == 1 and wf.getframerate() == SAMPLE_RATE and wf.getsampwidth() == 2, wpath
            n = wf.getnframes()
            samples = struct.unpack(f"<{n}h", wf.readframes(n))
        # Normalize WAV to full-scale [-32767, 32767] so u-law uses full dynamic range,
        # and store desired playback gain in peak_scale.
        mx = max((abs(s) for s in samples), default=1)
        if mx > 0:
            scale = 32767.0 / mx
            samples = [max(-32767, min(32767, int(round(s * scale)))) for s in samples]
        ulaw = encode_pcm16(samples)
        assert len(ulaw) > 4000, f"{fname} too short ({len(ulaw)} bytes)"
        clips.append((ulaw, float(peak)))

    total = len(clips)
    header_size = 12 + total * 12
    offset = header_size
    toc = bytearray()
    payload = bytearray()
    for blob, peak in clips:
        toc.extend(struct.pack("<IIf", offset, len(blob), peak))
        payload.extend(blob)
        offset += len(blob)

    tmp = OUT_PAK + ".tmp"
    with open(tmp, "wb") as f:
        f.write(b"PCSND001")
        f.write(struct.pack("<I", total))
        f.write(toc)
        f.write(payload)
    os.replace(tmp, OUT_PAK)
    print(f"Wrote {OUT_PAK}: {total} clips, {os.path.getsize(OUT_PAK)} bytes")


if __name__ == "__main__":
    main()
