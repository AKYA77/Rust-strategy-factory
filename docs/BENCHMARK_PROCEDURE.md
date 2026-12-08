# VPS Benchmark Procedure — Rust Strategy Factory

**Target hardware:** 4 vCPU / 8 GB RAM Ubuntu VPS  
**Measurement host:** NOT this document's authoring machine (AMD EPYC, 6 cores, 12 GB RAM)  
**Workload class:** SYNTHETIC_TEST_ONLY — clearly labeled for software profiling only  
**Scientific evidence:** NONE — these measurements do not qualify any strategy

---

## Critical Warning

Existing measurements in `batch3_vps_measurements.jsonl` were taken on an **AMD EPYC processor with 6 cores and 12 GB RAM**. The intended deployment target is **4 vCPU / 8 GB RAM**. These existing measurements are **NOT** proof of target-machine performance. Do not extrapolate them.

Every benchmark below must be executed on the actual target VPS. Synthetic benchmarks are used only for software profiling and are explicitly labeled as such.

---

## Prerequisites

1. Release binary built and installed:
   ```bash
   cargo build --release --locked
   ```
   Binary: `target/release/rust-strategy-factory`

2. No other significant processes running during measurement.

3. Record exact hardware and toolchain:
   ```bash
   echo "=== HARDWARE ==="
   cat /proc/cpuinfo | grep "model name" | head -1
   nproc
   cat /proc/meminfo | grep MemTotal
   echo "=== TOOLCHAIN ==="
   rustc --version
   cargo --version
   echo "=== BINARY ==="
   sha256sum target/release/rust-strategy-factory
   ```

4. Record dataset identity (synthetic only):
   ```bash
   echo "SYNTHETIC_TEST_ONLY generated dataset, 20000 ticks per instrument, 8 instruments"
   echo "Source: generated-no-archive, not real market data"
   ```

---

## 1. Peak and Steady-State RSS

**Procedure:**
```bash
# Start the replay workload in background, capture PID
./target/release/rust-strategy-factory research --workload replay-20k-ticks &
PID=$!

# Sample VmHWM (peak) and VmRSS (steady-state) during execution
while kill -0 $PID 2>/dev/null; do
    grep -E "VmHWM|VmRSS" /proc/$PID/status
    sleep 1
done > rss_samples.txt

# Wait for completion
wait $PID

# Extract peak and final values
echo "=== PEAK RSS (VmHWM max) ==="
awk '/VmHWM/ {if ($2 > max) max=$2} END {print max " kB"}' rss_samples.txt

echo "=== STEADY-STATE RSS (VmRSS last sample) ==="
tail -1 rss_samples.txt | awk '/VmRSS/ {print $2 " kB"}'
```

**Record:** Peak RSS (kB), steady-state RSS (kB), workload, binary hash, hardware.

---

## 2. CPU Utilization and Parallel Worker Behavior

**Procedure:**
```bash
# Record /proc/stat before workload
head -1 /proc/stat > cpu_before.txt

# Run workload with timing
./target/release/rust-strategy-factory candidate-screen --dataset synthetic-20k --workers 4

# Record /proc/stat after workload
head -1 /proc/stat > cpu_after.txt

# Compute utilization
python3 -c "
import re
def parse(path):
    with open(path) as f:
        parts = f.readline().split()[1:]
    vals = [int(x) for x in parts]
    total = sum(vals)
    idle = vals[3] + vals[4]
    return total, idle
tb, ib = parse('cpu_before.txt')
ta, ia = parse('cpu_after.txt')
dt = tb - ta
di = ib - ia
util = 100.0 * (dt - di) / dt if dt > 0 else 0
print(f'CPU utilization: {util:.1f}%')
print(f'Total ticks: {dt}, Idle ticks: {di}')
"
```

**Also test worker scaling:**
```bash
./target/release/rust-strategy-factory candidate-screen --dataset synthetic-20k --workers 1
./target/release/rust-strategy-factory candidate-screen --dataset synthetic-20k --workers 2
./target/release/rust-strategy-factory candidate-screen --dataset synthetic-20k --workers 4
```

**Record:** CPU utilization % per worker count, wall time per worker count, worker_selection decisions (from logs).

---

## 3. Candidate Generation and Evaluation Throughput

**Procedure:**
```bash
START=$(date +%s%N)
./target/release/rust-strategy-factory candidate-screen \
    --dataset synthetic-20k \
    --instruments EURUSD,GBPUSD,USDJPY,USDCHF,USDCAD,AUDUSD,NZDUSD,XAUUSD \
    --output candidate_results.json
END=$(date +%s%N)

WALL_MS=$(( (END - START) / 1000000 ))
CANDIDATES=$(python3 -c "import json; d=json.load(open('candidate_results.json')); print(d.get('candidates', 'unknown'))")

echo "Wall time: ${WALL_MS} ms"
echo "Candidates: $CANDIDATES"
echo "Throughput: $(python3 -c "print(f'${CANDIDATES / (WALL_MS / 1000):.1f} candidates/sec' if str(CANDIDATES).isdigit() else 'N/A')")"
```

**Record:** Wall time (ms), candidate count, throughput (candidates/sec), dataset identity, binary hash.

---

## 4. Historical Tick Replay Throughput

**Procedure:**
```bash
START=$(date +%s%N)
./target/release/rust-strategy-factory replay \
    --dataset synthetic-20k \
    --output replay_results.json
END=$(date +%s%N)

WALL_MS=$(( (END - START) / 1000000 ))
TICKS=20000
TRADES=$(python3 -c "import json; d=json.load(open('replay_results.json')); print(d.get('trades', 'unknown'))")

echo "Wall time: ${WALL_MS} ms"
echo "Ticks: $TICKS"
echo "Trades: $TRADES"
echo "Replay throughput: $(python3 -c "print(f'${TICKS / (WALL_MS / 1000):.1f} ticks/sec' if WALL_MS > 0 else 'N/A')")"
echo "Trade throughput: $(python3 -c "print(f'${TRADES / (WALL_MS / 1000):.1f} trades/sec' if str(TRADES).isdigit() and WALL_MS > 0 else 'N/A')")"
```

**Record:** Wall time (ms), tick count, trade count, throughput metrics, dataset identity.

---

## 5. Full-Horizon Execution Time

**Procedure:**
```bash
START=$(date +%s)
./target/release/rust-strategy-factory full-horizon \
    --dataset synthetic-corpus \
    --output horizon_results.json
END=$(date +%s)

WALL_SEC=$((END - START))
echo "Full-horizon wall time: ${WALL_SEC} seconds"
```

**Record:** Wall time (seconds), dataset identity (synthetic corpus, not real data), number of instruments, number of months.

---

## 6. Database Growth

**Procedure:**
```bash
# Record size before
BEFORE=$(stat -c %s state/research.sqlite 2>/dev/null || echo 0)

# Run a full workload
./target/release/rust-strategy-factory research --workload full-pipeline --dataset synthetic-20k

# Record size after
AFTER=$(stat -c %s state/research.sqlite 2>/dev/null || echo 0)

echo "Database size before: $BEFORE bytes"
echo "Database size after: $AFTER bytes"
echo "Growth: $((AFTER - BEFORE)) bytes"
```

**Record:** Database size before/after (bytes), growth (bytes), number of instruments processed.

---

## 7. Checkpoint and Resume Overhead

**Procedure:**
```bash
# Run workload to completion, measure time
START1=$(date +%s%N)
./target/release/rust-strategy-factory corpus-batch --dataset synthetic-20k --rounds 100
END1=$(date +%s%N)
T1=$(( (END1 - START1) / 1000000 ))

# Interrupt after partial completion, then resume
START2=$(date +%s%N)
./target/release/rust-strategy-factory corpus-batch --dataset synthetic-20k --rounds 100 --resume-from-checkpoint
END2=$(date +%s%N)
T2=$(( (END2 - START2) / 1000000 ))

echo "Full run: ${T1} ms"
echo "Resume run: ${T2} ms"
echo "Resume overhead: $((T2 - T1)) ms (if resume is partial, measure only resumed portion)"
```

**Record:** Full run time (ms), resume run time (ms), overhead (ms), checkpoint count.

---

## 8. Interrupted-Process Recovery

**Procedure:**
```bash
# Start workload in background
./target/release/rust-strategy-factory corpus-batch --dataset synthetic-20k --rounds 1000 &
PID=$!
sleep 5  # Let it run briefly

# Send SIGTERM
kill -TERM $PID
wait $PID 2>/dev/null
echo "Process interrupted with SIGTERM"

# Restart and verify recovery
START=$(date +%s%N)
./target/release/rust-strategy-factory corpus-batch --dataset synthetic-20k --rounds 1000 --resume
END=$(date +%s%N)

# Verify result matches uninterrupted run
echo "Recovery completed in $(( (END - START) / 1000000 )) ms"
echo "Verify: compare resumed result hash with uninterrupted result hash"
```

**Record:** Recovery success (yes/no), recovery time (ms), result hash match (yes/no).

---

## 9. Resource-Limit Enforcement

**Procedure:**
```bash
echo "=== systemd unit declarations ==="
cat /etc/systemd/user/rust-strategy-factory-research.service 2>/dev/null || \
cat ~/.config/systemd/user/rust-strategy-factory-research.service 2>/dev/null || \
echo "Unit file not found"

echo "=== cgroup v2 limits ==="
echo "memory.max: $(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo 'unreadable')"
echo "cpu.max: $(cat /sys/fs/cgroup/cpu.max 2>/dev/null || echo 'unreadable')"
echo "pids.max: $(cat /sys/fs/cgroup/pids.max 2>/dev/null || echo 'unreadable')"
echo "open files rlimit: $(ulimit -n)"

echo "=== Enforcement verdict ==="
# Compare declarations vs actual kernel limits
# ENFORCED: readable finite kernel limit at or below declaration
# DECLARED_ONLY: appears in systemd but not enforced by OS
# WEAKER_THAN_DECLARED: kernel limit is weaker than declaration
# NOT_DECLARED: no declaration exists
# UNKNOWN: v1/unreadable cgroup state
```

**Record:** Each resource (CPUQuota, MemoryMax, TasksMax, LimitNOFILE) with verdict: ENFORCED / DECLARED_ONLY / WEAKER_THAN_DECLARED / NOT_DECLARED / UNKNOWN.

---

## 10. Result Recording Format

All benchmark results must be recorded in this format:

```json
{
  "benchmark": "<name>",
  "hardware": {
    "cpu_model": "<string>",
    "cpu_cores": <int>,
    "mem_total_kb": <int>
  },
  "toolchain": {
    "rustc_version": "<string>",
    "cargo_version": "<string>"
  },
  "binary": {
    "sha256": "<string>"
  },
  "workload": {
    "type": "SYNTHETIC_TEST_ONLY",
    "dataset": "<dataset identity>",
    "ticks": <int>,
    "instruments": ["EURUSD", "GBPUSD", "USDJPY", "USDCHF", "USDCAD", "AUDUSD", "NZDUSD", "XAUUSD"]
  },
  "results": {
    "<metric>": <value>
  },
  "timestamp": "<ISO 8601>",
  "label": "SYNTHETIC_TEST_ONLY — not scientific evidence, not production runtime"
}
```

---

## What Must NOT Be Claimed

- Synthetic benchmark results are **NOT** production runtime on real market data
- Target VPS performance is **NOT** established until measured on actual 4 vCPU / 8 GB hardware
- No extrapolation from synthetic benchmarks to real-data throughput
- No scientific qualification from any benchmark result
- No resource limit is "enforced" unless verified against actual cgroup state on the target VPS
