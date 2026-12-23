# SigmaOS-pledge-caps

**Declarative capability-based privilege reduction for SigmaOS processes.**

After initialization, a process declares the minimum `Cap` set it requires.
All other capabilities are dropped irrevocably — inspired by OpenBSD's `pledge()`,
expressed as a pure SigmaOS-native API with no foreign distro identity.

## Capabilities

| Cap | Meaning |
|-----|---------|
| `FileRead` | Open and read files |
| `FileWrite` | Create, write, or unlink files |
| `NetOutbound` | Open outbound network connections |
| `NetInbound` | Accept inbound connections |
| `Exec` | Spawn child processes |
| `BindPrivilegedPort` | Bind to ports < 1024 |
| `SetClock` | Modify the system clock |
| `KernelModules` | Load/unload kernel modules |
| `SetId` | Change process UID/GID |

## Usage

```sh
usage: sigma-pledge <command> [args]
commands:
  allow <cap> [cap...]     grant capabilities (fails if frozen)
  drop <cap>               revoke a capability (fails if frozen)
  check <cap>              verify a capability is held
  freeze                   irreversibly freeze the pledge
  status                   frozen state, cap count, state path
  caps                     list all capability names
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-jails](https://github.com/AaryanSinghChauhan09/SigmaOS-jails) — SigmaOS Jails — lightweight process, filesystem, and capability isolation
- [SigmaOS-pf-firewall](https://github.com/AaryanSinghChauhan09/SigmaOS-pf-firewall) — SigmaOS PF Firewall — declarative stateful packet filter and default-deny network policy engine
- [SigmaOS-atomic-root](https://github.com/AaryanSinghChauhan09/SigmaOS-atomic-root) — Immutable root filesystem with A/B boot slot management
