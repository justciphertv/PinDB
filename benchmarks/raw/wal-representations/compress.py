"""Per-frame zlib compression of the compact images dumped by `pinprofile walproto`."""
import glob, os, struct, sys, time, zlib
print("workload,frames,compact_bytes,deflate1_bytes,deflate6_bytes,deflate1_ratio,deflate1_us_per_frame,inflate_us_per_frame")
for path in sorted(glob.glob(os.path.join(sys.argv[1], "**", "dump-*.bin"), recursive=True)):
    data = open(path, "rb").read()
    frames, at = [], 0
    while at < len(data):
        (n,) = struct.unpack_from("<I", data, at); frames.append(data[at + 4: at + 4 + n]); at += 4 + n
    t = time.perf_counter(); c1 = [zlib.compress(f, 1) for f in frames]; e1 = time.perf_counter() - t
    c6 = [zlib.compress(f, 6) for f in frames]
    t = time.perf_counter(); [zlib.decompress(c) for c in c1]; d1 = time.perf_counter() - t
    raw = sum(map(len, frames)); a = sum(map(len, c1)); b = sum(map(len, c6))
    name = os.path.basename(path)[5:-4]
    print(f"{name},{len(frames)},{raw},{a},{b},{a / raw:.3f},{e1 / len(frames) * 1e6:.1f},{d1 / len(frames) * 1e6:.1f}")
