"""Compile the same scoring kernel, then compare warm one-process times on Linux."""
import os
import pathlib
import statistics
import subprocess
import tempfile
import time

root = pathlib.Path(__file__).resolve().parents[1]
src = root / "bench"
commands = {
    "Rust": ["rustc", "-C", "opt-level=3", str(src / "score.rs")],
    "FTLC": ["ftlc-x64-linux", "-O3", str(src / "score.cpp")],
    "GCC": ["g++", "-O3", str(src / "score.cpp")],
    "Blood": ["blood", "build"],
}

def run(args, **kw):
    return subprocess.run(args, capture_output=True, text=True, check=True, **kw).stdout.strip()

with tempfile.TemporaryDirectory() as tmp:
    binaries = {n: os.path.join(tmp, n) for n in commands}
    times = {n: [] for n in commands}
    memory = {n: [] for n in commands}
    builds = {}
    sums = set()
    for name, cmd in commands.items():
        started = time.perf_counter()
        try:
            run(cmd + ["-o", binaries[name]], cwd=src / "blood" if name == "Blood" else src)
        except subprocess.CalledProcessError as e:
            print(e.stdout, e.stderr)
            raise
        builds[name] = time.perf_counter() - started
        sums.add(run([binaries[name]]))
    assert len(sums) == 1 and next(iter(sums)).isdigit(), sums
    print("Checksum", sums.pop())
    for i in range(20):
        names = list(commands)
        for name in names[i % len(names):] + names[:i % len(names)]:
            before = time.perf_counter()
            proc = subprocess.run(["/usr/bin/time", "-f", "%M", binaries[name]],
                                  check=True, text=True, capture_output=True)
            times[name].append((time.perf_counter() - before) * 1000)
            memory[name].append(int(proc.stderr.strip()))
    for name, values in times.items():
        print(name, "build_s %.3f median_ms %.2f p95_ms %.2f max_rss_KiB %d bytes %d" %
              (builds[name], statistics.median(values), sorted(values)[18],
               max(memory[name]), os.path.getsize(binaries[name])))
