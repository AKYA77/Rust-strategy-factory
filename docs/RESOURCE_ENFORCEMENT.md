# Resource Enforcement Verification — Rust Strategy Factory

**Inspection date:** 2026-12-08  
**Inspection machine:** Current VPS (AMD EPYC, 6 cores, 12 GB RAM) — NOT the target VPS (4 vCPU / 8 GB RAM)  
**Cgroup version:** v2  
**Cgroup controllers available:** cpuset, cpu, io, memory, hugetlb, pids, rdma, misc  
**Process cgroup:** /system.slice/hermes-webui.service  

---

## Method

Each declared systemd resource limit (MemoryMax, CPUQuota, TasksMax, LimitNOFILE) is compared against the actual cgroup-v2 kernel limits and process rlimits observed on this machine.

**Verdict definitions:**
- **ENFORCED** — Readable finite kernel limit at or below the declaration (hard OS enforcement)
- **DECLARED_ONLY** — Appears in systemd unit file but not enforced by OS cgroup/rlimit
- **WEAKER_THAN_DECLARED** — Kernel limit exists but is weaker (higher) than the declaration
- **NOT_DECLARED** — No declaration exists in the unit file
- **UNKNOWN** — cgroup v1/unreadable state; cannot determine

---

## Service Unit Declarations (from deploy templates)

### Research service (`rust-strategy-factory-research.service`)

| Directive | Declared Value |
|-----------|---------------|
| MemoryMax | 6G |
| CPUQuota | 300% |
| TasksMax | 64 |
| LimitNOFILE | 4096 |

### Dashboard service (`rust-strategy-factory-dashboard.service`)

| Directive | Declared Value |
|-----------|---------------|
| MemoryMax | 512M |
| CPUQuota | 50% |
| TasksMax | 32 |
| LimitNOFILE | 4096 |

---

## Actual Observed State (this machine)

| Resource | cgroup-v2 path | Observed Value |
|----------|---------------|----------------|
| Memory | /sys/fs/cgroup/system.slice/hermes-webui.service/memory.max | `max` (unlimited) |
| CPU | /sys/fs/cgroup/system.slice/hermes-webui.service/cpu.max | `max 100000` (unlimited quota) |
| PIDs | /sys/fs/cgroup/system.slice/hermes-webui.service/pids.max | 14306 |
| Open files | /proc/self/limits | soft=4096, hard=524288 |

---

## Enforcement Verdicts

### Research service

| Resource | Declared | Observed | Verdict | Basis |
|----------|----------|----------|---------|-------|
| MemoryMax | 6G | `max` (unlimited) | **DECLARED_ONLY** | No finite memory limit in cgroup |
| CPUQuota | 300% | `max` (unlimited quota) | **DECLARED_ONLY** | No finite CPU quota in cgroup |
| TasksMax | 64 | 14306 | **DECLARED_ONLY** | Actual pids limit far above 64 |
| LimitNOFILE | 4096 | soft=4096 | **ENFORCED** | Soft rlimit matches declaration |

### Dashboard service

| Resource | Declared | Observed | Verdict | Basis |
|----------|----------|----------|---------|-------|
| MemoryMax | 512M | `max` (unlimited) | **DECLARED_ONLY** | No finite memory limit in cgroup |
| CPUQuota | 50% | `max` (unlimited quota) | **DECLARED_ONLY** | No finite CPU quota in cgroup |
| TasksMax | 32 | 14306 | **DECLARED_ONLY** | Actual pids limit far above 32 |
| LimitNOFILE | 4096 | soft=4096 | **ENFORCED** | Soft rlimit matches declaration |

---

## Summary

| Resource | Research Service | Dashboard Service |
|----------|-----------------|-------------------|
| MemoryMax | DECLARED_ONLY | DECLARED_ONLY |
| CPUQuota | DECLARED_ONLY | DECLARED_ONLY |
| TasksMax | DECLARED_ONLY | DECLARED_ONLY |
| LimitNOFILE | ENFORCED | ENFORCED |

**No cgroup-based resource limits (MemoryMax, CPUQuota, TasksMax) are enforced on this machine.** All three appear only as declarations in systemd unit files. The actual cgroup provides unlimited memory, unlimited CPU quota, and a pids limit (14306) far above any declared TasksMax.

Only `LimitNOFILE=4096` is enforced, matching the process soft rlimit.

---

## Caveats

1. **This is NOT the target VPS.** This machine has 6 cores and 12 GB RAM; the target has 4 vCPU and 8 GB RAM. The same inspection must be repeated on the target VPS.
2. **No hard resource limits are claimed.** Declared-only limits provide no actual protection against resource exhaustion.
3. **Do not change production services or resource limits without explicit owner authorization.**

---

## Target VPS Action Required

On the actual target VPS (4 vCPU / 8 GB RAM), repeat this inspection:

```bash
# Check cgroup controllers
cat /sys/fs/cgroup/cgroup.controllers
cat /sys/fs/cgroup/cgroup.subtree_control

# Check actual limits
cat /sys/fs/cgroup/memory.max
cat /sys/fs/cgroup/cpu.max
cat /sys/fs/cgroup/pids.max
cat /proc/self/limits | grep "open files"

# Compare against service unit declarations
cat ~/.config/systemd/user/rust-strategy-factory-research.service
cat ~/.config/systemd/user/rust-strategy-factory-dashboard.service
```

Report each resource as ENFORCED / DECLARED_ONLY / WEAKER_THAN_DECLARED / NOT_DECLARED / UNKNOWN.
