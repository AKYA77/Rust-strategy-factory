# VPS Acceptance Procedure — Rust Strategy Factory

**Owner-operated only.** Do not access, expose, or invent dashboard credentials. Do not perform destructive operations. All steps are read-only or owner-authorized configuration.

## Scope

This procedure validates the deployed Rust Strategy Factory on the target VPS (4-vCPU/8-GB, AMD EPYC, ~12 GB RAM observed). It covers:

1. Dashboard authentication
2. Browser access and credential handling
3. Service health
4. Reboot verification
5. Persistence and recovery
6. Backup and restoration

## Prerequisites

- Release binary built and installed at `$HOME/.local/share/rust-strategy-factory/current/rust-strategy-factory`
- Deploy templates present at `$HOME/.local/share/rust-strategy-factory/deploy/`
- Registry database at `$HOME/.local/share/rust-strategy-factory/state/research.sqlite`
- Owner knows the dashboard password (entered privately via terminal, never in chat)

---

## 1. Dashboard Authentication

### 1.1 Verify auth file exists and is protected

```bash
ls -la $HOME/.local/share/rust-strategy-factory/config/admin.json
```

Expected: file exists, mode `0600` (owner read/write only).

### 1.2 Verify auth initialization works (dry run, no credential entry)

The `auth-init` command reads a password from stdin and writes an Argon2id hash. Owner enters the password privately via terminal when initializing or rotating:

```bash
# Owner types password at prompt, never echoing it
factory dashboard auth-init /path/to/new-auth.json
```

Do not capture or record the password. Verify the output file is created with mode 0600.

### 1.3 Verify dashboard serves on loopback only

The dashboard binds to 127.0.0.1:3000 (loopback). Verify no external interface:

```bash
ss -tlnp | grep 3000
```

Expected: `127.0.0.1:3000` only, not `0.0.0.0:3000` or `[::]:3000`.

---

## 2. Browser Access and Credential Handling

### 2.1 Credential entry

- Dashboard password is entered **only** at the terminal during `auth-init`
- Password is never stored in plaintext; Argon2id hash is stored in `admin.json`
- Browser session uses CSRF tokens; cookies are session-only
- Owner must not paste credentials into chat, email, or unencrypted files

### 2.2 Browser access (loopback only)

The dashboard is reachable only from the VPS itself via `http://127.0.0.1:3000`. For browser access from a remote machine, the owner must use SSH port forwarding:

```bash
# Run on owner's local machine, not on the VPS
ssh -L 3000:127.0.0.1:3000 user@vps-host
# Then open http://127.0.0.1:3000 in local browser
```

Do not expose the dashboard port to the public internet.

### 2.3 Session behavior

- Sessions have bounded expiry (configured in dashboard code)
- CSRF token required for state-changing operations
- Read-only metrics available without write operations

---

## 3. Service Health

### 3.1 Verify systemd unit templates

```bash
systemd-analyze --user verify \
  $HOME/.local/share/rust-strategy-factory/deploy/rust-strategy-factory-dashboard.service \
  $HOME/.local/share/rust-strategy-factory/deploy/rust-strategy-factory-research.service
```

Expected: both units verify without errors.

### 3.2 Verify resource limits match declarations

Dashboard unit:
- MemoryMax=512M
- CPUQuota=50%
- TasksMax=32
- ProtectSystem=strict
- ReadWritePaths limited to state directory

Research unit:
- MemoryMax=6G
- CPUQuota=300%
- TasksMax=64

### 3.3 Service health check (read-only)

```bash
factory version
```

Expected: JSON output with `software_status`, `engine_version`, `compute_revision`.

### 3.4 Registry integrity check

```bash
factory registry-check $HOME/.local/share/rust-strategy-factory/state/research.sqlite
```

Expected: success exit code, valid integrity report.

---

## 4. Reboot Verification

### 4.1 Verify services are configured for auto-start

```bash
systemctl --user is-enabled rust-strategy-factory-dashboard.service
systemctl --user is-enabled rust-strategy-factory-research.service
```

Expected: `enabled` or `static` (not `disabled` or `masked`).

### 4.2 Verify service unit files are installed

```bash
ls -la ~/.config/systemd/user/rust-strategy-factory-*.service
```

Expected: populated unit files exist (copied from deploy templates with paths substituted).

### 4.3 Reboot test (owner-operated)

Owner schedules a reboot and verifies:
1. Services come up after reboot
2. Dashboard is reachable on 127.0.0.1:3000
3. Registry integrity check passes
4. No data loss in state directory

Do not perform a reboot without explicit owner authorization.

---

## 5. Persistence and Recovery

### 5.1 Verify registry snapshots work

```bash
factory recovery-snapshot $HOME/.local/share/rust-strategy-factory/state/research.sqlite \
  $HOME/.local/share/rust-strategy-factory/state/snapshots/test-snapshot
```

Expected: snapshot created, integrity verified.

### 5.2 Verify restore creates inactive new path

```bash
factory recovery-restore \
  $HOME/.local/share/rust-strategy-factory/state/snapshots/test-snapshot \
  $HOME/.local/share/rust-strategy-factory/state/recovered.sqlite
```

Expected: restored database at new path, marked inactive, no service cutover performed.

### 5.3 Verify sidecar preservation

Sidecar files (WAL, artifacts) are preserved during restore. Unrelated sidecars are not overwritten.

---

## 6. Backup and Restoration

### 6.1 Backup (read-only, non-destructive)

```bash
factory operate backup \
  $HOME/.local/share/rust-strategy-factory/state/research.sqlite \
  $HOME/.local/share/rust-strategy-factory/backups/verified.sqlite
```

Expected: backup created with matching registry counts and artifact hashes.

### 6.2 Verify backup integrity

```bash
factory registry-check $HOME/.local/share/rust-strategy-factory/backups/verified.sqlite
```

Expected: counts match original database.

### 6.3 Restore to new path (non-destructive)

```bash
factory operate restore \
  $HOME/.local/share/rust-strategy-factory/backups/verified.sqlite \
  $HOME/.local/share/rust-strategy-factory/state/restored.sqlite
```

Expected: restored database at new path, matching counts and artifacts.

### 6.4 Refusal behavior (verify safety)

- Restoring to an existing path is refused (no overwrite)
- Restoring an invalid registry is refused
- Restoring when a WAL sidecar exists on the backup is refused (live backup protection)
- Corrupt artifacts cause restore refusal

These are safety features — verify they trigger correctly but do not attempt to bypass them.

---

## 7. Record Keeping

After completing acceptance, record:

| Item | Value |
|------|-------|
| VPS hostname | |
| CPU model/cores | |
| Memory total | |
| Rust toolchain version | |
| Release binary hash | |
| Auth file path/mode | |
| Dashboard port | |
| Service unit status | |
| Backup path | |
| Restore test result | |
| Date performed | |
| Performed by | |

Do not record dashboard credentials or passwords.

---

## Safety Constraints

- **No credential exposure**: Passwords are never echoed, logged, or recorded
- **No destructive operations**: Restore always creates a new path; no service cutover without owner action
- **No public exposure**: Dashboard binds to loopback only
- **No unsupported changes**: Do not modify service unit resource limits without owner approval
