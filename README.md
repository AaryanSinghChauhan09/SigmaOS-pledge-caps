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

```rust
use sigmaos_pledge_caps::{Pledge, Cap};

let mut pledge = Pledge::with_caps([Cap::FileRead, Cap::NetOutbound]);
pledge.freeze();
pledge.check(&Cap::FileRead)?;   // ok
pledge.check(&Cap::Exec)?;       // CapabilityDenied
```

## See Also

- [SigmaOS-jails](https://github.com/AaryanSinghChauhan09/SigmaOS-jails)
- [SigmaOS-pf-firewall](https://github.com/AaryanSinghChauhan09/SigmaOS-pf-firewall)
- [SigmaOS-atomic-root](https://github.com/AaryanSinghChauhan09/SigmaOS-atomic-root)
