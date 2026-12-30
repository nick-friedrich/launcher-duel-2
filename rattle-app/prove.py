"""Checks Rattle's logic once, then proves one library crate. The port's own script only takes programs with a `main`."""
import subprocess, sys, time
from pathlib import Path
root, src, proof = (Path(p).resolve() for p in sys.argv[1:4])
sys.path.insert(0, str(root / "rattle/bootstrap/macos"))
import prove_macos as p
hashes, checked, libs = p.ensure_checked_logic(root / "build/rattle", root / "build/logic-cache", 4)
cmd = [root / "build/rattle", "theorem", "--target", "arm64-macos", "--crate-name", "pick", "--output", root / "build/pick.theorem",
       "--checked-logic", checked, "--logic-hashes", hashes, "--threads", "4"]
for name, folder in libs: cmd += ["--logic", f"{name}={folder}"]
start = time.monotonic()
done = subprocess.run([*map(str, cmd), "--antt", f"Lib.antt={proof}", "--untracked", str(src)], cwd=root / "rattle")
if done.returncode: sys.exit("NOT PROVED")
print(f"PROVED in {time.monotonic() - start:.1f} s: {src.name}")
